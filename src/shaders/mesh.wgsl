// The shader for meshes: the corners come from a vertex buffer in Rust, the colors from a
// texture. The camera's matrix turns each corner's place at the table into a place on the screen.
// `frame` and `lit` are in light.wgsl.

// The object's texture and how to read it (see texture.rs).
@group(1) @binding(0)
var object_texture: texture_2d<f32>;
@group(1) @binding(1)
var object_sampler: sampler;

// What comes with every draw call, as immediates (see `ObjectData` in renderer.rs).
struct ObjectData {
    // Moves the corner from the middle of the table to the object's place. The matrix comes as
    // three rows (see `rows` in renderer.rs), so it stands behind the corner: corner * transform.
    transform: mat3x4<f32>,
    // The same in the last frame.
    before: mat3x4<f32>,
    // How the lamp mirrors in the object, see `lit`.
    shine: vec4<f32>,
};
var<immediate> object: ObjectData;

// One corner as it comes from the vertex buffer (see `Vertex` and `Corner` in mesh.rs).
struct VertexInput {
    // Where the corner is (x, y, z).
    @location(0) position: vec3<f32>,
    // Where the corner sits on the texture: (0, 0) top left, (1, 1) bottom right.
    @location(1) uv: vec2<f32>,
    // The corner's color; it tints the texture.
    @location(2) color: vec3<f32>,
    // The direction the surface looks in.
    @location(3) normal: vec3<f32>,
};

// What the vertex shader hands on to the fragment shader.
struct VertexOutput {
    // Where the corner lands on the screen (clip space).
    @builtin(position) position: vec4<f32>,
    // The place on the texture; the graphics card blends it across the triangle.
    @location(0) uv: vec2<f32>,
    // The corner's color, blended the same way.
    @location(1) color: vec3<f32>,
    // Where this is at the table, and the direction the surface looks in there.
    @location(2) place: vec3<f32>,
    @location(3) normal: vec3<f32>,
    // Where this was in the last frame.
    @location(4) before: vec3<f32>,
};

// Runs once per corner.
@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    // The transform puts the corner at the object's place, then the camera's matrix puts it on
    // the screen. w = 1 marks a point. w = 0 marks a direction: it only turns with the object.
    let corner = vec4<f32>(in.position, 1.0);
    out.place = corner * object.transform;
    out.position = frame.view_projection * vec4<f32>(out.place, 1.0);
    out.before = corner * object.before;
    out.normal = vec4<f32>(in.normal, 0.0) * object.transform;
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
    let base = texel.rgb * in.color;
    return vec4<f32>(lit(base, in.place, in.normal, object.shine), 1.0);
}

// The same for a picture with several samples per pixel (see smoothing.rs). An image can end in the
// middle of a pixel, like at the round corner of a card. Then alpha say how much of the pixel
// it covers, and so many of the samples get the color.
@fragment
fn fs_smooth(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSampleBias(object_texture, object_sampler, in.uv, -0.3);
    // fwith: how much alpha changes from this pixel to the next. So the edge is about one pixel wide.
    let covers = clamp((texel.a - 0.5) / max(fwidth(texel.a), 0.001) + 0.5, 0.0, 1.0);
    if covers <= 0.0 {
        discard;
    }
    let base = texel.rgb * in.color;
    return vec4<f32>(lit(base, in.place, in.normal, object.shine), covers);
}

// What a frame that is mixed needs from every pixel.
struct Moving {
    @location(0) color: vec4<f32>,
    // How far it moved since the last frame, to the right and down. 1 is the whole picture.
    @location(1) motion: vec2<f32>,
};

// The same as `fs_main` for TAA, DLAA and DLSS (see taa.rs and dlss.rs).
@fragment
fn fs_moving(in: VertexOutput) -> Moving {
    // The mix of many frames shows finer details than a single one, so the image can be sharper.
    let texel = textureSampleBias(object_texture, object_sampler, in.uv, frame.eye.w);
    if texel.a < 0.5 {
        discard;
    }
    let base = texel.rgb * in.color;
    let now = frame.steady * vec4<f32>(in.place, 1.0);
    let old = frame.before * vec4<f32>(in.before, 1.0);
    var out: Moving;
    out.color = vec4<f32>(lit(base, in.place, in.normal, object.shine), 1.0);
    // On the screen y points up, in the picture down.
    out.motion = (now.xy / now.w - old.xy / old.w) * vec2<f32>(0.5, -0.5);
    return out;
}

// Keep fractional glyph coverage so the chip shows through along the edges.
@fragment
fn fs_text(in: VertexOutput) -> @location(0) vec4<f32> {
    // Letters get blurry quickly when many frames are mixed, so they are read sharper as well.
    let texel = textureSampleBias(object_texture, object_sampler, in.uv, frame.eye.w);
    let base = texel.rgb * in.color;
    return vec4<f32>(lit(base, in.place, in.normal, object.shine), texel.a);
}

// Glass: what is behind it shines through, but the lamp mirrors in it like in anything else.
@fragment
fn fs_glass(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(object_texture, object_sampler, in.uv);
    let to_eye = normalize(frame.eye.xyz - in.place);
    let slant = 1.0 - abs(dot(normalize(in.normal), to_eye));
    let cover = mix(texel.a, 1.0, 0.6 * pow(slant, 4.0));
    let color = lit(texel.rgb * in.color * cover, in.place, in.normal, object.shine);
    return vec4<f32>(color, cover);
}
