//! The render-pass benchmark.
//!
//! Measures the CPU cost of preparing and submitting a frame, and reports
//! the GPU time each pass took. The performance gate for Phase 2 is:
//! under 1ms of CPU and 4ms of GPU at 1440p.

use ast_render::{FrameRenderer, RoundRect};
use criterion::{criterion_group, criterion_main, Criterion};

/// 1440p — the resolution the performance gate is written against.
const GATE_WIDTH: u32 = 2560;
const GATE_HEIGHT: u32 = 1440;

/// The GPU cost of a frame at 1440p must stay under 4ms.
const GPU_BUDGET_MS: f32 = 4.0;
/// The blur pass alone must stay under 0.8ms at 1440p.
const BLUR_BUDGET_MS: f32 = 0.8;

/// The shape layer of a typical frame: a few rounded rects.
fn sample_rects() -> Vec<RoundRect> {
    (0..8)
        .map(|i| RoundRect {
            cx: 200.0 + i as f32 * 120.0,
            cy: 300.0,
            w: 100.0,
            h: 60.0,
            radius: 12.0,
            color: [0.2, 0.4, 0.9, 1.0],
            stroke: 0.0,
        })
        .collect()
}

/// The CPU cost of preparing and submitting a frame.
fn bench_render_cpu(c: &mut Criterion) {
    let Ok(device) = ast_render::Device::new() else {
        eprintln!("skipping the render benchmark: no GPU adapter available");
        return;
    };

    let wgpu_device = device.device();
    let queue = device.queue();
    let format = wgpu::TextureFormat::Rgba8Unorm;

    let mut renderer = FrameRenderer::new(wgpu_device, queue, format, GATE_WIDTH, GATE_HEIGHT);
    let rects = sample_rects();

    // A texture the frame renders into; the benchmark measures the submit
    // path, not the pixels.
    let output = wgpu_device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render bench output"),
        size: wgpu::Extent3d {
            width: GATE_WIDTH,
            height: GATE_HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let output_view = output.create_view(&wgpu::TextureViewDescriptor::default());

    let mut group = c.benchmark_group("render_pass");
    group.throughput(criterion::Throughput::Elements(1));

    group.bench_function("frame_1440p", |b| {
        b.iter(|| {
            renderer.write_shapes(wgpu_device, queue, &rects);
            renderer.render(wgpu_device, queue, &output_view);
        })
    });

    group.finish();
}

/// The GPU cost of each pass, measured with timestamp queries.
///
/// This is the performance gate: the blur pass must stay under 0.8ms and the
/// whole frame must stay under 4ms at 1440p.
fn bench_render_gpu(c: &mut Criterion) {
    let Ok(device) = ast_render::Device::new() else {
        eprintln!("skipping the render benchmark: no GPU adapter available");
        return;
    };

    let wgpu_device = device.device();
    let queue = device.queue();
    let format = wgpu::TextureFormat::Rgba8Unorm;

    let mut renderer = FrameRenderer::new(wgpu_device, queue, format, GATE_WIDTH, GATE_HEIGHT);
    let rects = sample_rects();
    renderer.write_shapes(wgpu_device, queue, &rects);

    let output = wgpu_device.create_texture(&wgpu::TextureDescriptor {
        label: Some("render bench gpu output"),
        size: wgpu::Extent3d {
            width: GATE_WIDTH,
            height: GATE_HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let output_view = output.create_view(&wgpu::TextureViewDescriptor::default());

    if !renderer.profiler().is_supported() {
        eprintln!("skipping the GPU benchmark: TIMESTAMP_QUERY is not supported");
        return;
    }

    // The profiler resolves the timestamps only when it is switched on.
    renderer.set_profiler_enabled(true);

    // Warm the pipelines up so the first frames do not pay for compilation.
    for _ in 0..3 {
        renderer.render(wgpu_device, queue, &output_view);
    }

    // Measure the GPU cost of a real frame: render one, resolve the
    // timestamps, and read them back. Each iteration is a whole frame.
    let mut group = c.benchmark_group("render_pass_gpu");
    group.throughput(criterion::Throughput::Elements(1));

    group.bench_function("frame_1440p", |b| {
        b.iter(|| {
            renderer.render(wgpu_device, queue, &output_view);
            let mut encoder = wgpu_device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render bench resolve"),
            });
            renderer.profiler().resolve(&mut encoder);
            queue.submit(Some(encoder.finish()));

            renderer.request_timings(wgpu_device, queue);
            let timings = renderer.timings(wgpu_device);
            std::hint::black_box(timings)
        })
    });

    group.finish();

    // The performance gate itself, measured on a clean frame.
    renderer.render(wgpu_device, queue, &output_view);
    let mut encoder = wgpu_device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("render bench gate"),
    });
    renderer.profiler().resolve(&mut encoder);
    queue.submit(Some(encoder.finish()));
    renderer.request_timings(wgpu_device, queue);
    let timings = renderer.timings(wgpu_device).expect("no timings");

    for pass in ast_render::Pass::ALL {
        let ms = timings.get(pass).unwrap_or(0.0);
        eprintln!("  {pass}: {ms:.3} ms");
    }

    // The performance gate itself.
    let total = timings.total();
    assert!(
        total < GPU_BUDGET_MS,
        "the frame took {total:.3}ms of GPU time at 1440p, over the {GPU_BUDGET_MS}ms budget"
    );
    let blur = timings.get(ast_render::Pass::Blur).unwrap_or(0.0);
    assert!(
        blur < BLUR_BUDGET_MS,
        "the blur pass took {blur:.3}ms at 1440p, over the {BLUR_BUDGET_MS}ms budget"
    );
}

criterion_group!(benches, bench_render_cpu, bench_render_gpu);
criterion_main!(benches);
