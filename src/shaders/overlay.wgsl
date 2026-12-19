// The shader for labels: draws plates with round corners and letters from the font atlas.
// The corners come from Rust already placed on the screen (see overlay.rs).

// The font atlas: how much of each pixel a letter covers (see font.rs).
@group(0) @binding(0)
var atlas: texture_2d<f32>;
@group(0) @binding(1)
var atlas_sampler: sampler;

// One corner as it comes from the vertex buffer (see `OverlayVertex` in overlay.rs).
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) plate: vec3<f32>,
};

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    // Letter: the place in the atlas. Plate: the way from its middle, in pixels.
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    // Plate: half width, half height, corner radius. Letter: all 0.
    @location(2) plate: vec3<f32>,
};

// Runs once per corner. Nothing to compute: there is no camera in front of a label.
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(in.position, 0.0, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    out.plate = in.plate;
    return out;
}

// Runs once per pixel. The color stays the same; only how solid it is changes.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // How much of this pixel the letter covers.
    let letter = textureSample(atlas, atlas_sampler, in.uv).r;

    // How far this pixel is from the edge of the plate with its round corners: negative
    // inside, positive outside. Around the edge it fades out over one pixel, so it is smooth.
    let radius = in.plate.z;
    let corner = abs(in.uv) - in.plate.xy + radius;
    let outside = length(max(corner, vec2<f32>(0.0)));
    let inside = min(max(corner.x, corner.y), 0.0);
    let distance = outside + inside - radius;
    let plate = clamp(0.5 - distance, 0.0, 1.0);

    // Only a plate has a width here.
    let coverage = select(letter, plate, in.plate.x > 0.0);
    return vec4<f32>(in.color.rgb, in.color.a * coverage);
}
