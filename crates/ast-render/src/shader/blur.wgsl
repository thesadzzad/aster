// Blur pass shader — Phase 2 Task 2.5.
//
// Separable Gaussian blur. Two passes: horizontal then vertical.
// Each direction has its own vertex and fragment entry point.

struct Uniforms {
    radius_px: f32,
    sigma: f32,
    screen_width: f32,
    screen_height: f32,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var source_sampler: sampler;
@group(0) @binding(2) var<uniform> uniforms: Uniforms;

// --- Horizontal blur ---

@vertex
fn blur_h_vs(
    @location(0) position: vec2<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.uv = position * 0.5 + 0.5;
    return out;
}

@fragment
fn blur_h_fs(
    @location(0) uv: vec2<f32>,
) -> @location(0) vec4<f32> {
    let texel_size = vec2<f32>(1.0 / uniforms.screen_width, 0.0);
    var result: vec4<f32> = vec4<f32>(0.0);
    let taps: i32 = 5;
    let sigma = uniforms.sigma;
    let center = f32(taps);
    var i: i32 = 0;
    while i < taps {
        let offset = f32(i) - center;
        let weight = exp(-(offset * offset) / (2.0 * sigma * sigma));
        result = result + textureSampleLevel(source_texture, source_sampler, uv + offset * texel_size, 0.0) * weight;
        i = i + 1;
    }
    return result;
}

// --- Vertical blur ---

@vertex
fn blur_v_vs(
    @location(0) position: vec2<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    out.uv = position * 0.5 + 0.5;
    return out;
}

@fragment
fn blur_v_fs(
    @location(0) uv: vec2<f32>,
) -> @location(0) vec4<f32> {
    let texel_size = vec2<f32>(0.0, 1.0 / uniforms.screen_height);
    var result: vec4<f32> = vec4<f32>(0.0);
    let taps: i32 = 5;
    let sigma = uniforms.sigma;
    let center = f32(taps);
    var i: i32 = 0;
    while i < taps {
        let offset = f32(i) - center;
        let weight = exp(-(offset * offset) / (2.0 * sigma * sigma));
        result = result + textureSampleLevel(source_texture, source_sampler, uv + offset * texel_size, 0.0) * weight;
        i = i + 1;
    }
    return result;
}
