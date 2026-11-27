// Composite pass shader — Phase 2 Task 2.6.
//
// Slot 0 is the backdrop (the blurred layer behind everything else). Slots
// 1 to 3 are foreground layers, composited over the backdrop in order.
//
// The layers hold premultiplied alpha, so "over" is a straight add of the
// premultiplied colour. The backdrop's opacity comes from the uniform, which
// is how the glass effect lets the desktop show through.
//
// Everything happens on the GPU. There is no CPU readback.

struct Uniforms {
    // 1.0 for each slot that holds a real layer, 0.0 for empty slots.
    layer_mask: vec4<f32>,
    // How opaque the backdrop is, in the x component.
    backdrop: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var t0: texture_2d<f32>;
@group(0) @binding(2) var s0: sampler;
@group(0) @binding(3) var t1: texture_2d<f32>;
@group(0) @binding(4) var s1: sampler;
@group(0) @binding(5) var t2: texture_2d<f32>;
@group(0) @binding(6) var s2: sampler;
@group(0) @binding(7) var t3: texture_2d<f32>;
@group(0) @binding(8) var s3: sampler;

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.uv = position * 0.5 + 0.5;
    return out;
}

/// Composite one premultiplied layer over the running result.
fn over(result: vec4<f32>, layer: vec4<f32>) -> vec4<f32> {
    // The layer's premultiplied colour goes straight on top; the result's
    // alpha is reduced by what the layer covers.
    return vec4<f32>(
        result.rgb + layer.rgb,
        result.a + layer.a * (1.0 - result.a),
    );
}

@fragment
fn fs_main(
    @location(0) uv: vec2<f32>,
) -> @location(0) vec4<f32> {
    // The backdrop is the blurred layer behind everything else.
    var result = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    if uniforms.layer_mask.x > 0.0 {
        let backdrop = textureSampleLevel(t0, s0, uv, 0.0);
        result = backdrop * uniforms.backdrop.x;
    }

    // The foreground layers go on top, in order.
    if uniforms.layer_mask.y > 0.0 {
        result = over(result, textureSampleLevel(t1, s1, uv, 0.0));
    }
    if uniforms.layer_mask.z > 0.0 {
        result = over(result, textureSampleLevel(t2, s2, uv, 0.0));
    }
    if uniforms.layer_mask.w > 0.0 {
        result = over(result, textureSampleLevel(t3, s3, uv, 0.0));
    }

    return result;
}
