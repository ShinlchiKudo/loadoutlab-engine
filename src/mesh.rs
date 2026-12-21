//! Meshes: shapes made of corners (vertices) and triangles, stored on the graphics card.

use wgpu::util::DeviceExt;

/// Identifies a mesh stored by the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshId(pub(crate) usize);

/// One corner of a shape, laid out in memory exactly as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// Where the corner is (x, y, z).
    pub position: [f32; 3],
    /// Where the corner sits on the texture: (0, 0) is its top left, (1, 1) its bottom right.
    pub uv: [f32; 2],
    /// The corner's color (red, green, blue, each 0 to 1); it tints the texture.
    pub color: [f32; 3],
}

impl Vertex {
    /// The shader's inputs: position, uv and color at `@location(0)`, `(1)` and `(2)`.
    const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x3];

    /// Tells the pipeline how one `Vertex` lies in the vertex buffer.
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            // Bytes from one corner to the next.
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            // Move to the next corner for every corner (not for every copy).
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

/// A shape on the graphics card: its corners and the triangles between them.
pub struct Mesh {
    /// The corners.
    vertex_buffer: wgpu::Buffer,
    /// The triangles: three corner numbers each.
    index_buffer: wgpu::Buffer,
    /// How many corner numbers the index buffer holds.
    index_count: u32,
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

    // Radius, height and brightness from the inner lip down to the base.
    let profile = [
        (radius * 0.60, height, 1.0),
        (radius - bevel, height, 1.0),
        (radius - bevel * 0.293, height - bevel * 0.293, 0.95),
        (radius, height - bevel, 0.85),
        (radius, bevel, 0.75),
        (radius - bevel * 0.293, bevel * 0.293, 0.65),
        (radius - bevel, 0.0, 0.60),
    ];

    let mut previous = 1_u16;
    for (r, y, brightness) in profile {
        let first = vertices.len() as u16;
        let scale = r / radius;
        for point in &rim {
            let [x, _, z] = point.position;
            vertices.push(Vertex {
                position: [x * scale, y, z * scale],
                // Sample inside the artwork so transparent borders do not cut holes in the side.
                uv: point.uv.map(|v| 0.5 + (v - 0.5) * scale.min(0.94)),
                color: [brightness; 3],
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
        color: [0.60; 3],
    });
    for i in 0..SEGMENTS {
        let next = (i + 1) % SEGMENTS;
        indices.extend_from_slice(&[bottom, previous + next, previous + i]);
    }
    (vertices, indices)
}

impl Mesh {
    /// Copies the corners and triangles to the graphics card.
    pub fn new(device: &wgpu::Device, label: &str, vertices: &[Vertex], indices: &[u16]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            // bytemuck turns the corners into plain bytes.
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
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
    /// It has no bottom side, since that one is never seen. Each side is a little darker
    /// than the top, a simple stand-in for light.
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
        // One side: four corners, counter-clockwise seen from outside, and how bright it is.
        let mut side = |corners: [[f32; 3]; 4], brightness: f32| {
            let first = vertices.len() as u16;
            let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
            for (position, uv) in corners.into_iter().zip(uvs) {
                let color = color.map(|c| c * brightness);
                vertices.push(Vertex {
                    position,
                    uv,
                    color,
                });
            }
            indices.extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
        };
        // Top: full brightness.
        side([[-x, y, z], [x, y, z], [x, y, -z], [-x, y, -z]], 1.0);
        // Front, towards the player.
        side([[-x, 0.0, z], [x, 0.0, z], [x, y, z], [-x, y, z]], 0.8);
        // Right and left.
        side([[x, 0.0, z], [x, 0.0, -z], [x, y, -z], [x, y, z]], 0.65);
        side([[-x, 0.0, -z], [-x, 0.0, z], [-x, y, z], [-x, y, -z]], 0.65);
        // Back, towards the dealer.
        side([[x, 0.0, -z], [-x, 0.0, -z], [-x, y, -z], [x, y, -z]], 0.5);
        Self::new(device, label, &vertices, &indices)
    }

    /// Draws the mesh; the render pass must already have a pipeline set.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        // All triangles, 1 copy, no offset for the corner numbers.
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::rounded_disc_geometry;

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
