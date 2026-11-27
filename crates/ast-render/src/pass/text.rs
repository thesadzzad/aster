//! Text render pass — Phase 2 Task 2.4.
//!
//! Draws cached glyph runs from the atlas texture in one instanced draw
//! call. Each instance is one glyph quad.
//!
//! Instance layout (per glyph, 12 f32s = 48 bytes):
//!   [x, y, w, h, u0, v0, u1, v1, r, g, b, a]

use crate::atlas::glyph::GlyphId;

/// A positioned glyph to draw.
#[derive(Debug, Clone, Copy)]
pub struct PositionedGlyph {
    /// Which glyph in the atlas.
    pub id: GlyphId,
    /// Top-left X of the glyph quad, in pixels.
    pub x: f32,
    /// Top-left Y of the glyph quad, in pixels.
    pub y: f32,
    /// Glyph quad width, in pixels.
    pub width: f32,
    /// Glyph quad height, in pixels.
    pub height: f32,
    /// Atlas UV of the glyph's top-left corner.
    pub uv_top_left: (f32, f32),
    /// Atlas UV of the glyph's bottom-right corner.
    pub uv_bottom_right: (f32, f32),
    /// Glyph color, linear RGBA in [0,1].
    pub color: [f32; 4],
}

/// Instance data layout: 12 f32s per glyph.
const INSTANCE_STRIDE: wgpu::BufferAddress = 48;

/// The text pass pipeline and buffers.
pub struct TextPass {
    pipeline: wgpu::RenderPipeline,
    /// Bind group for the atlas texture + sampler + uniforms.
    bind_group_layout: wgpu::BindGroupLayout,
    /// Uniform buffer holding screen size and atlas size.
    uniform_buffer: wgpu::Buffer,
    /// Unit quad vertex buffer (4 corners, non-instanced).
    quad_buffer: wgpu::Buffer,
    /// Instance buffer (grown as needed).
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
    /// Number of instance slots currently in use.
    instance_count: usize,
}

/// Vertex data for the unit quad (4 corners covering [-1,-1] to [1,1]).
const QUAD_VERTICES: [f32; 8] = [
    -1.0, -1.0, // bottom-left
    1.0, -1.0, // bottom-right
    -1.0, 1.0, // top-left
    1.0, 1.0, // top-right
];

impl TextPass {
    /// Create the text pass pipeline for the given surface format.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
        screen_width: f32,
        screen_height: f32,
        atlas_width: f32,
        atlas_height: f32,
    ) -> Self {
        let shader_src = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shader/text.wgsl"));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("text shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader_src)),
        });

        // Bind group layout: atlas texture + sampler + uniforms (group 0).
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("text bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("text pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        // Uniform buffer: screen_width, screen_height, atlas_width, atlas_height.
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("text uniform buffer"),
            size: 4 * 4,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(
            &uniform_buffer,
            0,
            bytemuck::cast_slice(&[screen_width, screen_height, atlas_width, atlas_height]),
        );

        let quad_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("text quad vertex buffer"),
            size: (QUAD_VERTICES.len() * 4) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX,
            mapped_at_creation: true,
        });
        {
            let mut view = quad_buffer.slice(..).get_mapped_range_mut().unwrap();
            view.copy_from_slice(bytemuck::cast_slice(&QUAD_VERTICES));
        }
        quad_buffer.unmap();

        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("text instance buffer"),
            size: INSTANCE_STRIDE * 1024,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("text pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 2 * 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        }],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_STRIDE,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // x, y
                                offset: 0,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // w, h
                                offset: 8,
                                shader_location: 2,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // u0, v0
                                offset: 16,
                                shader_location: 3,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // u1, v1
                                offset: 24,
                                shader_location: 4,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x4, // r, g, b, a
                                offset: 32,
                                shader_location: 5,
                            },
                        ],
                    }),
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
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

        Self {
            pipeline,
            bind_group_layout,
            uniform_buffer,
            quad_buffer,
            instance_buffer,
            instance_capacity: 1024,
            instance_count: 0,
        }
    }

    /// Update the screen and atlas sizes (call on resize).
    pub fn set_screen_size(
        &self,
        queue: &wgpu::Queue,
        screen_width: f32,
        screen_height: f32,
        atlas_width: f32,
        atlas_height: f32,
    ) {
        let data: [f32; 4] = [screen_width, screen_height, atlas_width, atlas_height];
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&data));
    }

    /// Build the bind group for the atlas texture.
    pub fn bind_group_for(
        &self,
        device: &wgpu::Device,
        atlas_view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("text atlas bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Upload instance data and ensure the buffer is large enough.
    pub fn write_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        glyphs: &[PositionedGlyph],
    ) {
        let needed = glyphs.len();
        if needed > self.instance_capacity {
            let new_cap = needed.next_power_of_two().max(self.instance_capacity * 2);
            let new_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("text instance buffer"),
                size: INSTANCE_STRIDE * new_cap as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.instance_buffer = new_buffer;
            self.instance_capacity = new_cap;
        }

        let mut data: Vec<f32> = Vec::with_capacity(needed * 12);
        for glyph in glyphs {
            data.push(glyph.x);
            data.push(glyph.y);
            data.push(glyph.width);
            data.push(glyph.height);
            data.push(glyph.uv_top_left.0);
            data.push(glyph.uv_top_left.1);
            data.push(glyph.uv_bottom_right.0);
            data.push(glyph.uv_bottom_right.1);
            data.push(glyph.color[0]);
            data.push(glyph.color[1]);
            data.push(glyph.color[2]);
            data.push(glyph.color[3]);
        }

        if !data.is_empty() {
            queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&data));
        }
        self.instance_count = needed;
    }

    /// Draw all buffered glyphs into the given render pass.
    pub fn draw(&self, rpass: &mut wgpu::RenderPass<'_>, bind_group: &wgpu::BindGroup) {
        if self.instance_count == 0 {
            return;
        }
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, bind_group, &[]);
        rpass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        rpass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        rpass.draw(0..4, 0..self.instance_count as u32);
    }
}

impl Drop for TextPass {
    fn drop(&mut self) {
        // Buffers and pipelines are dropped by wgpu automatically.
    }
}
