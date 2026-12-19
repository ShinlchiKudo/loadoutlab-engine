//! Meshes: shapes made of corners (vertices) and triangles, stored on the graphics card.

use wgpu::util::DeviceExt;

/// The number of a mesh the engine keeps (from `Engine::rectangle` or `Engine::cuboid`).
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
