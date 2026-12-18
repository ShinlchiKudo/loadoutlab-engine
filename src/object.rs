//! Objects: the things at the table, each a mesh at its own place.

use glam::Mat4;

use crate::mesh::Mesh;

/// One thing at the table, like the table top or a card.
pub struct Object {
    /// The shape, built around the middle of the table.
    pub mesh: Mesh,
    /// The model matrix: moves the shape from the middle of the table to its own place.
    /// Later it also turns it, for example to flip a card.
    pub transform: Mat4,
}

impl Object {
    /// Draws the object: hands its transform to the shader, then draws its mesh.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        // Immediates: a few bytes that go straight to the shader with this one draw call.
        pass.set_immediates(0, bytemuck::bytes_of(&self.transform));
        self.mesh.draw(pass);
    }
}
