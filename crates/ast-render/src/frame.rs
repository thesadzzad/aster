//! Frame renderer — ties the four render passes together.
//!
//! Phase 2 Task 2.7. Owns the per-pass pipelines and the render target,
//! and records GPU timestamps for the frame profiler.

use crate::pass::blur::BlurPass;
use crate::pass::composite::CompositePass;
use crate::pass::shape::{RoundRect, ShapePass};
use crate::pass::text::{PositionedGlyph, TextPass};
use crate::profiler::{FrameProfiler, FrameTimings, Pass};
use crate::target::Target;

/// The renderer's layer textures: one per pass output.
///
/// Each texture handle is kept alongside its view so the texture outlives
/// every view that samples it.
struct Layers {
    /// The desktop content behind the foreground. The blur pass samples
    /// this to make the backdrop.
    #[allow(dead_code)]
    content: wgpu::Texture,
    content_view: wgpu::TextureView,
    #[allow(dead_code)]
    shape: wgpu::Texture,
    shape_view: wgpu::TextureView,
    #[allow(dead_code)]
    text: wgpu::Texture,
    text_view: wgpu::TextureView,
    /// The blurred backdrop, produced by the blur pass.
    #[allow(dead_code)]
    backdrop: wgpu::Texture,
    backdrop_view: wgpu::TextureView,
}

/// The bind groups for the passes that sample a layer.
///
/// These only change when the layers are resized, so they are built once and
/// kept — building a bind group per frame is pure overhead.
struct BindGroups {
    /// The text pass samples the glyph atlas.
    text: wgpu::BindGroup,
    /// The blur pass samples the content layer.
    blur_source: wgpu::BindGroup,
    /// The blur pass samples its own scratch texture.
    blur_scratch: wgpu::BindGroup,
    /// The composite pass samples the backdrop, the shapes and the text.
    composite: wgpu::BindGroup,
}

/// The frame renderer: shape → text → blur → composite.
pub struct FrameRenderer {
    /// Offscreen render target.
    target: Target,
    /// Per-pass layer textures.
    layers: Layers,
    /// Shape pass pipeline.
    shape_pass: ShapePass,
    /// Text pass pipeline.
    text_pass: TextPass,
    /// Blur pass pipeline.
    blur_pass: BlurPass,
    /// Composite pass pipeline.
    composite_pass: CompositePass,
    /// GPU timestamp queries.
    profiler: FrameProfiler,
    /// Linear sampler used by the blur and composite passes.
    sampler: wgpu::Sampler,
    /// The bind groups for the passes. Building a bind group every frame is
    /// pure overhead — they only change when the layers are resized.
    bind_groups: BindGroups,
    /// Screen width in pixels.
    width: u32,
    /// Screen height in pixels.
    height: u32,
}

impl FrameRenderer {
    /// Create the frame renderer for the given surface format and size.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
        let target = Target::new(device, width, height, surface_format)
            .expect("ast-render: failed to create the frame target");

        let layers = Self::create_layers(device, width, height, surface_format);

        let shape_pass = ShapePass::new(device, queue, surface_format, width as f32, height as f32);

        let text_pass = TextPass::new(
            device,
            queue,
            surface_format,
            width as f32,
            height as f32,
            1024.0,
            1024.0,
        );

        let blur_pass = BlurPass::new(device, surface_format, width, height);
        let composite_pass = CompositePass::new(device, queue, surface_format);
        let profiler = FrameProfiler::new(device);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("frame renderer sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let bind_groups = Self::create_bind_groups(
            device,
            &layers,
            &blur_pass,
            &text_pass,
            &composite_pass,
            &sampler,
            queue,
        );

        Self {
            target,
            layers,
            shape_pass,
            text_pass,
            blur_pass,
            composite_pass,
            profiler,
            sampler,
            bind_groups,
            width,
            height,
        }
    }

    /// Build the bind groups for the passes that sample a layer.
    fn create_bind_groups(
        device: &wgpu::Device,
        layers: &Layers,
        blur_pass: &BlurPass,
        text_pass: &TextPass,
        composite_pass: &CompositePass,
        sampler: &wgpu::Sampler,
        queue: &wgpu::Queue,
    ) -> BindGroups {
        let scratch_view = blur_pass
            .scratch_view()
            .expect("the blur pass must have a scratch texture")
            .clone();

        // The text pass samples the glyph atlas. Until the atlas has real
        // content, the content layer stands in for it.
        let text = text_pass.bind_group_for(device, &layers.content_view, sampler);

        // The blur pass samples the content layer, then its own scratch.
        let blur_source = blur_pass.bind_group_for(device, &layers.content_view, sampler);
        let blur_scratch = blur_pass.bind_group_for(device, &scratch_view, sampler);

        // The composite pass samples the backdrop, the shapes and the text.
        let sources = [
            (&layers.backdrop_view, sampler),
            (&layers.shape_view, sampler),
            (&layers.text_view, sampler),
        ];
        let composite = composite_pass.bind_group_for(device, queue, &sources);

        BindGroups {
            text,
            blur_source,
            blur_scratch,
            composite,
        }
    }

    fn create_layers(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Layers {
        let make = |label: &str| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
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
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        };

        let content = make("frame renderer content layer");
        let shape = make("frame renderer shape layer");
        let text = make("frame renderer text layer");
        let backdrop = make("frame renderer backdrop layer");

        let content_view = content.create_view(&wgpu::TextureViewDescriptor::default());
        let shape_view = shape.create_view(&wgpu::TextureViewDescriptor::default());
        let text_view = text.create_view(&wgpu::TextureViewDescriptor::default());
        let backdrop_view = backdrop.create_view(&wgpu::TextureViewDescriptor::default());

        Layers {
            content,
            content_view,
            shape,
            shape_view,
            text,
            text_view,
            backdrop,
            backdrop_view,
        }
    }

    /// Resize the renderer and all its layer textures.
    pub fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.target.resize(device, width, height);
        self.layers = Self::create_layers(device, width, height, self.target.format());
        self.shape_pass
            .set_screen_size(queue, width as f32, height as f32);
        self.text_pass
            .set_screen_size(queue, width as f32, height as f32, 1024.0, 1024.0);
        self.blur_pass
            .resize(device, width, height, self.target.format());
        self.bind_groups = Self::create_bind_groups(
            device,
            &self.layers,
            &self.blur_pass,
            &self.text_pass,
            &self.composite_pass,
            &self.sampler,
            queue,
        );
    }

    /// Upload the shapes to draw this frame.
    pub fn write_shapes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rects: &[RoundRect],
    ) {
        self.shape_pass.write_instances(device, queue, rects);
    }

    /// Upload the glyphs to draw this frame.
    pub fn write_glyphs(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        glyphs: &[PositionedGlyph],
    ) {
        self.text_pass.write_instances(device, queue, glyphs);
    }

    /// Render one frame into the given surface texture view.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_view: &wgpu::TextureView,
    ) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame renderer encoder"),
        });

        // --- Content pass: clears the content layer (the desktop behind). ---
        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("content pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layers.content_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            drop(rpass);
        }

        // --- Shape pass: clears the shape layer, then draws the rects. ---
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shape pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layers.shape_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.profiler.begin(&mut rpass, Pass::Shape);
            self.shape_pass.draw(&mut rpass);
            self.profiler.end(&mut rpass, Pass::Shape);
        }

        // --- Text pass: clears the text layer, then draws the glyphs. ---
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("text pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layers.text_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.profiler.begin(&mut rpass, Pass::Text);
            self.text_pass.draw(&mut rpass, &self.bind_groups.text);
            self.profiler.end(&mut rpass, Pass::Text);
        }

        // --- Blur pass: horizontal into the scratch, vertical into the backdrop. ---
        //
        // The blur is separable: the horizontal pass writes to the scratch
        // texture, the vertical pass reads that and writes the backdrop.
        {
            // The horizontal pass writes to the blur pass's scratch texture.
            let scratch_view = self
                .blur_pass
                .scratch_view()
                .expect("the blur pass must have a scratch texture")
                .clone();
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blur horizontal pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &scratch_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            // The blur pass is timed as a whole: the begin timestamp goes in
            // the horizontal pass and the end timestamp in the vertical one.
            self.profiler.begin(&mut rpass, Pass::Blur);
            self.blur_pass
                .draw_horizontal(&mut rpass, &self.bind_groups.blur_source);
            drop(rpass);

            // The vertical pass.
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blur vertical pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layers.backdrop_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.blur_pass
                .draw_vertical(&mut rpass, &self.bind_groups.blur_scratch);
            self.profiler.end(&mut rpass, Pass::Blur);
        }

        // --- Composite pass: the blurred backdrop plus the crisp foreground. ---
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("composite pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: surface_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.profiler.begin(&mut rpass, Pass::Composite);
            self.composite_pass
                .draw(&mut rpass, &self.bind_groups.composite);
            self.profiler.end(&mut rpass, Pass::Composite);
        }

        // Resolve the timestamp queries for the frame profiler.
        self.profiler.resolve(&mut encoder);

        queue.submit(Some(encoder.finish()));
    }

    /// Ask the profiler to read the last frame's timings back.
    ///
    /// The readback is asynchronous; call `timings` on a later frame to pick
    /// them up. This also turns the profiler on, because the queries have to
    /// be resolved for there to be anything to read.
    pub fn request_timings(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.profiler.set_enabled(true);

        // Resolve the queries that the last frame wrote, then copy them into
        // the readback buffer. This is a separate submission so the copy
        // happens after the frame's draws.
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame profiler resolve"),
        });
        self.profiler.resolve(&mut encoder);
        queue.submit(Some(encoder.finish()));

        self.profiler.request_readback(device);
    }

    /// Turn the frame profiler on or off.
    ///
    /// While it is off, no timestamps are resolved, so a frame costs no
    /// extra copy.
    pub fn set_profiler_enabled(&mut self, enabled: bool) {
        self.profiler.set_enabled(enabled);
    }

    /// The per-pass timings, if the last readback has landed.
    pub fn timings(&mut self, device: &wgpu::Device) -> Option<FrameTimings> {
        self.profiler.poll(device)
    }

    /// The offscreen render target.
    pub fn target(&self) -> &Target {
        &self.target
    }

    /// The GPU timestamp query profiler.
    pub fn profiler(&self) -> &FrameProfiler {
        &self.profiler
    }

    /// Screen width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Screen height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
}
