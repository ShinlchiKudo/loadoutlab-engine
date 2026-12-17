// The first shader: draws one colored triangle.
// The corners are written right here in the shader; vertex buffers come in step 2c.

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    // Where the corner lands on the screen (clip space).
    @builtin(position) position: vec4<f32>,
    // The corner's color; the graphics card blends it across the triangle.
    @location(0) color: vec3<f32>,
};

// Runs once per corner. `index` is 0, 1 or 2.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    // Screen coordinates go from -1 (left, bottom) to 1 (right, top).
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 0.5), // top
        vec2<f32>(-0.5, -0.5), // bottom left
        vec2<f32>(0.5, -0.5), // bottom right
    );
    var colors = array<vec3<f32>, 3>(
        vec3<f32>(1.0, 0.0, 0.0), // red
        vec3<f32>(0.0, 1.0, 0.0), // green
        vec3<f32>(0.0, 0.0, 1.0), // blue
    );
    var out: VertexOutput;
    // z = 0 (no depth yet), w = 1 (no perspective yet).
    out.position = vec4<f32>(positions[index], 0.0, 1.0);
    out.color = colors[index];
    return out;
}

// Runs once per pixel inside the triangle and returns its color.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
