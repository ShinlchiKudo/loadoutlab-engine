//! Pictures: images flat on the screen, over the plates and under the labels.
//! A game shows a symbol with them, for example as a button.

use glam::Vec2;

use crate::texture::TextureId;

/// One picture on the screen, in the 1920 x 1080 units of the labels (see label.rs).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Picture {
    /// The image; its see-through parts stay see-through.
    pub texture: TextureId,
    /// Its middle.
    pub center: Vec2,
    /// Its width and height. The image is stretched to fit.
    pub size: Vec2,
    /// Tints the image: red, green, blue and how solid it is. 1 keeps the image as it is, less
    /// makes it darker and more makes it brighter.
    pub color: [f32; 4],
}
