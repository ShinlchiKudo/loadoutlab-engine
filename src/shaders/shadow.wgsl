// How shadows under the lamp (see shadow.rs). The renderer puts this file behind light.wgsl, so all
// three are one shader for the graphics card.

// The shadow map: the table as the lamp sees it. Every pixel knows how high the things there are.
@group(2) @binding(0)
var heights: texture_depth_2d;

// The same very coarse: only the highest thing in every block of the map (see tops.wgsl).
@group(2) @binding(1)
var tops: texture_2d<f32>;

// Compares a height with four neighboring pixels of the fine map and blends the four answers.
@group(2) @binding(2)
var compare: sampler_comparison;


const FEW: i32 = 10;        // So many places are checked to find what is in the way,
const MANY: i32 = 16;       // so many to see how much of the lamp it hides,
const NEAR: i32 = 8;        // and so many to see what stands close around.
const SHARP: f32 = 0.0009;  // The narrowest soft edge, in meters,
const WIDE: f32 = 0.022;    // and the widest one. A block of the map is a bit bigger.
const CLOSE: f32 = 0.0075;  // How far the dark line reaches where things touch, in meters.
const GAP: f32 = 0.00016;   // Smaller steps don't count, or a surface would shadow itself.
const LOWEST: f32 = -0.2;   // Shadows are only calculated down to here, in meters. A floor is far below.
const HIGHEST: f32 = 4.0;   // The map ends at this height in the measure of `landing`: four fifths of the way up to the lamp.


// The map holds numbers from 0 to 1, so the heights of `landing` have to fit in between: 0 is `HIGHEST`, and
// 1 is infinitely far below the table. It must stay a straight line, because between two corners the
// graphics card only draws straight lines.
fn depth_of(height: f32) -> f32 {
    return (HIGHEST - height) / (HIGHEST + 1.0);
}

// The same backwards.
fn height_of(depth: f32) -> f32 {
    return HIGHEST - (HIGHEST + 1.0) * depth;
}

// Follows the light through a point down to the table. x and y: where it lands there (x and z at the table).
// z: how high the point is for the lamp; 0 is the table, 1 ia half way up to lamp.
fn landing(place: vec3<f32>) -> vec3<f32> {
    let height = place.y / (frame.lamp.y - place.y);
    return vec3<f32>(place.xz + (place.xz - frame.lamp.xz) * height, height);
}

// What the vertex shader of the shadow map hands on.
struct ShadowCorner {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

// Draws a corner into the shadow map: tha lamp is a second camera that looks down at the table.
@vertex
fn vs_shadow(in: VertexInput) -> ShadowCorner {
    let place = vec4<f32>(in.position, 1.0) * object.transform;
    let point = landing(place);
    let at = (point.xy - frame.area.xy) / frame.area.zw;    // From 0 to 1 across the map.
    let spot = vec3<f32>(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, depth_of(point.z));

    // Things close to the lamo look bigger. The graphics card divides by the fourth number, so everything is
    // multiplied by it first: the distance down from the lamp.
    var out: ShadowCorner;
    out.position = vec4<f32>(spot, 1.0) * (frame.lamp.y - place.y);
    // A floor would fill the whole map and hide nothing from the lamp. Behind the end of the map
    // it isn't drawn.
    if place.y < LOWEST {
        out.position = vec4<f32>(0.0, 0.0, 2.0, 1.0);
    }
    out.uv = in.uv;
    return out; 
}

// The map only need heights, no colors. See-throug pixels, like the round corners of a card,
// don't throw a shadow.
@fragment
fn fs_shadow(in: ShadowCorner) {
    if textureSample(object_texture, object_sampler, in.uv).a < 0.5 {
        discard;
    }
}

// How high the things are at this place of the map, in the same measure as `landing`.
fn height_at(at: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(heights));
    let pixel = clamp((at - frame.area.xy) / frame.area.zw * size, vec2<f32>(0.0), size - 1.0);
    return height_of(textureLoad(heights, vec2<i32>(pixel), 0));
}

// How much of this place of the map is higher than `height`: 0 is nothing, 1 is everything.
fn higher_than(height: f32, at: vec2<f32>) -> f32 {
    let uv = (at - frame.area.xy) / frame.area.zw;
    return 1.0 - textureSampleCompareLevel(heights, compare, uv, depth_of(height));
}

// The highest thing in the block of this place and in eight blocks around it.
fn top_around(at: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(tops));
    let block = vec2<i32>((at - frame.area.xy) / frame.area.zw * size);
    var top = -1.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let near = clamp(block + vec2<i32>(x, y), vec2<i32>(0), vec2<i32>(size) - 1);
            top = max(top, height_of(textureLoad(tops, near, 0).r));
        }
    }
    return top;
}

// Spreads `count` points evenly over a circle, like the seeds in a sunflower.
fn seed(index: i32, count: i32) -> vec2<f32> {
    let angle = f32(index) * 2.39996;
    return sqrt((f32(index) + 0.5) / f32(count)) * vec2<f32>(cos(angle), sin(angle));
}

// x: how much of the lamp is hidden from place, y: how much stands close around ti. 0 nothing, 1 everything.
fn hidden(place: vec3<f32>, normal: vec3<f32>,) -> vec2<f32> {
    // The map only knows the table. A floor or a wall around it needs no shadow.
    let beside = abs((place.xz - frame.area.xy) / frame.area.zw - 0.5);
    if place.y < LOWEST || max(beside.x, beside.y) > 0.5 {
        return vec2<f32>(0.0);
    }
    let here = landing(place);
    // High things throw their shadow far away. Where it lands beside the map, nothing is known about it.
    let lands = abs((here.xy - frame.area.xy) / frame.area.zw - 0.5);
    if max(lands.x, lands.y) > 0.5 {
        return vec2<f32>(0.0);
    }
    let towards = dot(normal, frame.lamp.xyz - place);
    if frame.shadow.x <= 0.0 || towards <= 0.0 || top_around(here.xy) <= here.z + GAP {
        return vec2<f32>(0.0);
    }

    // A slanted surface gets higher to one side. That must not count as something in the way.
    let slope = -normal.xz / towards;
    let gap = GAP + length(slope) * SHARP;

    // Every pixel turns the points a bit differently. without it a soft edge would habe steps.
    let angle = 6.28319 * fract(52.98293 * fract(dot(here.xy, vec2<f32>(134.2, 11.67))));
    let turn = mat2x2<f32>(cos(angle), sin(angle), -sin(angle), cos(angle));

    // First a few places in a wide circle: something in the way, and jow high is it ?
    var found = 0.0;
    var above = 0.0;
    for (var i = 0; i < FEW; i++) {
        let step = turn * seed(i, FEW) * WIDE;
        let higher = height_at(here.xy + step) - here.z - max(dot(slope, step), 0.0);
        if higher > gap {
            found += 1.0;
            above += higher;
        }
    }
    if found == 0.0 {
        return vec2<f32>(0.0);
    }

    // The higher it is, the softer the edge of its shadow. Than many places in a circle of that size:
    // the part of them is higher is the part of the lamp thar is hidden.
    let soft = clamp(frame.shadow.y * above / found, SHARP, WIDE);
    var dark = 0.0;
    var close = 0.0;
    for (var i = 0; i < MANY; i++) {
        let step = turn * seed(i, MANY) * soft;
        dark += higher_than(here.z + max(dot(slope, step), 0.0) + gap, here.xy + step);
    }
    for (var i = 0; i < NEAR; i++) {
        let step = turn * seed(i, NEAR) * CLOSE;
        close += higher_than(here.z + max(dot(slope, step), 0.0) + gap, here.xy + step);
    }
    // A surface that turns away from the lamp has no shadow at all (see above). The dark line must get weaker
    // on the way there, or a round thing would have a hard edge. What lies flat keeps all of it.
    let turned = smoothstep(0.0, 0.5, towards / distance(frame.lamp.xyz, place));
    return vec2<f32>(dark / f32(MANY), turned * close / f32(NEAR));
}
