// The shader that shows the picture of a video in the window (see projector.rs).

// Brightness, blue and red, each in a texture of its own. The colors have only half as many pixels
// in both directions; the sampler makes them as big as the brightness.
@group(0) @binding(0)
var brightness: texture_2d<f32>;
@group(0) @binding(1)
var blue: texture_2d<f32>;
@group(0) @binding(2)
var red: texture_2d<f32>;
@group(0) @binding(3)
var picture_sampler: sampler;

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    // The place in the picture: (0, 0) top left, (1, 1) bottom right.
    @location(0) uv: vec2<f32>,
};

// One big triangle for the numbers 0, 1 and 2, as in scene.wgsl.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOutput;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

// Runs once per pixel: makes red, green and blue out of the three values. The numbers come from
// BT.709, the rules for HD video: black is 16 and white 235, and a color without any tint is 128.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let y = (textureSample(brightness, picture_sampler, in.uv).r * 255.0 - 16.0) / 219.0;
    let b = (textureSample(blue, picture_sampler, in.uv).r * 255.0 - 128.0) / 224.0;
    let r = (textureSample(red, picture_sampler, in.uv).r * 255.0 - 128.0) / 224.0;
    let color = vec3<f32>(y + 1.5748 * r, y - 0.18732 * b - 0.46812 * r, y + 1.8556 * b);
    return vec4<f32>(to_light(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}

// The window takes amounts of light and stores them as image files do (sRGB). The video is already
// stored that way, so this undoes it first.
fn to_light(color: vec3<f32>) -> vec3<f32> {
    let dark = color / 12.92;
    let bright = pow((color + 0.055) / 1.055, vec3<f32>(2.4));
    return select(bright, dark, color <= vec3<f32>(0.04045));
}
