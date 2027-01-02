// Males the  coarse shadow map: one pixel for every block of the fine one, with the height of the highest thing
// in it (see shdow.rs). Where that isn't higher than the surface itself, the shader fot the shadows is done at once.

const BLOCK: i32 = 32;  // Pixels per block and side, the same as `BLOCK` in shadow.rs.

@group(0) @binding(0)
var heights: texture_depth_2d;

// Reads four neighboring heights at once. One by one this map takes so long that weak computers stutter.
@group(0) @binding(1)
var plain: sampler;

// One tiangle that is bigger than the map: ths corners lie at (-1, -1), (3, -1) and (-1, 3).
@vertex
fn vs_tops(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32(index & 1u) * 4.0 - 1.0;
    let y = f32(index >> 1u) * 4.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs_tops(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let first = floor(position.xy) * f32(BLOCK);
    let size = vec2<f32>(textureDimensions(heights));
    // The nearest something is to the lamp, the smaller its numbe in the depth buffer.
    var nearest = vec4<f32>(1.0);
    for (var y = 1; y < BLOCK; y += 2) {
        for (var x = 1; x < BLOCK; x += 2) {
            // The place where the four pixels meet.
            let middle = (first + vec2<f32>(f32(x), f32(y))) / size;
            nearest = min(nearest, textureGather(heights, plain, middle));
        }
    }
    // `height_of` in shadow.wgsl makes a height out of it.
    return vec4<f32>(min(min(nearest.x, nearest.y), min(nearest.z, nearest.w)));
}
