// Text pass shader — Phase 2 Task 2.4.
//
// Draws glyph quads from the atlas texture. Each instance is one glyph.
// Instance layout (12 f32s): [x, y, w, h, u0, v0, u1, v1, r, g, b, a]

struct Uniforms {
    screen_width: f32,
    screen_height: f32,
    atlas_width: f32,
    atlas_height: f32,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var atlas_texture: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

@vertex
fn vs_main(
    @location(0) corner: vec2<f32>,       // unit quad corner, [-1,1]
    @location(1) origin: vec2<f32>,      // glyph quad top-left in pixels
    @location(2) size: vec2<f32>,        // glyph quad size in pixels
    @location(3) uv_top_left: vec2<f32>, // atlas uv of top-left
    @location(4) uv_bottom_right: vec2<f32>, // atlas uv of bottom-right
    @location(5) color: vec4<f32>,
) -> VertexOutput {
    var out: VertexOutput;

    // Place the unit quad at the glyph's pixel rectangle.
    let top_left = origin;
    let bottom_right = origin + size;
    let pixel = mix(top_left, bottom_right, (corner + 1.0) * 0.5);

    // Pixels -> clip space, with Y flipped (screen space is top-down).
    let ndc_x = pixel.x / uniforms.screen_width * 2.0 - 1.0;
    let ndc_y = 1.0 - pixel.y / uniforms.screen_height * 2.0;
    out.position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);

    // Interpolate the atlas uv across the glyph quad.
    let uv = mix(uv_top_left, uv_bottom_right, (corner + 1.0) * 0.5);
    out.uv = uv;
    // Premultiplied alpha: the composite pass adds layers straight on top.
    out.color = vec4<f32>(color.rgb * color.a, color.a);
    return out;
}

@fragment
fn fs_main(
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
) -> @location(0) vec4<f32> {
    let sample = textureSample(atlas_texture, atlas_sampler, uv);
    // The atlas holds the glyph coverage; multiply it into the premultiplied
    // colour.
    return color * sample.a;
}
