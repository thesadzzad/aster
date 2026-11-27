//! Render target: a resizable GPU texture with a view and dma-buf export.
//!
//! Phase 2 Task 2.2 — the target.

use std::fmt;

/// A render target: a texture with a view, resizable, and exportable as a dma-buf.
pub struct Target {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    pub(crate) format: wgpu::TextureFormat,
    pub(crate) size: wgpu::Extent3d,
}

impl fmt::Debug for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Target")
            .field("format", &self.format)
            .field("size", &self.size)
            .finish()
    }
}

/// Errors while creating or exporting a target.
#[derive(Debug)]
pub enum TargetError {
    /// The texture could not be created.
    Create(String),
    /// The texture view could not be created.
    View(String),
    /// dma-buf export is not supported on this backend.
    ExportUnsupported,
    /// The dma-buf export failed for some other reason.
    Export(String),
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TargetError::Create(msg) => write!(f, "failed to create target texture: {msg}"),
            TargetError::View(msg) => write!(f, "failed to create target view: {msg}"),
            TargetError::ExportUnsupported => {
                write!(f, "dma-buf export not supported on this backend")
            }
            TargetError::Export(msg) => {
                write!(f, "dma-buf export failed: {msg}")
            }
        }
    }
}

impl std::error::Error for TargetError {}

impl Target {
    /// Create a render target texture with the given size and format.
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Result<Self, TargetError> {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ast-render target"),
            size,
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
        Ok(Self {
            texture,
            view,
            format,
            size,
        })
    }

    /// Resize the target. Recreates the texture and view if the size changed.
    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        if width == self.size.width && height == self.size.height {
            return;
        }
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ast-render target"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.texture = texture;
        self.view = view;
        self.size = size;
    }

    /// Return the target's size.
    pub fn size(&self) -> (u32, u32) {
        (self.size.width, self.size.height)
    }

    /// Return the target's texture view.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Return the target's texture.
    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    /// Return the target's texture format.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Export this target's texture as a dma-buf file descriptor.
    ///
    /// Returns the dma-buf `fd` (owned by the caller) and its size in bytes.
    /// The export path uses the Vulkan HAL handle directly and never maps the
    /// buffer into CPU memory — no readback.
    ///
    /// Returns `ExportUnsupported` on backends where dma-buf export is not
    /// available through wgpu's public API.
    pub fn export_dma_buf(&self, device: &wgpu::Device) -> Result<(i32, u64), TargetError> {
        crate::export::export_dma_buf(device, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_error_display() {
        let e = TargetError::ExportUnsupported;
        assert!(!e.to_string().is_empty());
    }
}
