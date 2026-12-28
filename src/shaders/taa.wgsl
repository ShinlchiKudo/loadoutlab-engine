// The shaders for TAA (see taa.rs): `fs_mix` mixes the new frame with the ones before, and `fs_show`
// sharpens the mix a little and puts it into the window.

const MOST: f32 = 24.0;     // So many frames count while something moves somewhere,
const FAST: f32 = 12.0;     // and only the new one where it is this fast, in pixels per frame.
const PULL: f32 = 4.0;      // How much less a color counts that isn't there anymore.
const SETTLED: f32 = 8.0;   // After so many frames without a change all of them count,
const DONE: f32 = 72.0;     // and after so many the mix is done: every shift of the camera was there once.
const SHARP: f32 = 0.25;    // How much the picture is sharpened: 0 is not at all.

@group(0) @binding(0)
var past: texture_2d<f32>;              // The mix so far.
@group(0) @binding(1)
var smooth_sampler: sampler;
@group(0) @binding(2)
var fresh: texture_2d<f32>;             // The new frame,
@group(0) @binding(3)
var motion: texture_2d<f32>;            // how far its pixels moved,
@group(0) @binding(4)
var depth: texture_depth_2d;            // and how far away they are.

// For how many frames nothing has changed. Below 0 there is no mix yet.
var<immediate> still: f32;

// What the vertex shader hands on to the fragment shaders.
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,         // (0, 0) top left, (1, 1) bottom right.
};

// One big triangle over the whole picture, as in scene.wgsl.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VertexOutput;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@fragment
fn fs_mix(in: VertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let size = vec2<i32>(textureDimensions(fresh));
    let now = textureLoad(fresh, pixel, 0).rgb;
    if still < 0.0 {
        return vec4<f32>(now, 1.0);
    }

    // Nothing has changed for a while, so every frame counts the same. The fourth number of the mix
    // says how many are in it. At some point it is done and stays as it is: every new frame is
    // rounded down a tiny bit, and after a minute the whole picture would be darker.
    if still >= SETTLED {
        let old = textureLoad(past, pixel, 0);
        if still >= DONE {
            return old;
        }
        return vec4<f32>(mix(old.rgb, now, 1.0 / (old.a + 1.0)), old.a + 1.0);
    }

    // Look at the pixel and its eight neighbors: what colors are there, and which one is nearest?
    var low = now;
    var high = now;
    var nearest = 2.0;
    var place = pixel;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let near = clamp(pixel + vec2<i32>(x, y), vec2<i32>(0), size - 1);
            let color = textureLoad(fresh, near, 0).rgb;
            low = min(low, color);
            high = max(high, color);
            let away = textureLoad(depth, near, 0);
            if away < nearest {
                nearest = away;
                place = near;
            }
        }
    }

    // Where was this before? The nearest neighbor decides, so the edge of a card moves with it.
    let way = textureLoad(motion, place, 0).xy;
    let before = in.uv - way;
    if any(before < vec2<f32>(0.0)) || any(before > vec2<f32>(1.0)) {
        return vec4<f32>(now, 1.0);
    }

    let old = textureSampleLevel(past, smooth_sampler, before, 0.0);

    // The faster something moves, the fewer frames count. So nothing stays behind where a card was:
    // the mix there is only one frame old.
    let speed = length(way * vec2<f32>(size));
    let slow = max(1.0 - speed / FAST, 0.0);
    var frames = min(old.a, MOST * slow * slow);

    // Something may look different now, like the cloth when a shadow falls on it. A color that
    // isn't there anymore is pulled to the nearest one that is, and counts less.
    let color = clamp(old.rgb, low, high);
    let off = abs(old.rgb - color) / (high - low + 0.004);
    frames /= 1.0 + PULL * max(max(off.x, off.y), off.z);
    return vec4<f32>(mix(color, now, 1.0 / (frames + 1.0)), frames + 1.0);
}

// Every pixel moves a bit away from its neighbors, but never beyond them, so edges get no bright rim.
// The square root makes the steps between colors as big as the eye sees them.
@fragment
fn fs_show(in: VertexOutput) -> @location(0) vec4<f32> {
    let step = 1.0 / vec2<f32>(textureDimensions(past));
    let color = shade(in.uv);
    let left = shade(in.uv - vec2<f32>(step.x, 0.0));
    let right = shade(in.uv + vec2<f32>(step.x, 0.0));
    let up = shade(in.uv - vec2<f32>(0.0, step.y));
    let down = shade(in.uv + vec2<f32>(0.0, step.y));
    let low = min(color, min(min(left, right), min(up, down)));
    let high = max(color, max(max(left, right), max(up, down)));
    let sharper = color + (color * 4.0 - left - right - up - down) * SHARP;
    let result = clamp(sharper, low, high);
    return vec4<f32>(result * result, 1.0);
}

fn shade(uv: vec2<f32>) -> vec3<f32> {
    return sqrt(max(textureSampleLevel(past, smooth_sampler, uv, 0.0).rgb, vec3<f32>(0.0)));
}
