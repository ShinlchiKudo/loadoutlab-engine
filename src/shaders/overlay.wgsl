// The shader for labels: draws plates with round corners, pictures, and letters from the font
// atlas.
// The corners come from Rust already placed on the screen (see overlay.rs).

// The font atlas: how much of each pixel a letter covers (see font.rs). For a picture its
// image is plugged in here.
@group(0) @binding(0)
var image: texture_2d<f32>;
@group(0) @binding(1)
var image_sampler: sampler;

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
    // Letter and picture: the place in the image. Plate: the way from its middle, in pixels.
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    // Plate: half width, half height, corner radius. Letter: all 0. Picture: the last one is -1.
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

// Runs once per pixel. A picture is tinted with the color. Otherwise the color stays the same;
// only how solid it is changes.
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // How much of this pixel the letter covers.
    let texel = textureSample(image, image_sampler, in.uv);
    let letter = texel.r;

    // How far this pixel is from the edge of the plate with its round corners: negative
    // inside, positive outside. Around the edge it fades out over one pixel, so it is smooth.
    let radius = in.plate.z;
    let corner = abs(in.uv) - in.plate.xy + radius;
    let outside = length(max(corner, vec2<f32>(0.0)));
    let inside = min(max(corner.x, corner.y), 0.0);
    let distance = outside + inside - radius;
    let plate = clamp(0.5 - distance, 0.0, 1.0);

    if in.plate.z < 0.0 {
        return texel * in.color;
    }
    // Only a plate has a width here.
    let coverage = select(letter, plate, in.plate.x > 0.0);
    return vec4<f32>(in.color.rgb, in.color.a * coverage);
}
