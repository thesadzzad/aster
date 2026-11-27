//! Phase 0 spike — Task 0.1.
//!
//! A window with an animated circle and the frame time on screen.
//!
//! This validates the riskiest assumption in the whole plan: that we can
//! draw shapes and text on the GPU fast enough. If this can't run at
//! 144Hz with the frame time under 4ms, the plan needs rethinking.
//!
//! Run with:
//!   cargo run -p ast-spike

use ast_core::anim::spring::Spring;
use wgpu::util::DeviceExt as _;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowAttributes};

/// How big the circle is, in pixels.
const CIRCLE_RADIUS: f32 = 120.0;

/// How far the circle travels side to side.
const TRAVEL: f32 = 300.0;

/// The WGSL vertex shader: passes 2D positions and colours straight through.
const VS_WGSL: &str = r#"
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.color = color;
    return out;
}
"#;

/// The WGSL fragment shader: writes the interpolated colour.
const FS_WGSL: &str = r#"
@fragment
fn fs_main(
    @location(0) color: vec4<f32>,
) -> @location(0) vec4<f32> {
    return color;
}
"#;

struct App {
    state: Option<State>,
    window: Option<Window>,
    spring: Spring,
    last_instant: std::time::Instant,
    frame_times: Vec<f32>,
    redraw_requested: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Poll);

        if self.window.is_none() {
            let window_attributes = WindowAttributes::default()
                .with_title("Aster Phase 0 spike")
                .with_inner_size(winit::dpi::LogicalSize::new(960, 540));
            let window = event_loop
                .create_window(window_attributes)
                .expect("failed to create window");

            let size = window.inner_size();
            let size = wgpu::Extent3d {
                width: size.width.max(1),
                height: size.height.max(1),
                depth_or_array_layers: 1,
            };

            let state = Some(State::new(event_loop, &window, size));

            let mut spring = Spring::new(0.0, 18.0);
            spring.retarget(TRAVEL);

            self.state = state;
            self.window = Some(window);
            self.spring = spring;
            self.window.as_ref().unwrap().request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested
            | WindowEvent::Destroyed
            | WindowEvent::KeyboardInput {
                event:
                    winit::event::KeyEvent {
                        state: winit::event::ElementState::Pressed,
                        logical_key: winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape),
                        ..
                    },
                ..
            } => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(ref mut state) = self.state {
                    let size = wgpu::Extent3d {
                        width: new_size.width.max(1),
                        height: new_size.height.max(1),
                        depth_or_array_layers: 1,
                    };
                    state.resize(size);
                }
            }
            WindowEvent::RedrawRequested => {
                self.redraw_requested = true;
                event_loop.set_control_flow(ControlFlow::Poll);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.redraw_requested {
            self.redraw_requested = false;
            self.update_and_render();
        }
    }
}

impl App {
    fn new() -> Self {
        Self {
            state: None,
            window: None,
            spring: Spring::new(0.0, 18.0),
            last_instant: std::time::Instant::now(),
            frame_times: Vec::with_capacity(60),
            redraw_requested: false,
        }
    }

    fn update_and_render(&mut self) {
        let window = self.window.as_ref().unwrap();

        let now = std::time::Instant::now();
        let dt = now.duration_since(self.last_instant).as_secs_f32();
        self.last_instant = now;

        let spring_moved = self.spring.tick(dt);
        if !spring_moved {
            let new_target = if self.spring.value > 0.0 {
                -TRAVEL
            } else {
                TRAVEL
            };
            self.spring.retarget(new_target);
        }

        let current_size = self.size();
        if let Some(ref mut state) = self.state {
            let frame_time_ms = dt * 1000.0;
            self.frame_times.push(frame_time_ms);
            if self.frame_times.len() > 60 {
                self.frame_times.remove(0);
            }
            let avg_ms: f32 = self.frame_times.iter().sum::<f32>() / self.frame_times.len() as f32;

            if let Err(e) = state.render(self.spring.value, avg_ms) {
                eprintln!("render error: {e:?}");
                match e {
                    RenderError::Lost => {
                        let size = wgpu::Extent3d {
                            width: current_size.width.max(1),
                            height: current_size.height.max(1),
                            depth_or_array_layers: 1,
                        };
                        state.resize(size);
                    }
                    RenderError::Other(_) => std::process::exit(1),
                }
            }
        }

        window.request_redraw();
    }

    fn size(&self) -> wgpu::Extent3d {
        self.state
            .as_ref()
            .map(|s| s.size)
            .unwrap_or(wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            })
    }
}

#[allow(dead_code)]
#[derive(Debug)]
enum RenderError {
    Lost,
    Other(String),
}

/// All the GPU state for one window.
struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: wgpu::Extent3d,
    pipeline: wgpu::RenderPipeline,
}

impl State {
    fn new(event_loop: &ActiveEventLoop, window: &Window, size: wgpu::Extent3d) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

        let raw_window_handle = window
            .window_handle()
            .expect("failed to get window handle")
            .as_raw();
        let raw_display_handle = event_loop
            .display_handle()
            .expect("failed to get display handle")
            .as_raw();
        let surface = unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_display_handle),
                raw_window_handle,
            })
        }
        .expect("failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false, // refuse software adapters
            apply_limit_buckets: false,
        }))
        .expect("no GPU adapter found — refusing to run on software rendering");

        let info = adapter.get_info();
        log::info!(
            "adapter: {:?} {:?} backend={:?} device_type={:?}",
            info.name,
            info.vendor,
            info.backend,
            info.device_type
        );
        assert!(
            info.device_type != wgpu::DeviceType::Cpu,
            "software adapter refused"
        );

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::default(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::default(),
        }))
        .expect("failed to create GPU device");

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("pipeline layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(VS_WGSL)),
        });
        let fragment_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fragment shader"),
            source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(FS_WGSL)),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("draw pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24, // 2 floats position + 4 floats color = 24 bytes
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 8,
                            shader_location: 1,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &fragment_shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        Self {
            surface,
            device,
            queue,
            config,
            size,
            pipeline,
        }
    }

    fn resize(&mut self, new_size: wgpu::Extent3d) {
        self.size = new_size;
        self.config.width = new_size.width.max(1);
        self.config.height = new_size.height.max(1);
        self.surface.configure(&self.device, &self.config);
    }

    fn render(&mut self, circle_x: f32, avg_frame_ms: f32) -> Result<(), RenderError> {
        let current = self.surface.get_current_texture();
        let surface_texture = match current {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Lost => return Err(RenderError::Lost),
            wgpu::CurrentSurfaceTexture::Outdated => {
                return Err(RenderError::Other("outdated".into()))
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                return Err(RenderError::Other("timeout".into()))
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                return Err(RenderError::Other("occluded".into()))
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::Other("validation".into()))
            }
        };
        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame encoder"),
            });

        let width = self.size.width as f32;
        let height = self.size.height as f32;

        // Convert pixel coords to clip space (-1..1). Y is flipped because
        // clip space +Y is up while screen +Y is down.
        let cx = (width / 2.0 + circle_x) / width * 2.0 - 1.0;
        let cy = 1.0 - (height / 2.0) / height * 2.0;
        let sx = CIRCLE_RADIUS.min(width / 4.0) / width * 2.0;
        let sy = CIRCLE_RADIUS.min(height / 4.0) / height * 2.0;
        const SEGMENTS: usize = 64;

        // Build the circle as a triangle list: each sector is
        // (centre, ring[i], ring[i+1]).
        let mut ring: Vec<[f32; 2]> = Vec::with_capacity(SEGMENTS + 1);
        for i in 0..=SEGMENTS {
            let angle = i as f32 * 2.0 * std::f32::consts::PI / SEGMENTS as f32;
            ring.push([cx + angle.cos() * sx, cy - angle.sin() * sy]);
        }
        let mut circle_vertices: Vec<[f32; 6]> = Vec::with_capacity(SEGMENTS * 3);
        for i in 0..SEGMENTS {
            circle_vertices.push([cx, cy, 0.4, 0.7, 1.0, 1.0]); // centre
            circle_vertices.push([ring[i][0], ring[i][1], 0.2, 0.5, 0.8, 1.0]); // ring i
            circle_vertices.push([ring[i + 1][0], ring[i + 1][1], 0.2, 0.5, 0.8, 1.0]);
        }

        let circle_bytes: Vec<u8> = circle_vertices
            .iter()
            .flat_map(|v| v.iter().flat_map(|f| f.to_le_bytes()))
            .collect();
        let circle_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("circle vertices"),
                contents: &circle_bytes,
                usage: wgpu::BufferUsages::VERTEX,
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("circle pass"),
                multiview_mask: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.1,
                            b: 0.12,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_vertex_buffer(0, circle_buffer.slice(..));
            render_pass.draw(0..(SEGMENTS * 3) as u32, 0..1);
        }

        // Draw the frame-time text as textured quads using a 5x7 bitmap font.
        let text = format!("{:.1} ms", avg_frame_ms);
        let mut x = 10.0;
        let y = 30.0;
        let size = 24.0;

        for ch in text.chars() {
            if let Some(rows) = glyph_rows(ch) {
                for (row_index, row) in rows.iter().enumerate() {
                    for col in 0..5 {
                        if row & (1 << (4 - col)) != 0 {
                            let px = x + col as f32 * size * 0.2;
                            let py = y + row_index as f32 * size * 0.15;
                            let quad_size = size * 0.2;
                            let quad_height = size * 0.15;
                            let glyph_vertices: [[f32; 6]; 4] = [
                                [px, py, 1.0, 1.0, 1.0, 1.0],
                                [px + quad_size, py, 1.0, 1.0, 1.0, 1.0],
                                [px, py + quad_height, 1.0, 1.0, 1.0, 1.0],
                                [px + quad_size, py + quad_height, 1.0, 1.0, 1.0, 1.0],
                            ];
                            let bytes: Vec<u8> = glyph_vertices
                                .iter()
                                .flat_map(|v| v.iter().flat_map(|f| f.to_le_bytes()))
                                .collect();
                            let buffer =
                                self.device
                                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                                        label: Some("glyph vertices"),
                                        contents: &bytes,
                                        usage: wgpu::BufferUsages::VERTEX,
                                    });

                            let mut text_pass =
                                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                                    label: Some("text pass"),
                                    multiview_mask: None,
                                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                        view: &view,
                                        resolve_target: None,
                                        ops: wgpu::Operations {
                                            load: wgpu::LoadOp::Load,
                                            store: wgpu::StoreOp::Store,
                                        },
                                        depth_slice: None,
                                    })],
                                    depth_stencil_attachment: None,
                                    timestamp_writes: None,
                                    occlusion_query_set: None,
                                });

                            text_pass.set_pipeline(&self.pipeline);
                            text_pass.set_vertex_buffer(0, buffer.slice(..));
                            text_pass.draw(0..4, 0..1);
                        }
                    }
                }
            }
            x += size * 0.6;
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        // `view` borrows `surface_texture.texture`, so drop it before presenting.
        drop(view);
        self.queue.present(surface_texture);
        Ok(())
    }
}

/// A tiny 5x7 bitmap font. Each byte is one row; bit 4 = leftmost pixel.
const FONT: &[(char, &[u8])] = &[
    (
        '0',
        &[
            0b01111110, 0b10000010, 0b10000010, 0b10000010, 0b10000010, 0b10000010, 0b01111110,
        ],
    ),
    (
        '1',
        &[
            0b00010000, 0b00011000, 0b00010000, 0b00010000, 0b00010000, 0b00010000, 0b00011110,
        ],
    ),
    (
        '2',
        &[
            0b01111110, 0b00000010, 0b00000010, 0b01111110, 0b01000000, 0b01000000, 0b01111110,
        ],
    ),
    (
        '3',
        &[
            0b01111110, 0b00000010, 0b00000010, 0b01111110, 0b00000010, 0b00000010, 0b01111110,
        ],
    ),
    (
        '4',
        &[
            0b00000010, 0b00000010, 0b00000010, 0b01111110, 0b00000010, 0b00000010, 0b00000010,
        ],
    ),
    (
        '5',
        &[
            0b01111110, 0b01000000, 0b01000000, 0b01111110, 0b00000010, 0b00000010, 0b01111110,
        ],
    ),
    (
        '6',
        &[
            0b01111110, 0b01000000, 0b01000000, 0b01111110, 0b01000010, 0b01000010, 0b01111110,
        ],
    ),
    (
        '7',
        &[
            0b01111110, 0b00000010, 0b00000010, 0b00000010, 0b00000010, 0b00000010, 0b00000010,
        ],
    ),
    (
        '8',
        &[
            0b01111110, 0b01000010, 0b01000010, 0b01111110, 0b01000010, 0b01000010, 0b01111110,
        ],
    ),
    (
        '9',
        &[
            0b01111110, 0b01000010, 0b01000010, 0b01111110, 0b00000010, 0b00000010, 0b01111110,
        ],
    ),
    (
        '.',
        &[
            0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000000, 0b00000010,
        ],
    ),
    (' ', &[0b00000000; 7]),
];

fn glyph_rows(ch: char) -> Option<&'static [u8]> {
    FONT.iter().find(|(c, _)| *c == ch).map(|(_, rows)| *rows)
}

fn main() {
    env_logger::init();

    let event_loop = EventLoop::builder().build().unwrap();

    let mut app = App::new();

    event_loop.run_app(&mut app).unwrap();
}
