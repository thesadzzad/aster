//! GPU rendering for Aster.
//!
//! Phase 2 — `ast-render`. This crate owns the GPU: Vulkan device, surface,
//! shape pass, text, blur, composite, dma-buf export.
//!
//! GPU-only rendering, no software fallback — if the GPU path fails, the
//! shell fails loudly. See ADR-0008.

mod atlas;
mod device;
mod export;
mod frame;
mod pass;
mod profiler;
mod surface;
mod target;
mod text;

pub use atlas::glyph::GlyphId;
pub use atlas::texture::AtlasTexture;
pub use device::{Device, DeviceError};
pub use export::{export_dma_buf, DmaBuf, DmaBufTarget, ExportError};
pub use frame::FrameRenderer;
pub use pass::blur::BlurPass;
pub use pass::composite::CompositePass;
pub use pass::shape::{RoundRect, ShapePass};
pub use pass::text::{PositionedGlyph, TextPass};
pub use profiler::{FrameProfiler, FrameTimings, Pass, PassTiming};
pub use surface::{Surface, SurfaceError};
pub use target::{Target, TargetError};
pub use text::cache::Cache;
pub use text::shaper::{ShapeId, ShapedGlyph, ShapedRun, Shaper};
