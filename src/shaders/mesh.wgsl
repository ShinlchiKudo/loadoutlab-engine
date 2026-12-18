// The shader for meshes: the corners come from a vertex buffer in Rust.
// The camera's matrix turns each corner's place at the table into a place on the screen.

// The camera's matrix (see `Camera::view_projection` in camera.rs).
@group(0) @binding(0)
var<uniform> view_projection: mat4x4<f32>;

// One corner as it comes from the vertex buffer (see `Vertex` in mesh.rs).
struct VertexInput {
    // Where the corner is (x, y, z).
    @location(0) position: vec3<f32>,
    // The corner's color.
    @location(1) color: vec3<f32>,
};

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    // Where the corner lands on the screen (clip space).
    @builtin(position) position: vec4<f32>,
    // The corner's color; the graphics card blends it across the triangle.
    @location(0) color: vec3<f32>,
};

// Runs once per corner.
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    // w = 1 marks a point; the camera's matrix adds the perspective.
    out.position = view_projection * vec4<f32>(in.position, 1.0);
    out.color = in.color;
    return out;
}

// Runs once per pixel inside a triangle and returns its color.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
