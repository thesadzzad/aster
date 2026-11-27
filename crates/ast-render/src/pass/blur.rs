//! Blur pass — Phase 2 Task 2.5.
//!
//! Separable Gaussian blur (horizontal then vertical) drawn as fullscreen
//! quads. Target: under 0.8ms at 1440p.

/// A blur pass that reads a source texture and writes blurred output.
pub struct BlurPass {
    /// Horizontal blur pipeline.
    h_pipeline: wgpu::RenderPipeline,
    /// Vertical blur pipeline.
    v_pipeline: wgpu::RenderPipeline,
    /// Bind group layout (group 0, binding 0 = source texture; binding 1 =
    /// sampler; binding 2 = uniforms).
    bind_group_layout: wgpu::BindGroupLayout,
    /// Uniform buffer: [radius_px, sigma, screen_width, screen_height].
    uniform_buffer: wgpu::Buffer,
    /// Fullscreen unit quad vertex buffer.
    quad_buffer: wgpu::Buffer,
    /// Scratch texture for the horizontal pass output (ping-pong).
    scratch: Option<wgpu::Texture>,
    scratch_view: Option<wgpu::TextureView>,
}

impl BlurPass {
    /// Create the blur pass pipelines for the given surface format and size.
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let shader_src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shader/blur.wgsl"));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blur shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader_src)),
        });

        // Bind group layout: source texture + sampler + uniforms.
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("blur pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let h_pipeline = Self::create_pipeline(
            device,
            &pipeline_layout,
            shader.clone(),
            surface_format,
            "blur horizontal",
            "blur_h_vs",
            "blur_h_fs",
        );
        let v_pipeline = Self::create_pipeline(
            device,
            &pipeline_layout,
            shader,
            surface_format,
            "blur vertical",
            "blur_v_vs",
            "blur_v_fs",
        );

        // Uniform buffer: radius_px (f32), sigma (f32), width, height.
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("blur uniform buffer"),
            size: 4 * 4,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Fullscreen unit quad covering [-1,-1] to [1,1].
        const QUAD: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let quad_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("blur quad vertex buffer"),
            size: (QUAD.len() * 4) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: true,
        });
        {
            let mut view = quad_buffer.slice(..).get_mapped_range_mut().unwrap();
            view.copy_from_slice(bytemuck::cast_slice(&QUAD));
        }
        quad_buffer.unmap();

        let scratch = Self::create_scratch(device, width, height, surface_format);

        Self {
            h_pipeline,
            v_pipeline,
            bind_group_layout,
            uniform_buffer,
            quad_buffer,
            scratch: Some(scratch.0),
            scratch_view: Some(scratch.1),
        }
    }

    fn create_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        shader: wgpu::ShaderModule,
        surface_format: wgpu::TextureFormat,
        label: &'static str,
        vs_entry: &'static str,
        fs_entry: &'static str,
    ) -> wgpu::RenderPipeline {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some(vs_entry),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 2 * 4,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 0,
                        shader_location: 0,
                    }],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(fs_entry),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    fn create_scratch(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("blur scratch texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    /// Resize the scratch texture (call on window resize).
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) {
        let (tex, view) = Self::create_scratch(device, width, height, format);
        self.scratch = Some(tex);
        self.scratch_view = Some(view);
    }

    /// Update blur parameters (radius in pixels, derived sigma).
    pub fn set_blur_params(
        &self,
        queue: &wgpu::Queue,
        radius_px: f32,
        sigma: f32,
        width: u32,
        height: u32,
    ) {
        let data: [f32; 4] = [radius_px, sigma, width as f32, height as f32];
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&data));
    }

    /// Bind group for a source texture + sampler, using this pass's uniform buffer.
    pub fn bind_group_for(
        &self,
        device: &wgpu::Device,
        source_view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blur source bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(source_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
            ],
        })
    }

    /// The scratch texture view produced by the horizontal pass.
    pub fn scratch_view(&self) -> Option<&wgpu::TextureView> {
        self.scratch_view.as_ref()
    }

    /// Draw horizontal blur from `source` into the current render attachment.
    pub fn draw_horizontal(&self, rpass: &mut wgpu::RenderPass<'_>, bind_group: &wgpu::BindGroup) {
        rpass.set_pipeline(&self.h_pipeline);
        rpass.set_bind_group(0, bind_group, &[]);
        rpass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        rpass.draw(0..4, 0..1);
    }

    /// Draw vertical blur from `source` into the current render attachment.
    pub fn draw_vertical(&self, rpass: &mut wgpu::RenderPass<'_>, bind_group: &wgpu::BindGroup) {
        rpass.set_pipeline(&self.v_pipeline);
        rpass.set_bind_group(0, bind_group, &[]);
        rpass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        rpass.draw(0..4, 0..1);
    }
}

impl Drop for BlurPass {
    fn drop(&mut self) {
        // wgpu resources dropped automatically.
    }
}
