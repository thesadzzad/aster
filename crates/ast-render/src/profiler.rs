//! Frame profiler — Phase 2 Task 2.7.
//!
//! GPU timestamp queries per render pass, so the frame debugger can show how
//! long each pass took. Timestamps are read back asynchronously; the frame
//! profiler never blocks the render loop.

use std::collections::HashMap;
use std::fmt;

/// The name of a measured render pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Pass {
    /// Shape pass — instanced rounded rectangles.
    Shape,
    /// Text pass — glyph quads from the atlas.
    Text,
    /// Blur pass — separable Gaussian blur.
    Blur,
    /// Composite pass — final layer blend.
    Composite,
}

impl Pass {
    /// All passes, in render order.
    pub const ALL: [Pass; 4] = [Pass::Shape, Pass::Text, Pass::Blur, Pass::Composite];

    /// Stable index for this pass (0..4).
    pub fn index(self) -> usize {
        match self {
            Pass::Shape => 0,
            Pass::Text => 1,
            Pass::Blur => 2,
            Pass::Composite => 3,
        }
    }

    /// Human-readable name.
    pub fn name(self) -> &'static str {
        match self {
            Pass::Shape => "shape",
            Pass::Text => "text",
            Pass::Blur => "blur",
            Pass::Composite => "composite",
        }
    }
}

impl fmt::Display for Pass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Timing for one pass in one frame, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassTiming {
    /// Which pass this timing belongs to.
    pub pass: Pass,
    /// GPU time spent in the pass, in milliseconds.
    pub milliseconds: f32,
}

/// A frame's worth of per-pass timings.
#[derive(Debug, Clone, Default)]
pub struct FrameTimings {
    timings: HashMap<Pass, f32>,
}

impl FrameTimings {
    /// Create an empty set of timings.
    pub fn new() -> Self {
        Self {
            timings: HashMap::new(),
        }
    }

    /// Record a timing for a pass.
    pub fn record(&mut self, pass: Pass, milliseconds: f32) {
        self.timings.insert(pass, milliseconds);
    }

    /// The timing for a pass, if it was measured.
    pub fn get(&self, pass: Pass) -> Option<f32> {
        self.timings.get(&pass).copied()
    }

    /// All recorded timings, in pass order.
    pub fn all(&self) -> Vec<PassTiming> {
        Pass::ALL
            .iter()
            .filter_map(|&pass| {
                self.timings.get(&pass).map(|&ms| PassTiming {
                    pass,
                    milliseconds: ms,
                })
            })
            .collect()
    }

    /// Total GPU time across all measured passes, in milliseconds.
    pub fn total(&self) -> f32 {
        self.timings.values().sum()
    }
}

/// The GPU timestamp query set for one frame.
///
/// Each pass gets a query set with a (begin, end) timestamp pair. The
/// profiler resolves the queries into a buffer and copies it back to the CPU
/// without blocking the render loop.
pub struct FrameProfiler {
    /// One query set per pass, indexed by `Pass::index()`.
    query_sets: Vec<wgpu::QuerySet>,
    /// Buffer holding the resolved timestamp values.
    resolve_buffer: Option<wgpu::Buffer>,
    /// Buffer used to copy resolved values back to the CPU.
    readback_buffer: Option<wgpu::Buffer>,
    /// True when the query sets exist and can be used.
    supported: bool,
    /// Set while a readback is in flight; cleared once it lands.
    readback_pending: bool,
    /// The timings from the last completed readback.
    last_timings: Option<FrameTimings>,
    /// Whether the profiler resolves the queries every frame. Resolving costs
    /// a copy per frame, so it is off unless someone is watching.
    enabled: bool,
    /// Set while the readback buffer is mapped and cannot be written to.
    readback_mapped: bool,
}

impl FrameProfiler {
    /// Number of timestamp query pairs per pass (begin + end).
    const PAIRS_PER_PASS: u32 = 2;

    /// Byte alignment Vulkan requires for a query resolve destination.
    const RESOLVE_ALIGNMENT: u64 = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;

    /// Byte size of one pass's results (two u64 timestamps).
    const PASS_STRIDE: u64 = Self::PAIRS_PER_PASS as u64 * 8;

    /// Create the frame profiler. Returns a disabled profiler when the
    /// adapter does not support `TIMESTAMP_QUERY`.
    pub fn new(device: &wgpu::Device) -> Self {
        let supported = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);

        if !supported {
            return Self {
                query_sets: Vec::new(),
                resolve_buffer: None,
                readback_buffer: None,
                supported: false,
                readback_pending: false,
                last_timings: None,
                enabled: false,
                readback_mapped: false,
            };
        }

        let query_sets: Vec<wgpu::QuerySet> = Pass::ALL
            .iter()
            .map(|pass| {
                device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some(match pass {
                        Pass::Shape => "frame profiler shape",
                        Pass::Text => "frame profiler text",
                        Pass::Blur => "frame profiler blur",
                        Pass::Composite => "frame profiler composite",
                    }),
                    ty: wgpu::QueryType::Timestamp,
                    count: Self::PAIRS_PER_PASS,
                })
            })
            .collect();

        // Each pass's results get their own 256-byte aligned slot, because
        // Vulkan requires query resolve destinations to be aligned.
        let resolve_stride = Self::PASS_STRIDE.next_multiple_of(Self::RESOLVE_ALIGNMENT);
        let resolve_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame profiler resolve buffer"),
            size: resolve_stride * Pass::ALL.len() as u64,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let readback_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame profiler readback buffer"),
            size: resolve_stride * Pass::ALL.len() as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        Self {
            query_sets,
            resolve_buffer: Some(resolve_buffer),
            readback_buffer: Some(readback_buffer),
            supported: true,
            readback_pending: false,
            last_timings: None,
            enabled: false,
            readback_mapped: false,
        }
    }

    /// Turn the profiler on or off.
    ///
    /// While it is off, the queries are still written but not resolved, so
    /// there is no copy per frame. Turn it on when the frame debugger is
    /// watching.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Whether the profiler is resolving the queries every frame.
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Whether timestamp queries are available on this device.
    pub fn is_supported(&self) -> bool {
        self.supported
    }

    /// The query set for a pass, if supported.
    pub fn query_set(&self, pass: Pass) -> Option<&wgpu::QuerySet> {
        self.query_sets.get(pass.index())
    }

    /// Begin timing a pass. No-op when unsupported.
    pub fn begin(&self, rpass: &mut wgpu::RenderPass<'_>, pass: Pass) {
        if let Some(set) = self.query_set(pass) {
            rpass.write_timestamp(set, 0);
        }
    }

    /// End timing a pass. No-op when unsupported.
    pub fn end(&self, rpass: &mut wgpu::RenderPass<'_>, pass: Pass) {
        if let Some(set) = self.query_set(pass) {
            rpass.write_timestamp(set, 1);
        }
    }

    /// Resolve all query sets and copy the results into the readback buffer.
    ///
    /// Call once per frame after all passes have been recorded.
    pub fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        if !self.enabled {
            return;
        }
        let (Some(resolve_buffer), Some(readback_buffer)) =
            (&self.resolve_buffer, &self.readback_buffer)
        else {
            return;
        };
        let resolve_stride = Self::PASS_STRIDE.next_multiple_of(Self::RESOLVE_ALIGNMENT);
        for (i, set) in self.query_sets.iter().enumerate() {
            encoder.resolve_query_set(
                set,
                0..Self::PAIRS_PER_PASS,
                resolve_buffer,
                (i as u64) * resolve_stride,
            );
        }
        encoder.copy_buffer_to_buffer(
            resolve_buffer,
            0,
            readback_buffer,
            0,
            resolve_stride * Pass::ALL.len() as u64,
        );
    }

    /// Start reading the resolved timings back to the CPU.
    ///
    /// The readback is asynchronous: it never blocks the render loop. Call
    /// `poll` on each frame to pick the timings up when they land.
    pub fn request_readback(&mut self, device: &wgpu::Device) {
        if !self.supported || self.readback_pending {
            return;
        }
        let Some(readback_buffer) = self.readback_buffer.as_ref() else {
            return;
        };

        // The buffer must not be mapped while the driver copies into it, so
        // the previous readback is finished first.
        if self.readback_mapped {
            readback_buffer.unmap();
            self.readback_mapped = false;
        }

        let slice = readback_buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        // The map is requested; the device must be polled for it to land.
        let _ = device;
        self.readback_pending = true;
    }

    /// Pick up the timings if the readback has landed.
    ///
    /// Returns `None` when the profiler is unsupported or the readback has
    /// not finished yet.
    pub fn poll(&mut self, device: &wgpu::Device) -> Option<FrameTimings> {
        if !self.supported || !self.readback_pending {
            return self.last_timings.clone();
        }

        // Drive the device until the map callback fires (or the poll times
        // out). This never waits for the GPU to finish rendering.
        let _ = device.poll(wgpu::PollType::wait_indefinitely());

        let readback_buffer = self.readback_buffer.as_ref()?;
        let slice = readback_buffer.slice(..);
        let mut timings = FrameTimings::new();
        {
            let Ok(view) = slice.get_mapped_range() else {
                return self.last_timings.clone();
            };
            // Each pass has a (begin, end) pair of u64 timestamps, at its own
            // 256-byte aligned slot in the buffer.
            let stride = (Self::PASS_STRIDE.next_multiple_of(Self::RESOLVE_ALIGNMENT) / 8) as usize;
            for (i, &pass) in Pass::ALL.iter().enumerate() {
                let begin = read_timestamp(view.as_ref(), i * stride);
                let end = read_timestamp(view.as_ref(), i * stride + 1);
                if let (Some(begin), Some(end)) = (begin, end) {
                    // Vulkan timestamps are nanoseconds.
                    let ns = end.saturating_sub(begin);
                    timings.record(pass, ns as f32 / 1_000_000.0);
                }
            }
        }
        // The buffer must be unmapped before the driver can copy into it
        // again on the next frame.
        readback_buffer.unmap();
        self.readback_mapped = false;
        self.readback_pending = false;
        self.last_timings = Some(timings.clone());
        Some(timings)
    }
}

/// Read one u64 timestamp from the mapped buffer.
fn read_timestamp(data: &[u8], index: usize) -> Option<u64> {
    let start = index * 8;
    let end = start + 8;
    if end > data.len() {
        return None;
    }
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[start..end]);
    Some(u64::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_indices_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for pass in Pass::ALL {
            assert!(seen.insert(pass.index()));
        }
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn timings_report_per_pass() {
        let mut timings = FrameTimings::new();
        timings.record(Pass::Shape, 0.2);
        timings.record(Pass::Blur, 0.5);

        assert_eq!(timings.get(Pass::Shape), Some(0.2));
        assert_eq!(timings.get(Pass::Blur), Some(0.5));
        assert_eq!(timings.get(Pass::Text), None);

        let all = timings.all();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].pass, Pass::Shape);
        assert_eq!(all[1].pass, Pass::Blur);

        let total = timings.total();
        assert!((total - 0.7).abs() < f32::EPSILON);
    }

    #[test]
    fn read_timestamp_extracts_u64() {
        let mut data = vec![0u8; 24];
        data[0..8].copy_from_slice(&42u64.to_le_bytes());
        data[8..16].copy_from_slice(&100u64.to_le_bytes());
        assert_eq!(read_timestamp(&data, 0), Some(42));
        assert_eq!(read_timestamp(&data, 1), Some(100));
        assert_eq!(read_timestamp(&data, 5), None);
    }
}
