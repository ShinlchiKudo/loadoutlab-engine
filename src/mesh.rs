//! Meshes: shapes made of corners (vertices) and triangles, stored on the graphics card.

use std::collections::HashMap;

use glam::Vec3;

use wgpu::util::DeviceExt;

/// Identifies a mesh stored by the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshId(pub(crate) usize);

/// One corner of a shape, laid out in memory exactly as the shader reads it.
/// A game builds its own shapes from them, see `Engine::mesh`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// Where the corner is (x, y, z).
    pub position: [f32; 3],
    /// Where the corner sits on the texture: (0, 0) is its top left, (1, 1) its bottom right.
    /// Values beyond that need a texture that repeats (see `Engine::load_tiles`).
    pub uv: [f32; 2],
    /// The corner's color (red, green, blue); it tints the texture. 1 keeps the texture as it
    /// is, less makes it darker and more makes it brighter.
    pub color: [f32; 3],
}

/// How much two triangles may bend away from each other and still look like one round surface:
/// the cosine of about 45 degrees.
const ROUND: f32 = 0.7;

/// A corner as it goes to the graphics card: with the direction its surface looks in (the normal). The light needs it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Corner {
    vertex: Vertex,
    normal: [f32; 3],
}

/// Gives every corner of every triangle its normal, tree corners per triangle. Where triangles
/// meet ar a flat angle they share it, so a chip looks round. At a sharp edge, as one a box, every side keeps its own.
fn corners(vertices: &[Vertex], indices: &[u16]) -> Vec<Corner> {
    let vertex = |index: u16| vertices[usize::from(index)];
    let place = |index: u16| vertex(index).position.map(|way| (way * 1e5).round() as i32);  // Corners closer than a hundredth of...
    let triangles = indices.as_chunks::<3>().0;                                             // ... a millimeter are the same Place

    // The cross product of two edges is upright on the trigangle. A big triangle gets a long
    // one, so it counts more then a small one.
    let mut fronts = Vec::new();
    let mut around: HashMap<[i32; 3], Vec<Vec3>> = HashMap::new();
    for triangle in triangles {
        let [a, b, c] = triangle.map(|index| Vec3::from(vertex(index).position));
        let front = (b - a).cross(c - a);
        fronts.push(front.normalize_or_zero());
        for &index in triangle {
            around.entry(place(index)).or_default().push(front);
        }
    }

    let mut corners = Vec::with_capacity(indices.len());
    for (triangle, own) in triangles.iter().zip(fronts) {
        for &index in triangle {
            let same_surface: Vec3 = around[&place(index)]
                .iter()
                .filter(|front| front.normalize_or_zero().dot(own) > ROUND)
                .sum();
            corners.push(Corner {
                vertex: vertex(index),
                normal: same_surface.normalize_or(own).to_array(),
            });
        }
    }
    corners
}

/// A shape on the graphics card: its corners and the triangles between them.
pub struct Mesh {
    /// The corners, three in a row for every triangle.
    corner_buffer: wgpu::Buffer,
    /// How many corners the buffer holds.
    corner_count: u32,
}

/// Every triangle needs three corners that exist: the graphics card would read any other number
/// from memory that isn't part of the shape.
fn check(vertices: &[Vertex], indices: &[u16]) {
    assert!(!indices.is_empty() && indices.len().is_multiple_of(3));
    assert!(indices.iter().all(|&i| usize::from(i) < vertices.len()));
}

/// Builds an upward-facing disc with vertex zero at its center.
fn disc_geometry(radius: f32, segments: u16) -> (Vec<Vertex>, Vec<u16>) {
    use std::f32::consts::TAU;

    assert!(radius > 0.0 && segments >= 3);
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let color = [1.0, 1.0, 1.0];

    vertices.push(Vertex {
        position: [0.0, 0.0, 0.0],
        uv: [0.5, 0.5],
        color,
    });

    for i in 0..segments {
        let fraction = f32::from(i) / f32::from(segments);
        let angle = TAU * fraction;
        let (sin, cos) = angle.sin_cos();
        vertices.push(Vertex {
            position: [radius * cos, 0.0, -radius * sin],
            uv: [0.5 + 0.5 * cos, 0.5 - 0.5 * sin],
            color,
        });

        // Wrap the final triangle back to the first rim vertex.
        let current = i + 1;
        let next = (i + 1) % segments + 1;
        indices.extend_from_slice(&[0, current, next]);
    }
    (vertices, indices)
}

/// Builds a closed disc with a shallow recess and a rounded outer edge.
fn rounded_disc_geometry(radius: f32, height: f32) -> (Vec<Vertex>, Vec<u16>) {
    assert!(radius.is_finite() && radius > 0.0);
    assert!(height.is_finite() && height > 0.0);

    const SEGMENTS: u16 = 64;
    let bevel = (height * 0.18).min(radius * 0.08);
    let floor = height - bevel * 0.4;
    let (mut vertices, mut indices) = disc_geometry(radius, SEGMENTS);

    // Keep a copy of the full-size rim as a template for every ring.
    let rim = vertices[1..].to_vec();
    for vertex in &mut vertices {
        vertex.position[0] *= 0.55;
        vertex.position[1] = floor;
        vertex.position[2] *= 0.55;
        vertex.uv = vertex.uv.map(|v| 0.5 + (v - 0.5) * 0.55);
    }

    // Radius and height from the inner lip down to the base.
    let profile = [
        (radius * 0.60, height),
        (radius - bevel, height),
        (radius - bevel * 0.293, height - bevel * 0.293),
        (radius, height - bevel),
        (radius, bevel),
        (radius - bevel * 0.293, bevel * 0.293),
        (radius - bevel, 0.0),
    ];

    let mut previous = 1_u16;
    for (r, y) in profile {
        let first = vertices.len() as u16;
        let scale = r / radius;
        for point in &rim {
            let [x, _, z] = point.position;
            vertices.push(Vertex {
                position: [x * scale, y, z * scale],
                // Sample inside the artwork so transparent borders do not cut holes in the side.
                uv: point.uv.map(|v| 0.5 + (v - 0.5) * scale.min(0.94)),
                color: [1.0; 3],
            });
        }

        for i in 0..SEGMENTS {
            let next = (i + 1) % SEGMENTS;
            let a = previous + i;
            let b = first + i;
            let c = first + next;
            let d = previous + next;
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
        previous = first;
    }

    // Reverse the winding so the bottom faces down.
    let bottom = vertices.len() as u16;
    vertices.push(Vertex {
        position: [0.0, 0.0, 0.0],
        uv: [0.5, 0.5],
        color: [1.0; 3],
    });
    for i in 0..SEGMENTS {
        let next = (i + 1) % SEGMENTS;
        indices.extend_from_slice(&[bottom, previous + next, previous + i]);
    }
    (vertices, indices)
}

impl Mesh {
    /// The shader's inputs: position, uv, color and normal at `@location(0)` to `(3)`.
    const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3, 3 => Float32x3];

    /// Tells the pipeline how one `Corner` lies in the buffer.
    pub(crate) fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            // Bytes from one corner to the next.
            array_stride: std::mem::size_of::<Corner>() as wgpu::BufferAddress,
            // Move to the next corner for every corner (not for every copy).
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }

    /// Copies the corners and triangles to the graphics card, with the directions the light
    /// needs.
    pub fn new(device: &wgpu::Device, label: &str, vertices: &[Vertex], indices: &[u16]) -> Self {
        check(vertices, indices);
        let corners = corners(vertices, indices);
        let corner_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            // bytemuck turns the corners into plain bytes.
            contents: bytemuck::cast_slice(&corners),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Self {
            corner_buffer,
            corner_count: corners.len() as u32,
        }
    }

    /// Uploads a rounded disc with its base at y = 0.
    pub fn rounded_disc(device: &wgpu::Device, label: &str, radius: f32, height: f32) -> Self {
        let (vertices, indices) = rounded_disc_geometry(radius, height);
        Self::new(device, label, &vertices, &indices)
    }

    /// A flat rectangle lying on the table around its middle, facing up, in one color.
    /// `width` goes from left to right (x), `length` away from the player (z).
    /// A texture lies on it upright, seen from the player: its top edge is the far side.
    pub fn rectangle(
        device: &wgpu::Device,
        label: &str,
        width: f32,
        length: f32,
        color: [f32; 3],
    ) -> Self {
        let x = width / 2.0;
        let z = length / 2.0;
        // A small helper: one corner at (x, z) on the table (y = 0) and its place (u, v)
        // on the texture.
        let corner = |x: f32, z: f32, u: f32, v: f32| Vertex {
            position: [x, 0.0, z],
            uv: [u, v],
            color,
        };
        let vertices = [
            corner(-x, z, 0.0, 1.0),  // 0: near left (towards the player)
            corner(x, z, 1.0, 1.0),   // 1: near right
            corner(x, -z, 1.0, 0.0),  // 2: far right
            corner(-x, -z, 0.0, 0.0), // 3: far left
        ];
        // Two triangles, counter-clockwise seen from above, so the front faces up.
        let indices = [0, 1, 2, 0, 2, 3];
        Self::new(device, label, &vertices, &indices)
    }

    /// A box standing on the table: its bottom at y = 0, around the middle in x and z.
    /// It has no bottom side, since that one is never seen.
    pub fn cuboid(
        device: &wgpu::Device,
        label: &str,
        width: f32,
        height: f32,
        length: f32,
        color: [f32; 3],
    ) -> Self {
        let x = width / 2.0;
        let y = height;
        let z = length / 2.0;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        // One side: four corners, counter-clockwise seen from outside.
        let mut side = |corners: [[f32; 3]; 4]| {
            let first = vertices.len() as u16;
            let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
            for (position, uv) in corners.into_iter().zip(uvs) {
                vertices.push(Vertex {
                    position,
                    uv,
                    color,
                });
            }
            indices.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
        };
        // Top.
        side([[-x, y, z], [x, y, z], [x, y, -z], [-x, y, -z]]);
        // Front, towards the player.
        side([[-x, 0.0, z], [x, 0.0, z], [x, y, z], [-x, y, z]]);
        // Right and left.
        side([[x, 0.0, z], [x, 0.0, -z], [x, y, -z], [x, y, z]]);
        side([[-x, 0.0, -z], [-x, 0.0, z], [-x, y, z], [-x, y, -z]]);
        // Back, towards the dealer.
        side([[x, 0.0, -z], [-x, 0.0, -z], [-x, y, -z], [x, y, -z]]);
        Self::new(device, label, &vertices, &indices)
    }

    /// Draws the mesh; the render pass must already have a pipeline set.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.corner_buffer.slice(..));
        // All triangles, 1 copy.
        pass.draw(0..self.corner_count, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::{Vec3, corners};
    use super::{Vertex, check, rounded_disc_geometry};

    /// Three corners in one place; only their number counts here.
    const CORNERS: [Vertex; 3] = [Vertex {
        position: [0.0; 3],
        uv: [0.0; 2],
        color: [1.0; 3],
    }; 3];

    #[test]
    fn a_shape_with_all_its_corners_is_fine() {
        check(&CORNERS, &[0, 1, 2, 2, 1, 0]);
    }

    #[test]
    #[should_panic]
    fn a_triangle_needs_corners_that_exist() {
        check(&CORNERS, &[0, 1, 3]);
    }

    #[test]
    #[should_panic]
    fn a_triangle_needs_three_corners() {
        check(&CORNERS, &[0, 1, 2, 0]);
    }

        /// A corner at this place.
    fn at(position: [f32; 3]) -> Vertex {
        Vertex {
            position,
            uv: [0.0; 2],
            color: [1.0; 3],
        }
    }

    #[test]
    fn a_sharp_edge_keeps_two_directions() {
        // A step: one triangle lies flat, the other stands upright at its front edge.
        let step = [
            at([0.0, 0.0, 0.0]),
            at([1.0, 0.0, 0.0]),
            at([0.0, 0.0, -1.0]),
            at([0.0, -1.0, 0.0]),
        ];
        let corners = corners(&step, &[0, 1, 2, 0, 3, 1]);
        assert!(corners[..3].iter().all(|c| c.normal == [0.0, 1.0, 0.0]));
        assert!(corners[3..].iter().all(|c| c.normal == [0.0, 0.0, 1.0]));
    }

    #[test]
    fn a_chip_is_round_and_flat_on_its_face() {
        let (vertices, indices) = rounded_disc_geometry(0.020, 0.0034);
        let corners = corners(&vertices, &indices);
        assert_eq!(corners.len(), indices.len());
        for corner in &corners {
            let [x, y, z] = corner.vertex.position;
            let normal = Vec3::from(corner.normal);
            assert!((normal.length() - 1.0).abs() < 1e-4);
            let outward = Vec3::new(x, 0.0, z);
            if outward.length() < 0.010 && y > 0.0 {
                // The middle of the face looks straight up.
                assert!(normal.y > 0.999);
            } else if outward.length() > 0.0199 {
                // The side looks away from the middle, also between two straight pieces.
                assert!(normal.dot(outward.normalize()) > 0.9);
            }
        }
    }


    #[test]
    fn rounded_disc_has_a_closed_surface() {
        let (vertices, indices) = rounded_disc_geometry(0.020, 0.0034);
        let mut edges = std::collections::HashMap::new();

        for triangle in indices.chunks_exact(3) {
            let [a, b, c] = [triangle[0], triangle[1], triangle[2]];
            for (from, to) in [(a, b), (b, c), (c, a)] {
                assert!(usize::from(from) < vertices.len());
                assert_ne!(from, to);
                *edges.entry((from, to)).or_insert(0) += 1;
            }
        }

        assert!(!edges.is_empty());
        for (&(a, b), &count) in &edges {
            assert_eq!(count, 1);
            assert_eq!(edges.get(&(b, a)), Some(&1));
        }
    }
}
