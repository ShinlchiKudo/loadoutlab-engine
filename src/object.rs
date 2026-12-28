//! Objects: the things at the table, each a mesh with a texture at its own place.

use glam::Mat4;

use crate::mesh::MeshId;
use crate::texture::TextureId;

/// A thing that can move: what it is and its number, for example `("card", 17)`.
pub type Thing = (&'static str, usize);

/// One thing at the table, like the table top or one side of a card.
/// It only holds numbers, so a game can build its objects again quickly after every action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Object {
    /// The shape, built around the middle of the table (from `Engine::rectangle` and so on).
    pub mesh: MeshId,
    /// The image on the shape (from `Engine::load_texture`, or `Engine::white` for none).
    pub texture: TextureId,
    /// The model matrix: moves the shape from the middle of the table to its own place,
    /// and turns it, for example to lay a card face down.
    pub transform: Mat4,
    /// The thing this belongs to, the same in every frame, so the engine knows how it moved. All
    /// parts of a thing share it and always come in the same order. `None` for everything that
    /// stays where it is, and for prints on something else.
    pub thing: Option<Thing>,
}
