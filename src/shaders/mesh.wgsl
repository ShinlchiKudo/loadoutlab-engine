// The shader for meshes: the corners come from a vertex buffer in Rust, the colors from a
// texture. The camera's matrix turns each corner's place at the table into a place on the screen.

// The camera's matrix (see `Camera::view_projection` in camera.rs).
@group(0) @binding(0)
var<uniform> view_projection: mat4x4<f32>;

// The object's texture and how to read it (see texture.rs).
@group(1) @binding(0)
var object_texture: texture_2d<f32>;
@group(1) @binding(1)
var object_sampler: sampler;

// The object's transform (see `Object` in object.rs): moves the corner from the middle
// of the table to the object's place. It comes with every draw call, as an immediate.
var<immediate> transform: mat4x4<f32>;

// One corner as it comes from the vertex buffer (see `Vertex` in mesh.rs).
struct VertexInput {
    // Where the corner is (x, y, z).
    @location(0) position: vec3<f32>,
    // Where the corner sits on the texture: (0, 0) top left, (1, 1) bottom right.
    @location(1) uv: vec2<f32>,
    // The corner's color; it tints the texture.
    @location(2) color: vec3<f32>,
};

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    // Where the corner lands on the screen (clip space).
    @builtin(position) position: vec4<f32>,
    // The place on the texture; the graphics card blends it across the triangle.
    @location(0) uv: vec2<f32>,
    // The corner's color, blended the same way.
    @location(1) color: vec3<f32>,
};

// Runs once per corner.
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    // Read from right to left: the transform puts the corner at the object's place,
    // then the camera's matrix puts it on the screen. w = 1 marks a point.
    out.position = view_projection * transform * vec4<f32>(in.position, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

// Runs once per pixel inside a triangle and returns its color.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Favor a slightly sharper mip level for fine details on small card faces.
    let texel = textureSampleBias(object_texture, object_sampler, in.uv, -0.3);
    // See-through pixels, like the round corners of a card, are cut away.
    if texel.a < 0.5 {
        discard;
    }
    // The texture's color, tinted by the corner's color (white keeps it as it is).
    return vec4<f32>(texel.rgb * in.color, 1.0);
}

// Keep fractional glyph coverage so the chip shows through along the edges.
@fragment
fn fs_text(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(object_texture, object_sampler, in.uv);
    return vec4<f32>(texel.rgb * in.color, texel.a);
}
