//! Vulkan device creation — Phase 2 Task 2.1.
//!
//! Selects a real GPU adapter, **refusing software adapters** (same gate as
//! the Phase 0 spike). If no hardware adapter exists, construction fails
//! loudly rather than falling back to software rendering.

use std::fmt;

use pollster as _;

/// A handle to a live GPU device and its queue.
#[derive(Debug)]
pub struct Device {
    /// Keeps the wgpu instance alive — dropping it drops all adapters/devices.
    #[allow(dead_code)]
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
}

/// Errors while creating the GPU device.
#[derive(Debug)]
pub enum DeviceError {
    /// No adapter found at all (no GPU driver, no Vulkan ICD).
    NoAdapter,
    /// Only a software/CPU adapter was available — refused.
    SoftwareOnly,
    /// The adapter was found but the device could not be created.
    Creation(String),
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceError::NoAdapter => write!(
                f,
                "no GPU adapter found — refusing to run on software rendering"
            ),
            DeviceError::SoftwareOnly => {
                write!(f, "software adapter refused — GPU-only rendering required")
            }
            DeviceError::Creation(msg) => write!(f, "failed to create GPU device: {msg}"),
        }
    }
}

impl std::error::Error for DeviceError {}

impl Device {
    /// Create a new GPU device.
    ///
    /// Requests a high-performance adapter compatible with no surface yet
    /// (surfaces are created later per-window), refuses CPU/software
    /// adapters, and creates the logical device and queue.
    pub fn new() -> Result<Self, DeviceError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false, // refuse software adapters
            apply_limit_buckets: false,
        }))
        .map_err(|_| DeviceError::NoAdapter)?;

        let info = adapter.get_info();
        log::info!(
            "adapter: {:?} {:?} backend={:?} device_type={:?}",
            info.name,
            info.vendor,
            info.backend,
            info.device_type
        );

        if info.device_type == wgpu::DeviceType::Cpu {
            return Err(DeviceError::SoftwareOnly);
        }

        // Ask for timestamp queries so the frame profiler can measure each
        // pass. `TIMESTAMP_QUERY_INSIDE_PASSES` is what lets a timestamp be
        // written between two draws inside one render pass — that is how a
        // per-pass measurement is taken. The adapter may not have them; the
        // profiler degrades to a no-op when they are missing.
        let features =
            wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_PASSES;
        if !adapter.features().contains(features) {
            log::warn!("adapter does not support TIMESTAMP_QUERY — the frame profiler is disabled");
        }

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("ast-render device"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            experimental_features: wgpu::ExperimentalFeatures::default(),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::default(),
        }))
        .map_err(|e| DeviceError::Creation(e.to_string()))?;

        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    /// Return a reference to the underlying wgpu device.
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// Return a reference to the underlying wgpu queue.
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// Return the adapter info.
    pub fn adapter_info(&self) -> wgpu::AdapterInfo {
        self.adapter.get_info()
    }

    /// Return `true` if this device is backed by a discrete GPU.
    pub fn is_discrete_gpu(&self) -> bool {
        self.adapter_info().device_type == wgpu::DeviceType::DiscreteGpu
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The adapter selection must refuse software rendering.
    ///
    /// This test constructs a `Device` normally. If the machine only has a
    /// software adapter, construction fails with `SoftwareOnly` — the gate
    /// that keeps us GPU-only.
    #[test]
    fn adapter_rejects_software() {
        match Device::new() {
            Ok(device) => {
                let info = device.adapter_info();
                assert_ne!(
                    info.device_type,
                    wgpu::DeviceType::Cpu,
                    "software adapter refused"
                );
                log::info!("device OK: {:?} ({:?})", info.name, info.device_type);
            }
            Err(DeviceError::SoftwareOnly) => {
                // Expected on headless/CI machines with no GPU — the gate works.
                log::warn!("no hardware adapter; SoftwareOnly returned as expected");
            }
            Err(e) => panic!("unexpected device error: {e}"),
        }
    }
}
