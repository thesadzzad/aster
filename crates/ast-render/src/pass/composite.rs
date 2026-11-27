//! Composite pass — Phase 2 Task 2.6.
//!
//! Blends the shape, blur, and text layers into the final surface texture.
//! No CPU readback — everything stays on the GPU.

/// The composite pass pipeline.
pub struct CompositePass {
    pipeline: wgpu::RenderPipeline,
    /// Bind group layout (group 0: layer mask uniform + 4 textures/samplers).
    bind_group_layout: wgpu::BindGroupLayout,
    /// Uniform buffer holding the layer mask.
    uniform_buffer: wgpu::Buffer,
    /// Fullscreen unit quad vertex buffer.
    quad_buffer: wgpu::Buffer,
}

impl CompositePass {
    /// Create the composite pass pipeline for the given surface format.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
    ) -> Self {
        let shader_src = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/shader/composite.wgsl"
        ));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("composite shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader_src)),
        });

        // Bind group layout: layer mask uniform + 4 texture/sampler pairs.
        let mut entries: Vec<wgpu::BindGroupLayoutEntry> = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        for i in 0..4u32 {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: i * 2 + 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: i * 2 + 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("composite bind group layout"),
            entries: &entries,
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("composite pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("composite pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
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
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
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
        });

        // Uniform buffer: the layer mask (vec4) plus the backdrop (vec4).
        // Two vec4s make 32 bytes.
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("composite layer mask uniform buffer"),
            size: 8 * 4,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniform_buffer, 0, bytemuck::cast_slice(&[0.0f32; 8]));

        // Fullscreen unit quad.
        const QUAD: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        let quad_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("composite quad vertex buffer"),
            size: (QUAD.len() * 4) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: true,
        });
        {
            let mut view = quad_buffer.slice(..).get_mapped_range_mut().unwrap();
            view.copy_from_slice(bytemuck::cast_slice(&QUAD));
        }
        quad_buffer.unmap();

        Self {
            pipeline,
            bind_group_layout,
            uniform_buffer,
            quad_buffer,
        }
    }

    /// Build a bind group for up to 4 source layers.
    ///
    /// Slots past `sources.len()` are masked off in the shader, so a layer is
    /// never sampled twice. The first source is reused as a placeholder for
    /// the empty slots (required by the binding layout).
    pub fn bind_group_for(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sources: &[(&wgpu::TextureView, &wgpu::Sampler)],
    ) -> wgpu::BindGroup {
        self.bind_group_with_opacity(device, queue, sources, 1.0)
    }

    /// Build a bind group with an explicit backdrop opacity.
    ///
    /// The backdrop is slot 0. Lowering its opacity lets the foreground show
    /// through, which is how the glass effect works.
    pub fn bind_group_with_opacity(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sources: &[(&wgpu::TextureView, &wgpu::Sampler)],
        backdrop_opacity: f32,
    ) -> wgpu::BindGroup {
        assert!(
            !sources.is_empty(),
            "composite pass needs at least one source layer"
        );

        // The layer mask says which slots are real layers.
        let mut mask = [0.0f32; 8];
        for (i, slot) in mask.iter_mut().take(4).enumerate() {
            if i < sources.len() {
                *slot = 1.0;
            }
        }
        mask[4] = backdrop_opacity;
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&mask));

        let mut entries: Vec<wgpu::BindGroupEntry> = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: self.uniform_buffer.as_entire_binding(),
        }];
        for i in 0..4u32 {
            let slot = i as usize;
            let (view, sampler) = if slot < sources.len() {
                sources[slot]
            } else {
                sources[0]
            };
            entries.push(wgpu::BindGroupEntry {
                binding: i * 2 + 1,
                resource: wgpu::BindingResource::TextureView(view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: i * 2 + 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            });
        }

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("composite source bind group"),
            layout: &self.bind_group_layout,
            entries: &entries,
        })
    }

    /// Draw the composited layers into the current render attachment.
    pub fn draw(&self, rpass: &mut wgpu::RenderPass<'_>, bind_group: &wgpu::BindGroup) {
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, bind_group, &[]);
        rpass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        rpass.draw(0..4, 0..1);
    }
}

impl Drop for CompositePass {
    fn drop(&mut self) {
        // wgpu resources dropped automatically.
    }
}
