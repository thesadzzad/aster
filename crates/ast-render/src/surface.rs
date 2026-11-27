//! Surface wrapping a wgpu surface created from raw window handles.
//!
//! Phase 2 Task 2.2 — the surface.

use std::fmt;

/// A wgpu surface created from a raw window + display handle.
pub struct Surface {
    pub(crate) surface: wgpu::Surface<'static>,
}

/// Errors while creating a surface.
#[derive(Debug)]
pub enum SurfaceError {
    /// The surface could not be created from the given handles.
    Create(wgpu::CreateSurfaceError),
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurfaceError::Create(e) => write!(f, "failed to create surface: {e}"),
        }
    }
}

impl std::error::Error for SurfaceError {}

impl Surface {
    /// Create a surface from raw window and display handles.
    ///
    /// # Safety
    ///
    /// The display and window handles must remain valid for the lifetime of
    /// the returned surface. This matches the Phase 0 spike's
    /// `create_surface_unsafe` contract.
    pub unsafe fn new(
        instance: &wgpu::Instance,
        display_handle: wgpu::rwh::RawDisplayHandle,
        window_handle: wgpu::rwh::RawWindowHandle,
    ) -> Result<Self, SurfaceError> {
        let surface = instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(display_handle),
                raw_window_handle: window_handle,
            })
            .map_err(SurfaceError::Create)?;
        Ok(Self { surface })
    }

    /// Configure the surface for presentation.
    pub fn configure(
        &self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
        present_mode: wgpu::PresentMode,
        alpha_mode: wgpu::CompositeAlphaMode,
    ) {
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        self.surface.configure(device, &config);
    }

    /// Acquire the next frame texture.
    pub fn acquire(&self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex) => Some(tex),
            wgpu::CurrentSurfaceTexture::Suboptimal(tex) => Some(tex),
            _ => None,
        }
    }

    /// Return the underlying wgpu surface.
    pub fn wgpu_surface(&self) -> &wgpu::Surface<'static> {
        &self.surface
    }
}
