// The shader that stretches the finished 3D picture over the window (see scene.rs).

@group(0) @binding(0)
var picture: texture_2d<f32>;
@group(0) @binding(1)
var picture_sampler: sampler;

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    // The place in the picture: (0, 0) top left, (1, 1) bottom right.
    @location(0) uv: vec2<f32>,
};

// Runs for the numbers 0, 1 and 2 and makes one big triangle out of them. Its corners in the
// picture are (0, 0), (2, 0) and (0, 2), so it covers the whole window.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOutput;
    // On the screen x goes from -1 to 1, and y from 1 at the top to -1 at the bottom.
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

// Runs once per pixel of the window. The sampler mixes the nearest pixels of the picture.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(picture, picture_sampler, in.uv);
}
