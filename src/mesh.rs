//! Meshes: shapes made of corners (vertices) and triangles, stored on the graphics card.

use wgpu::util::DeviceExt;

/// One corner of a shape, laid out in memory exactly as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    /// Where the corner is (x, y, z).
    pub position: [f32; 3],
    /// The corner's color (red, green, blue, each 0 to 1).
    pub color: [f32; 3],
}

impl Vertex {
    /// The shader's inputs: `@location(0)` is the position, `@location(1)` the color.
    const ATTRIBUTES: [wgpu::VertexAttribute; 2] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];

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
    pub fn rectangle(
        device: &wgpu::Device,
        label: &str,
        width: f32,
        length: f32,
        color: [f32; 3],
    ) -> Self {
        let x = width / 2.0;
        let z = length / 2.0;
        // A small helper: one corner at (x, z) on the table (y = 0) with the rectangle's color.
        let corner = |x: f32, z: f32| Vertex {
            position: [x, 0.0, z],
            color,
        };
        let vertices = [
            corner(-x, z),  // 0: near left (towards the player)
            corner(x, z),   // 1: near right
            corner(x, -z),  // 2: far right
            corner(-x, -z), // 3: far left
        ];
        // Two triangles, counter-clockwise seen from above, so the front faces up.
        let indices = [0, 1, 2, 0, 2, 3];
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
