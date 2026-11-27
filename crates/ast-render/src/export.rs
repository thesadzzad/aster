//! dma-buf export — Phase 2 Task 2.6.
//!
//! Aster renders into a dma-buf that the compositor hands out, so the pixels
//! never cross the bus as a CPU copy. The buffer is allocated through GBM
//! (the DRM buffer manager), imported into the Vulkan device, and rendered
//! into directly.
//!
//! GPU-only rendering, no software fallback — if the GPU path fails, the
//! shell fails loudly.

use std::fmt;

use crate::target::TargetError;

/// An exported dma-buf.
///
/// The file descriptor is owned by this struct and closed when it is dropped.
#[derive(Debug)]
pub struct DmaBuf {
    /// The dma-buf file descriptor.
    fd: std::os::fd::OwnedFd,
    /// The size of the buffer in bytes.
    size: u64,
    /// The DRM format modifier of the buffer.
    drm_modifier: u64,
    /// The stride of the buffer in bytes.
    stride: u64,
}

impl DmaBuf {
    /// The dma-buf file descriptor.
    pub fn as_raw_fd(&self) -> std::os::fd::RawFd {
        use std::os::fd::AsRawFd;
        self.fd.as_raw_fd()
    }

    /// Take ownership of the file descriptor.
    pub fn into_owned_fd(self) -> std::os::fd::OwnedFd {
        self.fd
    }

    /// The size of the buffer in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The DRM format modifier of the buffer.
    pub fn drm_modifier(&self) -> u64 {
        self.drm_modifier
    }

    /// The stride of the buffer in bytes.
    pub fn stride(&self) -> u64 {
        self.stride
    }
}

/// Errors while exporting a dma-buf.
#[derive(Debug)]
pub enum ExportError {
    /// The export is not supported on this backend.
    Unsupported,
    /// No DRM render node could be opened.
    NoRenderNode,
    /// The buffer allocation failed.
    Allocation(String),
    /// The device does not expose a Vulkan HAL device.
    NoVulkanDevice,
    /// The driver refused to import the dma-buf.
    Import(String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::Unsupported => {
                write!(f, "dma-buf export is not supported on this backend")
            }
            ExportError::NoRenderNode => {
                write!(f, "no DRM render node could be opened")
            }
            ExportError::Allocation(msg) => {
                write!(f, "the buffer allocation failed: {msg}")
            }
            ExportError::NoVulkanDevice => {
                write!(f, "the device does not expose a Vulkan HAL device")
            }
            ExportError::Import(msg) => {
                write!(f, "the driver refused to import the dma-buf: {msg}")
            }
        }
    }
}

impl std::error::Error for ExportError {}

impl From<ExportError> for TargetError {
    fn from(e: ExportError) -> Self {
        match e {
            ExportError::Unsupported => TargetError::ExportUnsupported,
            other => TargetError::Export(other.to_string()),
        }
    }
}

/// A dma-buf allocated on the GPU, ready to be rendered into.
///
/// The buffer is created through GBM and imported into the Vulkan device.
/// Rendering into it and handing the file descriptor to a client is a
/// zero-copy handover: the client maps the same GPU memory.
pub struct DmaBufTarget {
    /// The dma-buf and its layout.
    buf: DmaBuf,
    /// The texture that was imported from the dma-buf.
    texture: wgpu::Texture,
    /// The view of the imported texture.
    view: wgpu::TextureView,
    /// The width in pixels.
    width: u32,
    /// The height in pixels.
    height: u32,
}

impl DmaBufTarget {
    /// Allocate a dma-buf and import it into the Vulkan device.
    ///
    /// `format` must be a format GBM can allocate and Vulkan can import.
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Result<Self, ExportError> {
        let (fd, size, drm_modifier, stride) = allocate_dma_buf(width, height, format)?;

        // Import the dma-buf into the GPU.
        let hal_device = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }
            .ok_or(ExportError::NoVulkanDevice)?;

        // The Vulkan import takes ownership of the file descriptor, so hand
        // it a duplicate and keep the original for the dma-buf.
        let import_fd = fd
            .try_clone()
            .map_err(|e| ExportError::Import(format!("cannot duplicate the fd: {e}")))?;

        let desc = wgpu::hal::TextureDescriptor {
            label: Some("ast-render dma-buf target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            format,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::wgt::TextureUses::COLOR_TARGET
                | wgpu::wgt::TextureUses::COPY_SRC
                | wgpu::wgt::TextureUses::COPY_DST,
            memory_flags: wgpu::hal::MemoryFlags::empty(),
            view_formats: Vec::new(),
        };

        let hal_texture =
            unsafe { hal_device.texture_from_dmabuf_fd(import_fd, &desc, drm_modifier, stride, 0) }
                .map_err(|e| ExportError::Import(e.to_string()))?;

        let texture = unsafe {
            device.create_texture_from_hal::<wgpu::hal::api::Vulkan>(
                hal_texture,
                &wgpu::TextureDescriptor {
                    label: Some("ast-render dma-buf target"),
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
                        | wgpu::TextureUsages::COPY_SRC
                        | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                },
                wgpu::wgt::TextureUses::COLOR_TARGET,
            )
        };

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Ok(Self {
            buf: DmaBuf {
                fd,
                size,
                drm_modifier,
                stride,
            },
            texture,
            view,
            width,
            height,
        })
    }

    /// The texture that was imported from the dma-buf.
    pub fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }

    /// The view of the imported texture.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// The dma-buf and its layout.
    pub fn dma_buf(&self) -> &DmaBuf {
        &self.buf
    }

    /// The width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }
}

/// The GBM format for a wgpu texture format.
#[cfg(unix)]
fn gbm_format(format: wgpu::TextureFormat) -> Option<gbm::Format> {
    use gbm::Format;
    Some(match format {
        wgpu::TextureFormat::R8Unorm => Format::R8,
        wgpu::TextureFormat::Rg8Unorm => Format::Rg88,
        wgpu::TextureFormat::Rgba8Unorm => Format::Xrgb8888,
        wgpu::TextureFormat::Rgba8UnormSrgb => Format::Xrgb8888,
        wgpu::TextureFormat::Bgra8Unorm => Format::Xbgr8888,
        wgpu::TextureFormat::Bgra8UnormSrgb => Format::Xbgr8888,
        wgpu::TextureFormat::R16Uint => Format::R16,
        _ => return None,
    })
}

/// Allocate a dma-buf on the GPU through GBM.
///
/// Returns the file descriptor, the buffer size in bytes, the DRM format
/// modifier and the stride.
#[cfg(unix)]
fn allocate_dma_buf(
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> Result<(std::os::fd::OwnedFd, u64, u64, u64), ExportError> {
    use gbm::{BufferObjectFlags, Device, Format};

    let gbm_format = gbm_format(format).ok_or(ExportError::Unsupported)?;

    // Find a render node we can allocate buffers on.
    let card = std::fs::read_dir("/dev/dri")
        .map_err(|e| ExportError::Allocation(format!("cannot read /dev/dri: {e}")))?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if name.starts_with("renderD") {
                Some(path)
            } else {
                None
            }
        })
        .next()
        .ok_or(ExportError::NoRenderNode)?;

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&card)
        .map_err(|e| ExportError::Allocation(format!("cannot open {}: {e}", card.display())))?;

    let device = Device::new(file)
        .map_err(|e| ExportError::Allocation(format!("cannot create a GBM device: {e}")))?;

    // Ask for a linear buffer: the Vulkan importer wants a plain layout it
    // can render into directly.
    let bo = device
        .create_buffer_object_with_modifiers2::<()>(
            width,
            height,
            gbm_format,
            [gbm::Modifier::Linear].into_iter(),
            BufferObjectFlags::LINEAR | BufferObjectFlags::RENDERING,
        )
        .map_err(|e| ExportError::Allocation(format!("cannot create a GBM buffer: {e}")))?;

    let stride = u64::from(bo.stride());
    let size = u64::from(bo.width()) * u64::from(bo.height()) * u64::from(bo.bpp()) / 8;
    let drm_modifier = u64::from(bo.modifier());

    let fd = bo
        .fd()
        .map_err(|e| ExportError::Allocation(format!("cannot export the buffer: {e}")))?;

    // Keep the format import in scope so the two stay in sync.
    let _: Format = gbm_format;

    Ok((fd, size, drm_modifier, stride))
}

/// Allocate a dma-buf on the GPU through GBM.
#[cfg(not(unix))]
fn allocate_dma_buf(
    _width: u32,
    _height: u32,
    _format: wgpu::TextureFormat,
) -> Result<(std::os::fd::OwnedFd, u64, u64, u64), ExportError> {
    Err(ExportError::Unsupported)
}

/// Export a render target as a dma-buf file descriptor.
///
/// Returns the dma-buf `fd` (owned by the caller) and its size in bytes.
/// The export path uses the Vulkan HAL handle directly and never maps the
/// buffer into CPU memory — no readback.
///
/// Returns `ExportUnsupported` on backends where dma-buf export is not
/// available through wgpu's public API.
pub fn export_dma_buf(
    _device: &wgpu::Device,
    _target: &crate::target::Target,
) -> Result<(i32, u64), TargetError> {
    // A wgpu-created texture cannot be exported as a dma-buf: the driver
    // allocated its memory without the export flag. Use `DmaBufTarget` to
    // render into a buffer that was allocated for export.
    Err(TargetError::ExportUnsupported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gbm_format_covers_the_common_formats() {
        #[cfg(unix)]
        {
            assert!(gbm_format(wgpu::TextureFormat::Rgba8Unorm).is_some());
            assert!(gbm_format(wgpu::TextureFormat::Bgra8Unorm).is_some());
            assert!(gbm_format(wgpu::TextureFormat::R32Float).is_none());
        }
    }
}
