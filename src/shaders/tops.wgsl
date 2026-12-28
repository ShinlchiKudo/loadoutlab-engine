// Males the  coarse shadow map: one pixel for every block of the fine one, with the height of the highest thing
// in it (see shdow.rs). Where that isn't higher than the surface itself, the shader fot the shadows is done at once.

const BLOCK: i32 = 32;  // Pixels per block and side, the same as `BLOCK` in shadow.rs.

@group(0) @binding(0)
var heights: texture_depth_2d;

// One tiangle that is bigger than the map: ths corners lie at (-1, -1), (3, -1) and (-1, 3).
@vertex
fn vs_tops(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32(index & 1u) * 4.0 - 1.0;
    let y = f32(index >> 1u) * 4.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs_tops(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let first = vec2<i32>(position.xy) * BLOCK;
    // The nearest something is to the lamp, the smaller its numbe in the depth buffer.
    var nearest = 1.0;
    for (var y = 0; y < BLOCK; y++) {
        for (var x = 0; x < BLOCK; x++) {
            nearest = min(nearest, textureLoad(heights, first + vec2<i32>(x, y), 0));
        }
    }
    return vec4<f32>(1.0 - 2.0 * nearest);  // The same measure as `landing` in shadow.wgsl.
}