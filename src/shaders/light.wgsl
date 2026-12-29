// The light over the table (see light.rs). The renderer puts this file behind mesh.wgsl, 
// so both are one shader for the graphics card.


// The same number in the same order as `Frame` in light.rs.
struct Frame {
    view_projection: mat4x4<f32>, // The camera's matrix (see `Camera::view_projection` in camera.rs).
    steady: mat4x4<f32>,    // The same without the small shift of TAA (see taa.rs),
    before: mat4x4<f32>,    // and how it was in the last frame.
    eye: vec4<f32>,     // Where the camera is; w: how much sharper images are read, below 0 is sharper.
    lamp: vec4<f32>,    // Where the lamp hangs,
    color: vec4<f32>,   // and its color.
    room: vec4<f32>,    // The light of the room; w: how much more of it surfaces get that face the player.
    circle: vec4<f32>,  // The bright circle; xy> its middle, z: how far i reaches, w: the brightness outside
    area: vec4<f32>,    // The part of the table with shadows; xy: its far left corner, zw: its size.
    shadow: vec4<f32>,  // x: how strong shadows are, y: the size of the lamp, z: how dark it gets where things touch.
};

@group(0) @binding(0)
var<uniform> frame: Frame;

// The color of a surface under the lamp. `base` is its own color, `place` where it is as the
// table and `facing` the direction it looks in. `shine` is a `Shine` from light.rs.
fn lit(base: vec3<f32>, place: vec3<f32>, facing: vec3<f32>, shine: vec4<f32>) -> vec3<f32> 
{
    // Between two corners the direction gets a bit shorter; its length has to be 1 again.
    let normal = normalize(facing);
    let to_lamp = normalize(frame.lamp.xyz - place);
    let to_eye = normalize(frame.eye.xyz - place);

    // How much of the lamp is hidden here, and how much stands close around.
    let hide = hidden(place, normal);

    // The lamp: the more a surface turns towards it, the brighter. Divided by `to_lamp.y`,
    // everything that lies flat get exactly 1, so crds look the same all over the table.
    let facing_lamp = clamp(dot(normal, to_lamp) / max(to_lamp.y, 0.1), 0.0, 1.25);
    let lamp = facing_lamp * (1.0 - hide.x * frame.shadow.x);

    // The room: a bit more from above, and from the front so signs stay easy to read.
    let around = 0.78 + 0.22 * normal.y + frame.room.w * max(normal.z, 0.0);
    let room = around * (1.0 - hide.y * frame.shadow.z);

    // The heighlight: strongest where the surface looks exactly between the eye and the lamp,
    // because there it mirrors the lamp into the eye.
    let mirror = max(dot(normal, normalize(to_eye + to_lamp)), 0.0);
    let heighlight = pow(mirror, shine.y) * shine.x * min(lamp, 1.0);
    let heighlight_color = mix(vec3<f32>(1.0), base + 0.25, shine.z);

    // The bright circle: 1 in the middle, softly down to the brightness outside.
    let away = (place.xz - frame.circle.xy) / frame.circle.z;
    let circle = mix(frame.circle.w, 1.0, exp(-dot(away, away)));

    let light = frame.room.rgb * room  + frame.color.rgb * lamp;
    return circle * (base * light + heighlight * heighlight_color * frame.color.rgb);
}

