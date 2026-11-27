// Shape pass shaders — Phase 2 Task 2.3.
//
// Draws rounded rectangles with fills and optional strokes in one draw call.
//
// Vertex buffer 0 (non-instanced): a unit quad covering [-1,-1] to [1,1].
// Vertex buffer 1 (instanced): one instance per rounded rect, 10 f32s =
//   [cx, cy, w, h, radius, r, g, b, a, stroke] = 40 bytes.
//
// Screen size is passed via a uniform buffer (group 0, binding 0) so the
// fragment shader can compute pixel-accurate SDF distances for the stroke.

struct Uniforms {
    screen_width: f32,
    screen_height: f32,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) rect_center: vec2<f32>,
    @location(2) rect_size: vec2<f32>,
    @location(3) rect_radius: f32,
    @location(4) rect_stroke: f32,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(
    @location(0) position: vec2<f32>,           // unit quad corner
    @location(1) rect_center: vec2<f32>,        // instance: cx, cy
    @location(2) rect_size: vec2<f32>,          // instance: w, h
    @location(3) rect_radius: f32,              // instance: radius
    @location(4) rect_color: vec4<f32>,         // instance: r, g, b, a
    @location(5) rect_stroke: f32,              // instance: stroke
) -> VertexOutput {
    var out: VertexOutput;

    // Map unit quad corner to the rect's bounding box in pixels, then to
    // clip space using the screen-size uniform.
    let px = rect_center.x + position.x * rect_size.x * 0.5;
    let py = rect_center.y + position.y * rect_size.y * 0.5;
    let nx = px / uniforms.screen_width * 2.0 - 1.0;
    let ny = 1.0 - py / uniforms.screen_height * 2.0;

    out.position = vec4<f32>(nx, ny, 0.0, 1.0);
    // Premultiplied alpha: the composite pass adds layers straight on top.
    out.color = vec4<f32>(rect_color.rgb * rect_color.a, rect_color.a);
    out.rect_center = rect_center;
    out.rect_size = rect_size;
    out.rect_radius = rect_radius;
    out.rect_stroke = rect_stroke;

    return out;
}

@fragment
fn fs_main(
    @location(0) color: vec4<f32>,
    @location(1) rect_center: vec2<f32>,
    @location(2) rect_size: vec2<f32>,
    @location(3) rect_radius: f32,
    @location(4) rect_stroke: f32,
    @builtin(position) frag_pos: vec4<f32>,
) -> @location(0) vec4<f32> {
    // `@builtin(position)` in the fragment stage is already in framebuffer
    // pixels, with the origin at the top-left.
    let p = frag_pos.xy;

    // Signed distance to a rounded box centred at rect_center.
    let q = abs(p - rect_center) - rect_size * 0.5 + rect_radius;
    let signed = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - rect_radius;

    if rect_stroke > 0.0 {
        // Stroke only: the band of width rect_stroke just inside the edge.
        if signed <= 0.0 && signed >= -rect_stroke {
            return color;
        }
    } else if signed <= 0.0 {
        // Filled.
        return color;
    }
    discard;
}
