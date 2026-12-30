//! The engine: everything a game uses to put things on the table.

use std::io;
use std::path::Path;
use std::sync::Arc;

use glam::{Vec2, Vec3};
use image::{Rgba, RgbaImage};
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::font::FontId;
use crate::label::Label;
use crate::light::{Light, Shine};
use crate::loading::Progress;
use crate::mesh::{Mesh, MeshId, Vertex};
use crate::object::Object;
use crate::picture::Picture;
use crate::plate::Plate;
use crate::renderer::Renderer;
use crate::smoothing::{DlssQuality, Smoothing};
use crate::sound::Speakers;
use crate::texture::{Layer, Texture, TextureId};
use crate::video::Video;
use crate::window::{Screen, WindowMode};

/// What a game works with: it loads textures and a font, builds meshes, sets the camera and
/// fills `objects`, `plates`, `pictures` and `labels`. The engine draws all of them in every frame.
/// It also plays videos.
pub struct Engine {
    /// Talks to the graphics card.
    renderer: Renderer,
    /// All meshes; a `MeshId` is a place in this list.
    meshes: Vec<Mesh>,
    /// All textures; a `TextureId` is a place in this list. Number 0 is plain white.
    textures: Vec<Texture>,
    /// Solid surfaces draw first, then prints blend over them, then glass; each in list order.
    pub objects: Vec<Object>,
    /// Colored rectangles on the screen, drawn over the table and under all labels, in this
    /// order (the last one on top).
    pub plates: Vec<Plate>,
    /// Images on the screen, drawn over the plates and under all labels, in this order.
    pub pictures: Vec<Picture>,
    /// All texts on the screen, drawn over the table in this order (the last one on top).
    /// They need a font, see `load_font`.
    pub labels: Vec<Label>,
    /// How black the whole window is, over everything else: 0 is not at all, 1 is completely. So
    /// a game can fade in and out; even steps look even. It needs a font, too.
    pub blackout: f32,
    /// The way to the loudspeakers.
    speakers: Speakers,
    /// The video that plays right now.
    video: Option<Video>,
    /// Tells the loading screen how much is done.
    progress: Progress,
    /// Where the mouse is in the window, in pixels; `None` while it is outside.
    mouse: Option<Vec2>,
    /// True while the left mouse button is down.
    mouse_held: bool,
    /// The screen the window is on.
    screen: Option<Screen>,
    /// The window the game asked for, until the window has changed.
    window_mode: Option<WindowMode>,
    /// The most frames per second the game wants; `None` is as many as possible.
    frame_rate: Option<u32>,
    /// True once the game wants to stop.
    closing: bool,
}

impl Engine {
    /// Opens the graphics card for the window and prepares the white texture.
    pub(crate) fn new(
        window: Arc<Window>,
        display: OwnedDisplayHandle,
        id: Option<u128>,
        progress: Progress,
    ) -> Self {
        let renderer = Renderer::new(window, display, id);
        let white_pixel = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 255]));
        let white = renderer.create_texture("white", white_pixel);
        // The graphics card is ready.
        progress.step();
        Self {
            renderer,
            meshes: Vec::new(),
            textures: vec![white],
            objects: Vec::new(),
            plates: Vec::new(),
            pictures: Vec::new(),
            labels: Vec::new(),
            blackout: 0.0,
            speakers: Speakers::new(),
            video: None,
            progress,
            mouse: None,
            mouse_held: false,
            screen: None,
            window_mode: None,
            frame_rate: None,
            closing: false,
        }
    }

    /// Loads an image file (PNG) as a texture.
    pub fn load_texture(&mut self, path: impl AsRef<Path>) -> Result<TextureId, image::ImageError> {
        let path = path.as_ref();
        let image = image::open(path)?.to_rgba8();
        let texture = self.renderer.create_texture(&path.to_string_lossy(), image);
        Ok(self.keep(texture))
    }

    /// Loads an image file (PNG) that repeats beyond its edges, like cloth or wood: a corner at
    /// (2.0, 0.0) lies two images further right. The image must fit together at its edges.
    pub fn load_tiles(&mut self, path: impl AsRef<Path>) -> Result<TextureId, image::ImageError> {
        let path = path.as_ref();
        let image = image::open(path)?.to_rgba8();
        let texture = self.renderer.create_tiles(&path.to_string_lossy(), image);
        Ok(self.keep(texture))
    }

    /// Loads a transparent print to blend over a solid surface.
    pub fn load_decal(&mut self, path: impl AsRef<Path>) -> Result<TextureId, image::ImageError> {
        let id = self.load_texture(path)?;
        self.textures[id.0].layer = Layer::Print;
        Ok(id)
    }

    /// Creates a texture for one short line and returns its width divided by its height.
    /// Returns None without a font or visible glyphs. Reuse the result across frames.
    pub fn text_texture(&mut self, text: &str, color: [u8; 3]) -> Option<(TextureId, f32)> {
        let image = self.renderer.text_image(text, color)?;
        let aspect = image.width() as f32 / image.height() as f32;
        let mut texture = self.renderer.create_texture(text, image);
        texture.layer = Layer::Print;
        Some((self.keep(texture), aspect))
    }

    /// Loads a font (TTF or OTF) for labels. Labels use the first one unless they name another,
    /// and `text_texture` always does. A font must have one fixed weight: of a variable font
    /// only the default weight would be used.
    pub fn load_font(&mut self, path: impl AsRef<Path>) -> io::Result<FontId> {
        let bytes = std::fs::read(path)?;
        self.renderer.add_font(&bytes)
    }

    /// Plain white: an object with it shows just the color of its mesh.
    pub fn white(&self) -> TextureId {
        TextureId(0)
    }

    /// Builds a shape of the game's own from corners and triangles. Every three `indices` are
    /// the corners of one triangle, counter-clockwise seen from the side that shows; from
    /// behind it can't be seen. All places are in meters.
    ///
    /// # Panics
    /// Panics if there is no triangle, or if one doesn't have three existing corners.
    pub fn mesh(&mut self, label: &str, vertices: &[Vertex], indices: &[u16]) -> MeshId {
        let mesh = Mesh::new(self.renderer.device(), label, vertices, indices);
        self.add_mesh(mesh)
    }

    /// Builds a rounded disc resting on the table. Both dimensions are in meters.
    ///
    /// # Panics
    /// Panics if the radius or height is not positive and finite.
    pub fn rounded_disc(&mut self, label: &str, radius: f32, height: f32) -> MeshId {
        let mesh = Mesh::rounded_disc(self.renderer.device(), label, radius, height);
        self.add_mesh(mesh)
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

    /// Set the light over the table. Without it every image looks as it is.
    pub fn set_light(&mut self, light: Light) {
        self.renderer.set_light(light);
    }

    /// Says how the lamp mirrors in everything with this texture, for example in gold or wood.
    pub fn set_shine(&mut self, texture: TextureId, shine: Shine) {
        self.textures[texture.0].shine = shine;
        self.renderer.changed();
    }

    /// Where a point at the table appears on the screen, in the units of the labels
    /// (1920 x 1080, see label.rs). So a label can stand next to a card.
    pub fn screen_position(&self, point: Vec3) -> Vec2 {
        self.renderer.screen_position(point)
    }

    /// Returns the visible point at a world height in meters, given label coordinates.
    /// Returns None if the ray misses the horizontal plane within the camera range.
    pub fn point_at_height(&self, point: Vec2, height: f32) -> Option<Vec3> {
        self.renderer.point_at_height(point, height)
    }

    /// Creates an opaque, single-color texture from sRGB bytes. Reuse its ID across frames.
    pub fn solid_texture(&mut self, [r, g, b]: [u8; 3]) -> TextureId {
        let pixel = RgbaImage::from_pixel(1, 1, Rgba([r, g, b, 255]));
        let texture = self.renderer.create_texture("solid color", pixel);
        self.keep(texture)
    }

    /// Creates glass in a single color from sRGB bytes. `cover` says how much of the things behind it disappears:
    /// 0 is perfectly clear, 1 hides everything. Of several panes behind each other the farthest one belongs into `objects` first.
    pub fn glass_texture(&mut self, [r, g, b]: [u8; 3], cover: f32) -> TextureId {
        let alpha = (cover.clamp(0.0, 1.0) * 255.0).round() as u8;
        let pixel = RgbaImage::from_pixel(1, 1, Rgba([r, g, b, alpha]));
        let mut texture = self.renderer.create_texture("glass", pixel);
        texture.layer = Layer::Glass;
        self.keep(texture)
    }

    /// Keeps a finished texture and gives it its number.
    fn keep(&mut self, texture: Texture) -> TextureId {
        self.textures.push(texture);
        self.progress.step();
        TextureId(self.textures.len() - 1)
    }

    /// How wide a label is, its plate included, in the units of the labels.
    /// So several labels can stand in a row.
    pub fn label_width(&self, label: &Label) -> f32 {
        self.label_size(label).x
    }

    /// How wide and how high a label is, its plate included, in the units of the labels.
    /// So labels can stand in a column, too.
    pub fn label_size(&self, label: &Label) -> Vec2 {
        self.renderer
            .label_bounds(label)
            .map_or(Vec2::ZERO, |(_, size)| size)
    }

    /// The top left and the bottom right corner of the window, in the units of the labels: from
    /// (0, 0) to (1920, 1080) in a window of that shape, and farther out in any other. So
    /// labels can stand at the edges of every window.
    pub fn window_corners(&self) -> (Vec2, Vec2) {
        self.renderer.corners()
    }

    /// Where the mouse is, in the units of the labels; `None` while it is outside the window.
    /// Beside the 1920 x 1080 area (in a window of another shape) it can be below 0 or above
    /// the edge.
    pub fn mouse(&self) -> Option<Vec2> {
        self.mouse.map(|pixels| self.renderer.to_units(pixels))
    }

    /// The label at this point (in the units of the labels): its place in `labels`. The
    /// rectangle of its plate counts, also where the plate isn't drawn. Where labels lie on
    /// top of each other, the one on top wins (the last one in `labels`).
    pub fn label_at(&self, point: Vec2) -> Option<usize> {
        self.labels.iter().rposition(|label| {
            self.renderer
                .label_bounds(label)
                .is_some_and(|(corner, size)| {
                    let inside = point - corner;
                    inside.cmpge(Vec2::ZERO).all() && inside.cmplt(size).all()
                })
        })
    }

    /// The plate at this point (in the units of the labels): its place in `plates`. Where
    /// plates lie on top of each other, the one on top wins.
    pub fn plate_at(&self, point: Vec2) -> Option<usize> {
        self.plates.iter().rposition(|plate| plate.contains(point))
    }

    /// True while the player holds the left mouse button down, for example to drag a slider.
    /// `Game::clicked` tells when it starts.
    pub fn mouse_held(&self) -> bool {
        self.mouse_held
    }

    /// Plays a video with its sound: a WebM file with VP9 and Opus. It covers the table as big as it
    /// fits into the window, with black around it; plates, pictures and labels lie over it. Another
    /// video that still plays ends. All of the file is kept in memory, so it is meant for short ones.
    /// It starts with the next frame, also when the game opens it in `Game::start`.
    pub fn play_video(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        self.stop_video();
        self.video = Some(Video::play(path.as_ref())?);
        self.renderer.start_video();
        Ok(())
    }

    /// True while a video plays. At its end the table can be seen again by itself.
    pub fn video_plays(&self) -> bool {
        self.video.is_some()
    }

    /// Ends the video early, for example because the player doesn't want to see it.
    pub fn stop_video(&mut self) {
        if let Some(video) = self.video.take() {
            video.stop();
            self.renderer.end_video();
        }
    }

    /// How loud everything is, from 0 (silent) to 1. It is 1 until a game changes it.
    pub fn set_volume(&mut self, volume: f32) {
        self.speakers.set_volume(volume);
    }

    /// Changes the window: another size, fullscreen, or another resolution there.
    pub fn set_window(&mut self, mode: WindowMode) {
        self.window_mode = Some(mode);
    }

    /// How big the screen is that the window is on; `None` when the system doesn't tell.
    pub fn screen(&self) -> Option<Screen> {
        self.screen
    }

    /// VSync: with it every frame waits for the screen, so no picture is ever torn and there
    /// are never more frames than the screen can show. It is on until a game turns it off.
    pub fn set_vsync(&mut self, on: bool) {
        self.renderer.set_vsync(on);
    }

    /// The kinds of edge smoothing this graphics card can do, from the weakest to the strongest.
    /// `Smoothing::Off` is always there.
    pub fn smoothings(&self) -> &[Smoothing] {
        self.renderer.smoothings()
    }

    /// Smooths the edges of everything at the table; plates and texts on the screen always are.
    /// It is off until a game turns it on. A kind the graphics card can't do becomes the next
    /// weaker one.
    pub fn set_smoothing(&mut self, smoothing: Smoothing) {
        self.renderer.set_smoothing(smoothing);
    }

    /// How small DLSS draws the table before NVIDIA makes the picture big again. It only count for `Smoothing::DLSS`
    /// and is `DLSSQuality::Quality` until a game changes it.
    pub fn set_dlss_quality(&mut self, quality: DlssQuality) {
        self.renderer.set_dlss_quality(quality);
    }

    /// Limits the frames per second; `None` means no limit. With VSync the screen limits them
    /// as well, and the smaller number counts.
    pub fn set_frame_rate(&mut self, limit: Option<u32>) {
        self.frame_rate = limit;
    }

    /// The most frames per second the game wants.
    pub(crate) fn frame_rate(&self) -> Option<u32> {
        self.frame_rate
    }

    /// Closes the window after this frame; the program ends.
    pub fn close(&mut self) {
        self.closing = true;
    }

    /// True once the game called `close`.
    pub(crate) fn closing(&self) -> bool {
        self.closing
    }

    /// The mouse moved to this point in the window (in pixels), or left the window (`None`).
    pub(crate) fn set_mouse(&mut self, pixels: Option<Vec2>) {
        self.mouse = pixels;
    }

    /// The left mouse button went down or up.
    pub(crate) fn set_mouse_held(&mut self, held: bool) {
        self.mouse_held = held;
    }

    /// The window is on this screen.
    pub(crate) fn set_screen(&mut self, screen: Option<Screen>) {
        self.screen = screen;
    }

    /// The resolution of the 3D picture; `None` is the one of the window.
    pub(crate) fn set_resolution(&mut self, resolution: Option<(u32, u32)>) {
        self.renderer.set_resolution(resolution);
    }

    /// The window the game asked for since the last call.
    pub(crate) fn take_window_mode(&mut self) -> Option<WindowMode> {
        self.window_mode.take()
    }

    /// Lets time pass for the video.
    pub(crate) fn advance(&mut self, seconds: f32) {
        let Some(video) = &mut self.video else {
            return;
        };
        if let Some(frame) = video.update(seconds, &mut self.speakers) {
            self.renderer.show_video(&frame);
        }
        if video.is_over() {
            self.video = None;
            self.renderer.end_video();
        }
    }

    /// Follows a new window size.
    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
    }

    /// Draws one frame with all objects, plates, pictures and labels.
    pub(crate) fn render(&mut self) {
        // Behind a video nobody sees the table.
        let objects: &[Object] = match self.video {
            Some(_) => &[],
            None => &self.objects,
        };
        self.renderer.render(
            &self.meshes,
            &self.textures,
            objects,
            (&self.plates, &self.pictures, &self.labels),
            self.blackout,
        );
    }

    /// Keeps a mesh and returns its number.
    fn add_mesh(&mut self, mesh: Mesh) -> MeshId {
        self.meshes.push(mesh);
        MeshId(self.meshes.len() - 1)
    }
}
