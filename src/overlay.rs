//! The overlay: draws the plates, pictures and labels flat over the finished 3D picture.
//!
//! Every plate, picture and letter is a rectangle of two triangles. They are built again for
//! every frame, so a label can change at any time.

use std::io;

use bytemuck::{Pod, Zeroable};
use glam::Vec2;

use crate::font::{FontId, Fonts};
use crate::label::{Anchor, Label};
use crate::picture::Picture;
use crate::plate::{self, Plate};
use crate::texture::Texture;

/// The size of the screen labels are planned for (see label.rs).
const PLANNED_SIZE: Vec2 = Vec2::new(1920.0, 1080.0);

/// How round the corners of a plate are, as a part of the letter size.
const CORNER: f32 = 0.45;

/// How much more light a color needs to look twice as bright: 2 to the power of this. So a window
/// that gets brighter in even steps looks like that, too.
const EYE: f32 = 2.2;

/// Tells the shader that a rectangle shows a picture (see `OverlayVertex::plate`).
const PICTURE: [f32; 3] = [0.0, 0.0, -1.0];

/// How the planned 1920 x 1080 units fit into the window: as big as possible, in the middle.
#[derive(Debug, Clone, Copy)]
pub struct Area {
    /// The window's size in pixels.
    window: Vec2,
    /// Pixels per unit.
    scale: f32,
    /// Where the units' top left corner lies in the window, in pixels.
    offset: Vec2,
}

impl Area {
    /// The area for a window of the given size.
    pub fn new(width: u32, height: u32) -> Self {
        let window = Vec2::new(width as f32, height as f32);
        let scale = (window / PLANNED_SIZE).min_element();
        Self {
            window,
            scale,
            offset: (window - PLANNED_SIZE * scale) / 2.0,
        }
    }

    /// From units to pixels.
    pub(crate) fn to_pixels(self, units: Vec2) -> Vec2 {
        units * self.scale + self.offset
    }

    /// From pixels to units.
    pub fn to_units(self, pixels: Vec2) -> Vec2 {
        (pixels - self.offset) / self.scale
    }

    /// The top left and the bottom right corner of the window, in units.
    pub fn corners(self) -> (Vec2, Vec2) {
        (self.to_units(Vec2::ZERO), self.to_units(self.window))
    }

    /// The size of the letters in whole pixels, so they come out sharp.
    fn letter_pixels(self, size: f32) -> u32 {
        (size * self.scale).round().max(1.0) as u32
    }
}

/// One corner of a plate, a picture or a letter.
// repr(C) and Pod as in mesh.rs: the graphics card gets exactly these bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct OverlayVertex {
    /// Where the corner is on the screen: -1 to 1, y up (clip space).
    position: [f32; 2],
    /// Letter: the place in the atlas. Picture: the place in the image. Plate: how far the
    /// corner is from the middle, in pixels.
    uv: [f32; 2],
    /// Red, green, blue and how solid it is.
    color: [f32; 4],
    /// Plate: half its width, half its height and the radius of its corners, in pixels.
    /// Letter: all 0, and picture: `PICTURE`. That is how the shader tells them apart.
    plate: [f32; 3],
}

impl OverlayVertex {
    /// Where the shader finds each value (the `@location` numbers in overlay.wgsl).
    const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x3];

    /// Describes one corner to the pipeline.
    fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBUTES,
        }
    }
}

/// What lies flat over the 3D picture in one frame, from the bottom to the top.
pub struct Layers<'a> {
    /// Drawn first.
    pub plates: &'a [Plate],
    /// Drawn over the plates.
    pub pictures: &'a [Picture],
    /// Drawn over the pictures.
    pub labels: &'a [Label],
    /// How black the whole window is, over everything else: from 0 to 1.
    pub blackout: f32,
    /// All textures; the pictures name theirs.
    pub textures: &'a [Texture],
}

/// Everything needed to draw the labels.
pub struct Overlay {
    /// The fonts; without one nothing is drawn.
    fonts: Option<Fonts>,
    /// The recipe for drawing plates, pictures and letters.
    pipeline: wgpu::RenderPipeline,
    /// The corners of this frame's rectangles; replaced by a bigger buffer when they don't fit.
    vertex_buffer: wgpu::Buffer,
}

impl Overlay {
    /// Borrows the loaded fonts without changing the label atlas.
    pub(crate) fn fonts(&self) -> Option<&Fonts> {
        self.fonts.as_ref()
    }

    /// Prepares the pipeline; the labels appear once there is a font.
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        atlas_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            fonts: None,
            pipeline: create_pipeline(device, format, atlas_layout),
            // Room for 1000 rectangles; that is plenty for a screen full of text.
            vertex_buffer: create_vertex_buffer(device, 6 * 1000),
        }
    }

    /// Keeps the font of these bytes for labels. `create` makes the list of fonts for the
    /// first one.
    pub fn add_font(
        &mut self,
        bytes: &[u8],
        create: impl FnOnce(&[u8]) -> io::Result<Fonts>,
    ) -> io::Result<FontId> {
        match &mut self.fonts {
            Some(fonts) => fonts.add(bytes),
            None => {
                self.fonts = Some(create(bytes)?);
                Ok(FontId::default())
            }
        }
    }

    /// Where a label lies with its plate: its top left corner and its size, in units.
    /// `None` before a font is loaded.
    pub fn label_bounds(&self, label: &Label, area: Area) -> Option<(Vec2, Vec2)> {
        let fonts = self.fonts.as_ref()?;
        let size = label_size(fonts, label, area.letter_pixels(label.size));
        let corner = top_left(label, size, area);
        Some((area.to_units(corner), size / area.scale))
    }

    /// Draws the plates, then the pictures, the labels and the blackout over what is already in
    /// `view`.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        layers: Layers,
        area: Area,
    ) {
        let Some(fonts) = &mut self.fonts else {
            return;
        };
        let letters = build(fonts, queue, layers.labels, area).unwrap_or_else(|| {
            // The atlas was full: empty it and draw this frame's letters into it again.
            fonts.clear();
            build(fonts, queue, layers.labels, area).unwrap_or_default()
        });
        let mut vertices = Vec::new();
        for plate in layers.plates {
            push_plate(&mut vertices, area, plate);
        }
        let first_picture = vertices.len() as u32;
        for picture in layers.pictures {
            push_picture(&mut vertices, area, picture);
        }
        let first_letter = vertices.len() as u32;
        vertices.extend(letters);
        if layers.blackout > 0.0 {
            push_blackout(&mut vertices, area, layers.blackout);
        }
        if vertices.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&vertices);
        if bytes.len() as u64 > self.vertex_buffer.size() {
            self.vertex_buffer = create_vertex_buffer(device, vertices.len());
        }
        queue.write_buffer(&self.vertex_buffer, 0, bytes);

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("overlay"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Load: keep the 3D picture instead of clearing it.
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_bind_group(0, fonts.bind_group(), &[]);
        pass.draw(0..first_picture, 0..1);
        // Every picture has an image of its own: two triangles each.
        for (picture, first) in layers.pictures.iter().zip((first_picture..).step_by(6)) {
            let texture = &layers.textures[picture.texture.0];
            pass.set_bind_group(0, texture.bind_group(), &[]);
            pass.draw(first..first + 6, 0..1);
        }
        pass.set_bind_group(0, fonts.bind_group(), &[]);
        pass.draw(first_letter..vertices.len() as u32, 0..1);
    }
}

/// The size of a label with its plate, in pixels.
fn label_size(fonts: &Fonts, label: &Label, pixels: u32) -> Vec2 {
    let mut text = Vec2::ZERO;
    for line in label.text.split('\n') {
        text.x = text.x.max(fonts.line_width(label.font, line, pixels));
        text.y += fonts.line_height(label.font, pixels);
    }
    (text + 2.0 * Label::PADDING * pixels as f32).round()
}

/// A label's top left corner in pixels, for its size in pixels: the anchor decides how far
/// it moves to the left, and up and down it is always the middle.
fn top_left(label: &Label, size: Vec2, area: Area) -> Vec2 {
    let shift = match label.anchor {
        Anchor::Left => 0.0,
        Anchor::Center => 0.5,
        Anchor::Right => 1.0,
    };
    // Whole pixels, so the letters stay sharp.
    (area.to_pixels(label.position) - size * Vec2::new(shift, 0.5)).round()
}

/// Adds a black rectangle over the whole window.
fn push_blackout(vertices: &mut Vec<OverlayVertex>, area: Area, blackout: f32) {
    let light = (1.0 - blackout.clamp(0.0, 1.0)).powf(EYE);
    push_rectangle(
        vertices,
        area,
        Vec2::ZERO,
        area.window,
        (Vec2::ZERO, Vec2::ZERO),
        [[0.0, 0.0, 0.0, 1.0 - light]; 2],
        // A plate that is much bigger than the window, so its edges can't be seen.
        [area.window.x, area.window.y, 0.0],
    );
}

/// Adds the rectangle of one picture.
fn push_picture(vertices: &mut Vec<OverlayVertex>, area: Area, picture: &Picture) {
    let size = (picture.size * area.scale).round().max(Vec2::ONE);
    let corner = (area.to_pixels(picture.center) - size / 2.0).round();
    push_rectangle(
        vertices,
        area,
        corner,
        size,
        (Vec2::ZERO, Vec2::ONE),
        [picture.color; 2],
        PICTURE,
    );
}

/// Adds the rectangle of one plate, or its upper and its lower half when it has shades.
fn push_plate(vertices: &mut Vec<OverlayVertex>, area: Area, plate: &Plate) {
    // Whole pixels, so the edges stay sharp.
    let size = (plate.size * area.scale).round().max(Vec2::ONE);
    let corner = (area.to_pixels(plate.center) - size / 2.0).round();
    let half = size / 2.0;
    let radius = (plate::CORNER * area.scale).min(half.min_element());
    let shape = [half.x, half.y, radius];
    let mut slice = |from: f32, to: f32, colors| {
        push_rectangle(
            vertices,
            area,
            corner + Vec2::new(0.0, from),
            Vec2::new(size.x, to - from),
            (
                Vec2::new(-half.x, from - half.y),
                Vec2::new(half.x, to - half.y),
            ),
            colors,
            shape,
        );
    };
    match plate.shades {
        None => slice(0.0, size.y, [plate.color; 2]),
        Some([top, above, below, bottom]) => {
            let middle = half.y.round();
            slice(0.0, middle, [top, above]);
            slice(middle, size.y, [below, bottom]);
        }
    }
}

/// Builds the rectangles of all labels: first a label's plate, then its letters, so the text
/// lies on the plate. `None` when the atlas has no room for another letter.
fn build(
    fonts: &mut Fonts,
    queue: &wgpu::Queue,
    labels: &[Label],
    area: Area,
) -> Option<Vec<OverlayVertex>> {
    let mut vertices = Vec::new();
    for label in labels {
        let pixels = area.letter_pixels(label.size);
        let font = label.font;
        let size = label_size(fonts, label, pixels);
        let corner = top_left(label, size, area);

        if label.plate[3] > 0.0 {
            let half = size / 2.0;
            let radius = (CORNER * pixels as f32).min(half.min_element());
            let plate = [half.x, half.y, radius];
            push_rectangle(
                &mut vertices,
                area,
                corner,
                size,
                (-half, half),
                [label.plate; 2],
                plate,
            );
        }

        let mut baseline =
            corner.y + (Label::PADDING.y * pixels as f32).round() + fonts.baseline(font, pixels);
        for line in label.text.split('\n') {
            // Every line is centered on the plate.
            let mut pen = corner.x + (size.x - fonts.line_width(font, line, pixels)) / 2.0;
            for c in line.chars() {
                let glyph = fonts.glyph(queue, font, c, pixels)?;
                if glyph.size.x > 0.0 {
                    // Whole pixels, so the letters stay sharp.
                    let place = (Vec2::new(pen, baseline) + glyph.offset).round();
                    let uv = (glyph.uv_min, glyph.uv_max);
                    push_rectangle(
                        &mut vertices,
                        area,
                        place,
                        glyph.size,
                        uv,
                        [label.color; 2],
                        [0.0; 3],
                    );
                }
                pen += glyph.advance;
            }
            baseline += fonts.line_height(font, pixels);
        }
    }
    Some(vertices)
}

/// Adds one rectangle as two triangles. `corner` (top left) and `size` are pixels, `uv` goes
/// from the top left to the bottom right corner, `colors` from the upper to the lower edge.
fn push_rectangle(
    vertices: &mut Vec<OverlayVertex>,
    area: Area,
    corner: Vec2,
    size: Vec2,
    uv: (Vec2, Vec2),
    colors: [[f32; 4]; 2],
    plate: [f32; 3],
) {
    // `at` says which corner: (0, 0) is the top left one, (1, 1) the bottom right one.
    let vertex = |at: Vec2| {
        let pixel = corner + size * at;
        OverlayVertex {
            // From pixels (y down) to clip space (-1 to 1, y up).
            position: [
                pixel.x / area.window.x * 2.0 - 1.0,
                1.0 - pixel.y / area.window.y * 2.0,
            ],
            uv: (uv.0 + (uv.1 - uv.0) * at).to_array(),
            color: colors[at.y as usize],
            plate,
        }
    };
    let top_left = vertex(Vec2::ZERO);
    let top_right = vertex(Vec2::X);
    let bottom_left = vertex(Vec2::Y);
    let bottom_right = vertex(Vec2::ONE);
    vertices.extend([top_left, bottom_left, bottom_right]);
    vertices.extend([top_left, bottom_right, top_right]);
}

/// An empty buffer for this many corners.
fn create_vertex_buffer(device: &wgpu::Device, vertices: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("overlay vertices"),
        size: (vertices * std::mem::size_of::<OverlayVertex>()) as u64,
        // COPY_DST: it is filled again for every frame.
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Builds the render pipeline for the labels: no camera, no depth, but see-through colors.
fn create_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    atlas_layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/overlay.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("overlay layout"),
        bind_group_layouts: &[Some(atlas_layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("overlay"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(OverlayVertex::layout())],
        },
        primitive: wgpu::PrimitiveState::default(),
        // No depth: the labels always lie on top, in the order they are drawn.
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                // Blending: mixes the new color with the one already there, as much as alpha
                // says. 0 leaves the old color, 1 covers it, 0.5 is half and half.
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corners_are_those_of_the_window_in_any_shape() {
        for (window, top_left, bottom_right) in [
            ((1920, 1080), (0.0, 0.0), (1920.0, 1080.0)),
            ((2560, 1440), (0.0, 0.0), (1920.0, 1080.0)),
            // Wider than the plan: more room at both sides.
            ((2880, 1080), (-480.0, 0.0), (2400.0, 1080.0)),
            // Higher than the plan: more room above and below.
            ((960, 720), (0.0, -180.0), (1920.0, 1260.0)),
        ] {
            let corners = Area::new(window.0, window.1).corners();
            assert_eq!(corners, (top_left.into(), bottom_right.into()));
        }
    }

    #[test]
    fn the_blackout_covers_the_window_and_ends_completely_black() {
        let black = |blackout| {
            let mut vertices = Vec::new();
            push_blackout(&mut vertices, Area::new(3440, 1440), blackout);
            let corners = vertices.iter().map(|corner| corner.position);
            assert!(corners.flatten().all(|place| place.abs() == 1.0));
            vertices[0].color
        };
        assert_eq!(black(1.0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(black(5.0), black(1.0));
        // Half as bright for the eye is only about a fifth of the light.
        assert!((0.75..0.8).contains(&black(0.5)[3]));
    }

    #[test]
    fn a_plate_with_shades_has_two_halves_that_meet_in_the_middle() {
        let shades = [0.1, 0.2, 0.3, 0.4].map(|red| [red, 0.0, 0.0, 1.0]);
        let mut plate = Plate {
            center: Vec2::new(100.0, 100.0),
            size: Vec2::new(60.0, 41.0),
            color: [1.0; 4],
            shades: None,
        };
        let area = Area::new(1920, 1080);
        let mut flat = Vec::new();
        push_plate(&mut flat, area, &plate);
        plate.shades = Some(shades);
        let mut shaded = Vec::new();
        push_plate(&mut shaded, area, &plate);
        assert_eq!((flat.len(), shaded.len()), (6, 12));
        let height = |v: &OverlayVertex| v.uv[1];
        // The first triangle of a half is top left, bottom left, bottom right.
        assert_eq!(height(&shaded[0]), height(&flat[0]));
        assert_eq!(height(&shaded[1]), height(&shaded[6]));
        assert_eq!(height(&shaded[7]), height(&flat[1]));
        let reds = [0, 1, 6, 7].map(|index| shaded[index].color[0]);
        assert_eq!(reds, [0.1, 0.2, 0.3, 0.4]);
    }
}
