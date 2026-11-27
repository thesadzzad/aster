# 02 — `ast-render`

**The GPU. The only crate that touches the graphics card.**

Owns the device, the drawing passes, the glyph atlas, and exporting finished frames to the compositor.

**Depends on:** `ast-core`, `wgpu`, `naga`, `cosmic-text`, `fontdb`, `rustybuzz`, `swash`, `glam`, `bytemuck`
**Used by:** `ast-shell`, `ast-greeter`, `ast-files`
**Contains `unsafe`:** yes — GPU buffer handling. Every block needs a `// SAFETY:` comment.

## Files

| File | What lives there |
|---|---|
| `src/lib.rs` | Module declarations, re-exports, `#![deny(unsafe_code)]` with local allows |
| `src/device.rs` | Creating the GPU device, choosing the adapter |
| `src/surface.rs` | A drawable surface: the buffer we draw into |
| `src/target.rs` | The render target: what we are drawing onto |
| `src/atlas/mod.rs` | The glyph atlas |
| `src/atlas/glyph.rs` | `Glyph` — one cached shaped glyph |
| `src/atlas/texture.rs` | The atlas texture, and how it grows |
| `src/text/mod.rs` | Text layout |
| `src/text/shaper.rs` | Turning text into shaped glyphs |
| `src/text/cache.rs` | The shaping cache |
| `src/draw.rs` | `DrawList` — the list of things to draw |
| `src/pass/mod.rs` | The `Pass` trait and the pass list |
| `src/pass/shape.rs` | The shape pass: rectangles, strokes, rounded corners |
| `src/pass/text.rs` | The text pass: glyph quads |
| `src/pass/blur.rs` | The backdrop blur pass |
| `src/pass/composite.rs` | Merging everything into the target |
| `src/shader/shape.wgsl` | The shape shader |
| `src/shader/text.wgsl` | The text shader |
| `src/shader/blur.wgsl` | The blur shader |
| `src/shader/composite.wgsl` | The composite shader |
| `src/export.rs` | Exporting a finished frame as a GPU buffer handle |

## Public API

### `device.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Vulkan,
    Gl,
}

#[derive(Debug, Clone)]
pub struct AdapterInfo {
    pub backend: Backend,
    pub name: String,
    pub driver: String,
    /// True when the adapter is a software rasteriser.
    pub software: bool,
}

/// Create the GPU device.
///
/// Refuses to start on a software adapter. A software path is a 1fps bug
/// waiting for a slow GPU — see ADR-0008.
pub fn create_device(
    surface: Option<&wgpu::Surface<'static>>,
) -> Result<(wgpu::Device, wgpu::Queue, AdapterInfo), RenderError>;

/// Ask the driver for the best adapter, preferring Vulkan.
pub fn choose_adapter(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'static>>,
) -> Result<wgpu::Adapter, RenderError>;
```

**Internal notes:**
- The adapter list is filtered: `info.device_type == DeviceType::DiscreteGpu` first, then `IntegratedGpu`, then everything else.
- **A `Cpu` adapter is a hard error.** `RenderError::SoftwareAdapter`.
- Vulkan is requested before GL. wgpu handles both; the preference is one line.
- The device is created with `backends` from the chosen adapter only, so wgpu cannot silently pick a different one.
- `limits` are raised to the adapter's maximum, but `max_texture_dimension_2d` is clamped so a huge limit cannot allocate a huge atlas.

```rust
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("no suitable GPU adapter found")]
    NoAdapter,
    #[error("software rendering is not supported: {0}")]
    SoftwareAdapter(String),
    #[error("GPU device lost: {0}")]
    DeviceLost(String),
    #[error("shader compile failed: {0}")]
    Shader(String),
    #[error("surface creation failed: {0}")]
    Surface(String),
}
```

### `target.rs`

```rust
/// What we draw onto.
pub enum Target {
    /// A texture we own. Used for the offscreen pass and for blur intermediates.
    Texture(wgpu::Texture, wgpu::TextureView),
    /// A texture imported from a GPU buffer handle.
    Imported(wgpu::Texture, wgpu::TextureView),
}

/// Create a render target of a given size and format.
pub fn create_texture_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> Target;
```

### `surface.rs`

```rust
/// One drawable surface. In practice, one per panel: the menu bar, the dock,
/// the island, the launcher.
pub struct Surface {
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
    target: Target,
    view: wgpu::TextureView,
}

impl Surface {
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Self;

    /// Resize. Recreates the texture. The caller must re-lay-out.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32);

    pub fn view(&self) -> &wgpu::TextureView;

    /// Export the finished frame so the compositor can use it without a copy.
    pub fn export(&self, device: &wgpu::Device) -> Result<ExportedBuffer, RenderError>;
}
```

### `draw.rs`

```rust
/// A rounded rectangle with a fill and an optional stroke.
#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub rect: Rect,
    pub corner_radius: f32,
    pub fill: [f32; 4],       // RGBA, 0..1
    pub stroke: Option<[f32; 4]>,
    pub stroke_width: f32,
}

/// A run of glyphs, ready to draw.
#[derive(Debug, Clone, Copy)]
pub struct TextRun {
    pub atlas_rect: [f32; 4],   // x, y, width, height in atlas space
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

/// Everything to draw this frame.
#[derive(Debug, Clone, Default)]
pub struct DrawList {
    pub shapes: Vec<Shape>,
    pub texts: Vec<TextRun>,
    /// Which parts of the target need redrawing.
    pub dirty: Option<Rect>,
}

impl DrawList {
    pub fn clear(&mut self);
    /// Mark a rectangle as needing redraw. Repeated calls union.
    pub fn mark_dirty(&mut self, rect: Rect);
    pub fn is_dirty(&self) -> bool;
}
```

**Internal notes:**
- `shapes` and `texts` are `Vec`s with capacity reserved up front. The frame loop must not reallocate. `DrawList::with_capacity` is used by the caller.
- `dirty` is `None` when nothing changed, so a frame can be skipped entirely.

### `pass/mod.rs`

```rust
/// One stage of drawing.
pub trait Pass {
    /// The name shown in the frame debugger.
    fn name(&self) -> &'static str;
    /// Set up pipelines and bind groups. Called once, and again on resize.
    fn prepare(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat);
    /// Draw this pass.
    fn run(&mut self, encoder: &mut wgpu::CommandEncoder, target: &Target, list: &DrawList);
    /// The GPU time of the last run, in milliseconds.
    fn last_gpu_ms(&self) -> f32;
}
```

### `pass/shape.rs`

```rust
pub struct ShapePass {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    instance_buffer: wgpu::Buffer,
    instance_capacity: u64,
    gpu_times: Vec<f64>,
}
```

**Internal notes:**
- All shapes in a frame go into **one** instanced draw call. The instance buffer holds `{ rect, radius, fill, stroke, stroke_width }` per shape.
- The instance buffer grows in powers of two and is never shrunk during a session.
- Vertex data is a single triangle strip of four vertices. The vertex shader builds the quad from `vertex_index`.

### `pass/text.rs`

```rust
pub struct TextPass {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    instance_buffer: wgpu::Buffer,
    instance_capacity: u64,
    gpu_times: Vec<f64>,
}
```

**Internal notes:**
- Same one-draw-call rule as shapes. One instance per glyph quad.
- The atlas texture is bound once. Two atlas layers (rasterized and vector) means two bind groups and two draws. Still two draws total, not two per string.

### `pass/blur.rs`

```rust
/// Backdrop blur, computed at reduced resolution.
pub struct BlurPass {
    horizontal_pipeline: wgpu::RenderPipeline,
    vertical_pipeline: wgpu::RenderPipeline,
    downsample_pipeline: wgpu::RenderPipeline,
    intermediate: Target,
    /// 2 = half resolution, 4 = quarter.
    pub downsample: u32,
    pub radius: f32,
    gpu_times: Vec<f64>,
}

impl BlurPass {
    pub fn new(device: &wgpu::Device) -> Self;
    /// Blur the contents of `source` into `target`.
    pub fn run(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        device: &wgpu::Device,
        source: &Target,
        target: &Target,
        clip: Rect,
    );
}
```

**Internal notes:**
- **The blur is the most expensive thing we draw.** It runs at quarter resolution by default and is upscaled on sampling. The visual difference is negligible; the fill-rate cost drops 16×.
- Two passes: horizontal then vertical. A single-pass "box blur" leaves visible artefacts on rounded corners.
- The intermediate texture is allocated at `source_width / downsample`.
- When quality is degraded (see below), the caller skips this pass entirely and uses a flat fill.

### `atlas/mod.rs`

```rust
/// Caches shaped glyphs in a GPU texture.
pub struct GlyphAtlas {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// The free rectangles left in the texture.
    free: Vec<Rect>,
    /// How full the texture is, 0..1.
    occupancy: f32,
    size: u32,
    /// The rasterized layer, for small sizes.
    raster: wgpu::Texture,
    raster_view: wgpu::TextureView,
    /// The vector layer, for large sizes.
    vector: wgpu::Texture,
    vector_view: wgpu::TextureView,
}
```

**Internal notes:**
- **Two layers.** Rasterized glyphs for sizes up to about 24px (hinted, crisp, fast). Vector outlines for larger sizes (scalable, sharp when zoomed). This is the `glyphon` technique.
- The texture grows by doubling when it is more than 75% full. Never shrinks.
- Free space is tracked as a list of rectangles. Allocation takes the first rectangle that fits.
- The atlas is **per-process**, shared by every surface. One atlas for the whole shell.

### `atlas/glyph.rs`

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub font_id: u32,
    pub glyph_id: u32,
    pub size: u16,
    pub subpixel: u8,
    pub raster: bool,
}

pub struct Glyph {
    pub key: GlyphKey,
    /// Where in the atlas, in pixels.
    pub atlas_rect: Rect,
    /// How far to move the pen, in pixels.
    pub advance: (f32, f32),
    /// Where the glyph sits relative to the pen, in pixels.
    pub bearing: (f32, f32),
}
```

### `text/shaper.rs`

```rust
pub struct Shaper {
    font_db: fontdb::Database,
    font_system: cosmic_text::FontSystem,
    buffer: cosmic_text::Buffer,
}

impl Shaper {
    pub fn new() -> Self;
    /// Shape a string with a given font and size.
    /// Returns positioned glyphs.
    pub fn shape(&mut self, text: &str, font: &str, size: f32) -> Vec<PositionedGlyph>;
    /// Shape a paragraph, honouring line breaks.
    pub fn layout_paragraph(
        &mut self,
        text: &str,
        font: &str,
        size: f32,
        max_width: Option<f32>,
    ) -> Paragraph;
}

pub struct PositionedGlyph {
    pub glyph_id: u32,
    pub font_id: u32,
    pub advance: (f32, f32),
    pub offset: (f32, f32),
    pub cluster: usize,
}

pub struct Paragraph {
    pub lines: Vec<Line>,
    pub width: f32,
    pub height: f32,
}

pub struct Line {
    pub glyphs: Vec<PositionedGlyph>,
    pub width: f32,
    pub baseline: f32,
}
```

### `text/cache.rs`

```rust
/// Caches shaped text. Shaping is the classic 2-8ms stall.
pub struct ShapingCache {
    entries: LruCache<ShapeKey, Arc<Paragraph>>,
    capacity: usize,
    hits: u64,
    misses: u64,
}

impl ShapingCache {
    pub fn new(capacity: usize) -> Self;
    /// Get a shaped paragraph, or shape it and store it.
    pub fn get_or_shape(
        &mut self,
        shaper: &mut Shaper,
        text: &str,
        font: &str,
        size: f32,
        max_width: Option<f32>,
    ) -> Arc<Paragraph>;
    pub fn hit_rate(&self) -> f64;
}
```

**Internal notes:**
- Capacity is 2000 entries by default.
- The cache key includes the text, font, size, and max width. A different width is a different layout.
- The hit rate is exported in the frame debugger. If it is below 80%, something is re-shaping every frame — that is a bug worth catching.

### `export.rs`

```rust
/// A finished frame, ready for the compositor.
pub struct ExportedBuffer {
    pub buffer: wgpu::Buffer,
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
}

impl ExportedBuffer {
    /// The handle the compositor imports. This is a file descriptor, not a copy.
    pub fn dmabuf_fd(&self) -> Result<OwnedFd, RenderError>;
}
```

**Internal notes:**
- The export uses `wgpu::Texture::copy_texture_to_buffer` into a buffer with `COPY_SRC`, then exports that buffer as a dma-buf.
- **The pixel data is never read back to the CPU.** A readback here would break the frame budget.
- The format negotiated with the compositor is part of `ast-protocol`, so both sides agree.

## The frame loop, as it uses this crate

```rust
// In ast-shell, once per frame:
let mut list = DrawList::with_capacity(capacity_hint);
list.clear();

// 1. The UI walks its tree and produces shapes and text runs.
ui.paint(&mut list, &mut shaper, &mut atlas, &mut cache);

// 2. Only if something changed do we draw.
if !list.is_dirty() {
    continue;   // skip the frame entirely
}

// 3. Record the passes.
let mut encoder = device.create_command_encoder(&Default::default());
shape_pass.run(&mut encoder, &target, &list);
text_pass.run(&mut encoder, &target, &list);
blur_pass.run(&mut encoder, &device, &source, &target, list.dirty.unwrap());
composite_pass.run(&mut encoder, &target, &list);

// 4. Submit.
queue.submit(Some(encoder.finish()));
```

**Internal notes:**
- The blur pass reads the *previous* frame's target (the content behind the panel). That is why the target is a texture, not the swapchain image directly.
- The frame profiler wraps each pass in a timestamp query when the `profiling` feature is on.

## The tests that must exist

| Test | What it checks |
|---|---|
| `adapter_rejects_software` | A software adapter produces `RenderError::SoftwareAdapter`, not a device |
| `draw_list_marks_dirty_union` | Two dirty rects merge into their union |
| `draw_list_clear_resets` | Clearing empties the shapes and the texts |
| `atlas_allocates_without_overlap` | No two glyphs in the atlas overlap |
| `atlas_grows_when_full` | Crossing 75% occupancy doubles the texture |
| `shaping_cache_hits` | Shaping the same string twice hits the cache |
| `shaping_cache_misses_on_width_change` | A different max width is a different key |
| `blit_no_readback` | The export path never maps the buffer to the CPU |

## Next

- [03 ast-ui](03%20ast-ui.md) — what draws into this
- [08 Packages](08%20Packages.md) — the pinned versions
