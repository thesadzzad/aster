//! GPU smoke test — renders a real frame and verifies the output.
//!
//! Phase 2 Task 2.7. This test needs a working Vulkan GPU. When no GPU is
//! present it reports a skip rather than failing — the GPU-only policy means
//! the shell fails loudly, but a unit test on a machine without a GPU is a
//! different situation.

use ast_render::{FrameRenderer, RoundRect};

/// Render one frame with a rounded rectangle and read back the pixels.
#[test]
fn renders_a_rounded_rectangle_to_the_target() {
    let Ok(device) = ast_render::Device::new() else {
        eprintln!("skipping: no GPU adapter available");
        return;
    };

    let wgpu_device = device.device();
    let queue = device.queue();

    let format = wgpu::TextureFormat::Rgba8Unorm;

    let (width, height) = (256u32, 256u32);
    let mut renderer = FrameRenderer::new(wgpu_device, queue, format, width, height);

    // A white rounded rectangle in the middle of the frame.
    let rects = [RoundRect {
        cx: 128.0,
        cy: 128.0,
        w: 128.0,
        h: 128.0,
        radius: 16.0,
        color: [1.0, 1.0, 1.0, 1.0],
        stroke: 0.0,
    }];
    renderer.write_shapes(wgpu_device, queue, &rects);

    // Render into an offscreen texture we can read back.
    let output = wgpu_device.create_texture(&wgpu::TextureDescriptor {
        label: Some("gpu smoke test output"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let output_view = output.create_view(&wgpu::TextureViewDescriptor::default());

    renderer.render(wgpu_device, queue, &output_view);

    // Read the frame back and check the centre pixel is the rectangle.
    let bytes_per_row = width * 4;
    let readback = wgpu_device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gpu smoke test readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = wgpu_device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gpu smoke test copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &output,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    // Drive the device until the map callback fires.
    wgpu_device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("device poll failed");

    {
        let data = slice.get_mapped_range().expect("mapped range");
        // Centre pixel of the rounded rectangle.
        let centre_x = 128usize;
        let centre_y = 128usize;
        let offset = (centre_y * bytes_per_row as usize) + centre_x * 4;
        let r = data[offset];
        let g = data[offset + 1];
        let b = data[offset + 2];
        let a = data[offset + 3];

        assert!(
            a > 200 && r > 200 && g > 200 && b > 200,
            "centre pixel should be the white rectangle, got rgba=({r}, {g}, {b}, {a})"
        );
    }
    readback.unmap();
}

/// The frame profiler reports a timing for each of the four passes.
#[test]
fn profiler_reports_all_four_passes() {
    let Ok(device) = ast_render::Device::new() else {
        eprintln!("skipping: no GPU adapter available");
        return;
    };

    let wgpu_device = device.device();
    let queue = device.queue();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (width, height) = (64u32, 64u32);

    let mut renderer = FrameRenderer::new(wgpu_device, queue, format, width, height);

    // Draw something so each pass has real work to time.
    let rects = [RoundRect {
        cx: 32.0,
        cy: 32.0,
        w: 48.0,
        h: 32.0,
        radius: 8.0,
        color: [1.0, 1.0, 1.0, 1.0],
        stroke: 0.0,
    }];
    renderer.write_shapes(wgpu_device, queue, &rects);

    let output = wgpu_device.create_texture(&wgpu::TextureDescriptor {
        label: Some("profiler test output"),
        size: wgpu::Extent3d {
            width,
            height,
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

    renderer.render(wgpu_device, queue, &output_view);

    if !renderer.profiler().is_supported() {
        eprintln!("skipping: TIMESTAMP_QUERY not supported by this adapter");
        return;
    }

    // Resolve the queries the frame wrote, then read the timings back.
    renderer.request_timings(wgpu_device, queue);
    let timings = renderer.timings(wgpu_device);
    let timings = timings.expect("profiler should return timings");

    for pass in ast_render::Pass::ALL {
        let ms = timings
            .get(pass)
            .unwrap_or_else(|| panic!("profiler is missing a timing for the {pass} pass"));
        assert!(
            ms.is_finite() && ms >= 0.0,
            "the {pass} pass reported an impossible time of {ms}ms"
        );
    }

    for pass in ast_render::Pass::ALL {
        let ms = timings.get(pass).unwrap_or(0.0);
        eprintln!("{pass}: {ms:.4} ms");
    }

    // The whole frame must fit in the Phase 2 budget.
    let total = timings.total();
    assert!(
        total < 4.0,
        "the frame took {total:.3}ms of GPU time, over the 4ms budget"
    );
}

/// A dma-buf is allocated on the GPU and imported into Vulkan, with no CPU
/// copy of the pixels.
#[test]
fn allocates_a_dma_buf_without_cpu_readback() {
    let Ok(device) = ast_render::Device::new() else {
        eprintln!("skipping: no GPU adapter available");
        return;
    };

    let wgpu_device = device.device();

    // The driver must be able to import dma-bufs for this to work.
    if !wgpu_device
        .features()
        .contains(wgpu::Features::VULKAN_EXTERNAL_MEMORY_DMA_BUF)
    {
        eprintln!("skipping: the driver does not support dma-buf import");
        return;
    }

    let (width, height) = (64u32, 64u32);
    let target =
        ast_render::DmaBufTarget::new(wgpu_device, width, height, wgpu::TextureFormat::Rgba8Unorm)
            .expect("the dma-buf allocation should succeed");

    // The file descriptor is a real, open dma-buf.
    let fd = target.dma_buf().as_raw_fd();
    assert!(fd >= 0, "the dma-buf file descriptor must be valid");

    // The buffer is big enough to hold the frame.
    let expected = u64::from(width) * u64::from(height) * 4;
    assert!(
        target.dma_buf().size() >= expected,
        "the dma-buf is {} bytes, too small for {expected}",
        target.dma_buf().size()
    );

    // Rendering into it must not read anything back to the CPU.
    let mut renderer = ast_render::FrameRenderer::new(
        wgpu_device,
        device.queue(),
        wgpu::TextureFormat::Rgba8Unorm,
        width,
        height,
    );
    let rects = [RoundRect {
        cx: 32.0,
        cy: 32.0,
        w: 32.0,
        h: 32.0,
        radius: 4.0,
        color: [1.0, 1.0, 1.0, 1.0],
        stroke: 0.0,
    }];
    renderer.write_shapes(wgpu_device, device.queue(), &rects);
    renderer.render(wgpu_device, device.queue(), target.view());

    // The frame was rendered into the dma-buf. Copying it out is only for
    // the test's own check — the render path itself never reads back.
    let bytes_per_row = width * 4;
    let readback = wgpu_device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("dma-buf test readback"),
        size: u64::from(bytes_per_row) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = wgpu_device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("dma-buf test copy"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    device.queue().submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    wgpu_device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("device poll failed");

    {
        let data = slice.get_mapped_range().expect("mapped range");
        let offset = (32 * bytes_per_row as usize) + 32 * 4;
        let a = data[offset + 3];
        assert!(
            a > 200,
            "the dma-buf should hold the rendered rectangle, got alpha {a}"
        );
    }
    readback.unmap();
}
