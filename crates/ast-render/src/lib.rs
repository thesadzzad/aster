//! GPU rendering for Aster.
//!
//! Phase 2 — `ast-render`. This crate owns the GPU: Vulkan device, surface,
//! shape pass, text, blur, composite, dma-buf export.
//!
//! GPU-only rendering, no software fallback — if the GPU path fails, the
//! shell fails loudly. See ADR-0008.

mod device;
mod pass;
mod surface;
mod target;

pub use device::Device;
pub use pass::shape::RoundRect;
pub use pass::shape::ShapePass;
pub use surface::Surface;
pub use target::Target;
