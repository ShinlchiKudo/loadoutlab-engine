//! The engine: everything a game uses to put things on the table.

use std::io;
use std::path::Path;
use std::sync::Arc;

use glam::{Vec2, Vec3};
use image::{Rgba, RgbaImage};
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::label::Label;
use crate::mesh::{Mesh, MeshId};
use crate::object::Object;
use crate::renderer::Renderer;
use crate::texture::{Texture, TextureId};

/// What a game works with: it loads textures and a font, builds meshes, sets the camera and
/// fills `objects` and `labels`. The engine draws both in every frame.
pub struct Engine {
    /// Talks to the graphics card.
    renderer: Renderer,
    /// All meshes; a `MeshId` is a place in this list.
    meshes: Vec<Mesh>,
    /// All textures; a `TextureId` is a place in this list. Number 0 is plain white.
    textures: Vec<Texture>,
    /// Everything that is drawn, in any order (the depth buffer sorts it out).
    pub objects: Vec<Object>,
    /// All texts on the screen, drawn over the table in this order (the last one on top).
    /// They need a font, see `load_font`.
    pub labels: Vec<Label>,
    /// True once the game wants to stop.
    closing: bool,
}

impl Engine {
    /// Opens the graphics card for the window and prepares the white texture.
    pub(crate) fn new(window: Arc<Window>, display: OwnedDisplayHandle) -> Self {
        let renderer = Renderer::new(window, display);
        let white_pixel = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 255]));
        let white = renderer.create_texture("white", white_pixel);
        Self {
            renderer,
            meshes: Vec::new(),
            textures: vec![white],
            objects: Vec::new(),
            labels: Vec::new(),
            closing: false,
        }
    }

    /// Loads an image file (PNG) as a texture.
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> Result<TextureId, image::ImageError> {
        let path = path.as_ref();
        let image = image::open(path)?.to_rgba8();
        let texture = self.renderer.create_texture(&path.to_string_lossy(), image);
        self.textures.push(texture);
        Ok(TextureId(self.textures.len() - 1))
    }

    /// Loads the font (TTF or OTF) that all labels use. It must have one fixed weight:
    /// of a variable font only the default weight would be used.
    pub fn load_font(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let bytes = std::fs::read(path)?;
        self.renderer.set_font(&bytes)
    }

    /// Plain white: an object with it shows just the color of its mesh.
    pub fn white(&self) -> TextureId {
        TextureId(0)
    }

    /// Builds a flat rectangle lying on the table (see `Mesh::rectangle`).
    pub fn rectangle(&mut self, label: &str, width: f32, length: f32, color: [f32; 3]) -> MeshId {
        let mesh = Mesh::rectangle(self.renderer.device(), label, width, length, color);
        self.add_mesh(mesh)
    }

    /// Builds a box standing on the table (see `Mesh::cuboid`).
    pub fn cuboid(
        &mut self,
        label: &str,
        width: f32,
        height: f32,
        length: f32,
        color: [f32; 3],
    ) -> MeshId {
        let mesh = Mesh::cuboid(self.renderer.device(), label, width, height, length, color);
        self.add_mesh(mesh)
    }

    /// Puts the camera's eye at `eye`, looking at `target` (in meters, see camera.rs).
    pub fn set_camera(&mut self, eye: Vec3, target: Vec3) {
        self.renderer.set_camera(eye, target);
    }

    /// Where a point at the table appears on the screen, in the units of the labels
    /// (1920 x 1080, see label.rs). So a label can stand next to a card.
    pub fn screen_position(&self, point: Vec3) -> Vec2 {
        self.renderer.screen_position(point)
    }

    /// How wide a label is, its plate included, in the units of the labels.
    /// So several labels can stand in a row.
    pub fn label_width(&self, label: &Label) -> f32 {
        self.renderer.label_width(label)
    }

    /// Closes the window after this frame; the program ends.
    pub fn close(&mut self) {
        self.closing = true;
    }

    /// True once the game called `close`.
    pub(crate) fn closing(&self) -> bool {
        self.closing
    }

    /// Follows a new window size.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
    }

    /// Draws one frame with all objects and labels.
    pub(crate) fn render(&mut self) {
        self.renderer
            .render(&self.meshes, &self.textures, &self.objects, &self.labels);
    }

    /// Keeps a mesh and returns its number.
    fn add_mesh(&mut self, mesh: Mesh) -> MeshId {
        self.meshes.push(mesh);
        MeshId(self.meshes.len() - 1)
    }
}
