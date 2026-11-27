//! Shape pass — Phase 2 Task 2.3.
//!
//! Draws rounded rectangles with fills and optional strokes in one draw call
//! using instanced rendering and a signed-distance field fragment shader.
//!
//! Instance layout (per rounded rect, 10 f32s = 40 bytes):
//!   [cx, cy, w, h, radius, r, g, b, a, stroke]

/// A rounded rectangle to draw, in pixel coordinates.
pub struct RoundRect {
    /// Center X, in pixels.
    pub cx: f32,
    /// Center Y, in pixels.
    pub cy: f32,
    /// Width, in pixels.
    pub w: f32,
    /// Height, in pixels.
    pub h: f32,
    /// Corner radius, in pixels.
    pub radius: f32,
    /// Fill color, linear RGBA in [0,1].
    pub color: [f32; 4],
    /// Stroke width in pixels; 0 means fill only (no stroke).
    pub stroke: f32,
}

/// The shape pass pipeline and buffers.
#[allow(dead_code)]
pub struct ShapePass {
    pipeline: wgpu::RenderPipeline,
    /// Bind group for screen-size uniforms.
    bind_group: wgpu::BindGroup,
    /// Uniform buffer holding screen width/height (updated on resize).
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
#[allow(dead_code)]
const QUAD_VERTICES: [f32; 8] = [
    -1.0, -1.0, // bottom-left
    1.0, -1.0, // bottom-right
    -1.0, 1.0, // top-left
    1.0, 1.0, // top-right
];

/// Instance data layout: 10 f32s per instance.
#[allow(dead_code)]
const INSTANCE_STRIDE: wgpu::BufferAddress = 40;

#[allow(dead_code)]
impl ShapePass {
    /// Create the shape pass pipeline for the given surface format.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
        screen_width: f32,
        screen_height: f32,
    ) -> Self {
        let shader_src = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/shader/shape.wgsl"
        ));
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shape shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(shader_src)),
        });

        // Bind group layout for screen-size uniforms (group 0, binding 0).
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shape uniforms bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shape pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        // Uniform buffer: two f32s (screen_width, screen_height).
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shape screen-size uniform buffer"),
            size: 2 * 4, // 2 f32s
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Write the initial screen size immediately — never zero.
        queue.write_buffer(
            &uniform_buffer,
            0,
            bytemuck::cast_slice(&[screen_width, screen_height]),
        );

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shape uniforms bind group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let quad_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shape quad vertex buffer"),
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
            label: Some("shape instance buffer"),
            size: INSTANCE_STRIDE * 1024, // start with 1024 instances
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shape pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[
                    // Vertex buffer 0: unit quad (non-instanced).
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 2 * 4, // 2 f32s per vertex
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        }],
                    }),
                    // Vertex buffer 1: instance data (instanced).
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_STRIDE,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // cx, cy
                                offset: 0,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2, // w, h
                                offset: 8,
                                shader_location: 2,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32, // radius
                                offset: 16,
                                shader_location: 3,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x4, // r, g, b, a
                                offset: 20,
                                shader_location: 4,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32, // stroke
                                offset: 36,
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
            bind_group,
            uniform_buffer,
            quad_buffer,
            instance_buffer,
            instance_capacity: 1024,
            instance_count: 0,
        }
    }

    /// Update the screen size uniform (call on every resize).
    pub fn set_screen_size(&self, queue: &wgpu::Queue, width: f32, height: f32) {
        let data: [f32; 2] = [width, height];
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&data));
    }

    /// Upload instance data and ensure the buffer is large enough.
    pub fn write_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rects: &[RoundRect],
    ) {
        let needed = rects.len();
        if needed > self.instance_capacity {
            // Grow the buffer.
            let new_cap = needed.next_power_of_two().max(self.instance_capacity * 2);
            let new_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("shape instance buffer"),
                size: INSTANCE_STRIDE * new_cap as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.instance_buffer = new_buffer;
            self.instance_capacity = new_cap;
        }

        let mut data: Vec<f32> = Vec::with_capacity(needed * 10);
        for rect in rects {
            data.push(rect.cx);
            data.push(rect.cy);
            data.push(rect.w);
            data.push(rect.h);
            data.push(rect.radius);
            data.push(rect.color[0]);
            data.push(rect.color[1]);
            data.push(rect.color[2]);
            data.push(rect.color[3]);
            data.push(rect.stroke);
        }

        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&data));
        self.instance_count = needed;
    }

    /// Draw all buffered rects into the given render pass.
    pub fn draw(&self, rpass: &mut wgpu::RenderPass<'_>) {
        if self.instance_count == 0 {
            return;
        }
        rpass.set_pipeline(&self.pipeline);
        rpass.set_bind_group(0, &self.bind_group, &[]);
        rpass.set_vertex_buffer(0, self.quad_buffer.slice(..));
        rpass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        rpass.draw(0..4, 0..self.instance_count as u32);
    }
}

impl Drop for ShapePass {
    fn drop(&mut self) {
        // Buffers and pipelines are dropped by wgpu automatically.
    }
}
