//! The font: turns letters into small pictures and keeps them on the graphics card.
//!
//! A font file holds only the outlines of the letters. `fontdue` fills an outline with pixels
//! (rasterizing). Each finished letter is copied once into one big texture, the atlas; from
//! then on, drawing the letter means drawing a small rectangle that shows its part of the atlas.

use std::collections::HashMap;
use std::io;

use glam::Vec2;

/// Width and height of the atlas in pixels.
const ATLAS_SIZE: u32 = 2048;

/// A loaded font: its place in the list of fonts. The default is the first one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct FontId(usize);

/// A letter in the atlas and where it belongs in a line of text. All numbers are pixels.
#[derive(Debug, Clone, Copy)]
pub struct Glyph {
    /// The letter's left top corner in the atlas (0 to 1, like every texture coordinate).
    pub uv_min: Vec2,
    /// The letter's right bottom corner in the atlas.
    pub uv_max: Vec2,
    /// From the pen (on the baseline, where the letters stand) to the picture's left top corner.
    pub offset: Vec2,
    /// The size of the picture; a space has size 0.
    pub size: Vec2,
    /// How far the pen moves on to the next letter.
    pub advance: f32,
}

/// The fonts of the labels and the atlas with the letters used so far.
pub struct Fonts {
    /// The outlines from each font file; a `FontId` is a place in this list. There is always
    /// at least one.
    outlines: Vec<fontdue::Font>,
    /// The atlas on the graphics card: one byte per pixel, how much of it the letter covers.
    atlas: wgpu::Texture,
    /// The atlas, plugged in the way the shader expects (`@group(0)` in overlay.wgsl).
    bind_group: wgpu::BindGroup,
    /// Every letter in the atlas, by font, character and size in pixels.
    glyphs: HashMap<(FontId, char, u32), Glyph>,
    /// Where the next letter goes: the letters fill the atlas row by row.
    next: (u32, u32),
    /// The height of the tallest letter in the current row.
    row_height: u32,
}

impl Fonts {
    /// Rasterizes one short line in the first font, with two transparent pixels around the ink.
    pub(crate) fn text_image(&self, text: &str, color: [u8; 3]) -> Option<image::RgbaImage> {
        let mut glyphs = Vec::new();
        let mut pen = 0.0_f32;

        for c in text.chars() {
            let (m, coverage) = self.outlines[0].rasterize(c, 96.0);
            let x = pen.round() as i32 + m.xmin;
            let y = -m.ymin - m.height as i32;
            pen += m.advance_width;
            if m.width > 0 && m.height > 0 {
                glyphs.push((x, y, m, coverage));
            }
        }

        let left = glyphs.iter().map(|g| g.0).min()?;
        let top = glyphs.iter().map(|g| g.1).min()?;
        let right = glyphs.iter().map(|g| g.0 + g.2.width as i32).max()?;
        let bottom = glyphs.iter().map(|g| g.1 + g.2.height as i32).max()?;

        let [r, g, b] = color;
        let mut image = image::RgbaImage::from_pixel(
            (right - left + 4) as u32,
            (bottom - top + 4) as u32,
            image::Rgba([r, g, b, 0]),
        );

        for (x, y, m, coverage) in glyphs {
            for (i, alpha) in coverage.into_iter().enumerate() {
                let col = (x - left + 2) as u32 + (i % m.width) as u32;
                let row = (y - top + 2) as u32 + (i / m.width) as u32;
                let pixel = image.get_pixel_mut(col, row);
                pixel[3] = pixel[3].max(alpha);
            }
        }
        Some(image)
    }

    /// Reads the first font file and creates the empty atlas.
    pub fn new(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        bytes: &[u8],
    ) -> io::Result<Self> {
        let outlines = vec![read(bytes)?];
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("font atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            // R8: one channel is enough, the color comes from the label.
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = atlas.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("font atlas"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Ok(Self {
            outlines,
            atlas,
            bind_group,
            glyphs: HashMap::new(),
            next: (0, 0),
            row_height: 0,
        })
    }

    /// Reads another font file.
    pub fn add(&mut self, bytes: &[u8]) -> io::Result<FontId> {
        self.outlines.push(read(bytes)?);
        Ok(FontId(self.outlines.len() - 1))
    }

    /// The atlas, ready to be set with `set_bind_group(0, ...)`.
    pub fn bind_group(&self) -> &wgpu::BindGroup {
        &self.bind_group
    }

    /// How wide one line of text is, in pixels.
    pub fn line_width(&self, font: FontId, line: &str, pixels: u32) -> f32 {
        let outlines = &self.outlines[font.0];
        line.chars()
            .map(|c| outlines.metrics(c, pixels as f32).advance_width)
            .sum()
    }

    /// From one line of text to the next, in pixels.
    pub fn line_height(&self, font: FontId, pixels: u32) -> f32 {
        let (ascent, descent) = self.ascent_and_descent(font, pixels);
        (ascent - descent).round()
    }

    /// From the top of a line down to its baseline, in pixels.
    pub fn baseline(&self, font: FontId, pixels: u32) -> f32 {
        self.ascent_and_descent(font, pixels).0.round()
    }

    /// How far the letters reach above and below the baseline (below is negative).
    fn ascent_and_descent(&self, font: FontId, pixels: u32) -> (f32, f32) {
        match self.outlines[font.0].horizontal_line_metrics(pixels as f32) {
            Some(metrics) => (metrics.ascent, metrics.descent),
            // A font without these numbers: a common guess.
            None => (0.8 * pixels as f32, -0.2 * pixels as f32),
        }
    }

    /// The letter `c` at this size. The first time it is drawn into the atlas, after that it
    /// is only looked up. `None` when the atlas is full (see `clear`).
    pub fn glyph(
        &mut self,
        queue: &wgpu::Queue,
        font: FontId,
        c: char,
        pixels: u32,
    ) -> Option<Glyph> {
        if let Some(glyph) = self.glyphs.get(&(font, c, pixels)) {
            return Some(*glyph);
        }
        let (metrics, coverage) = self.outlines[font.0].rasterize(c, pixels as f32);
        // One empty pixel all around, so neighbors in the atlas never shine through.
        let (width, height) = (metrics.width as u32 + 2, metrics.height as u32 + 2);
        let (x, y) = self.reserve(width, height)?;
        self.write(queue, x, y, &metrics, &coverage);

        let size = Vec2::new(metrics.width as f32, metrics.height as f32);
        let corner = Vec2::new(x as f32 + 1.0, y as f32 + 1.0);
        let glyph = Glyph {
            uv_min: corner / ATLAS_SIZE as f32,
            uv_max: (corner + size) / ATLAS_SIZE as f32,
            // fontdue counts up from the baseline to the bottom of the picture; the screen
            // counts down to its top.
            offset: Vec2::new(metrics.xmin as f32, -(metrics.ymin as f32 + size.y)),
            size,
            advance: metrics.advance_width,
        };
        self.glyphs.insert((font, c, pixels), glyph);
        Some(glyph)
    }

    /// Empties the atlas, for example after many changes of the window size.
    pub fn clear(&mut self) {
        self.glyphs.clear();
        self.next = (0, 0);
        self.row_height = 0;
    }

    /// Finds a free spot in the atlas: in the current row, or at the start of the next one.
    fn reserve(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if self.next.0 + width > ATLAS_SIZE {
            self.next = (0, self.next.1 + self.row_height);
            self.row_height = 0;
        }
        if width > ATLAS_SIZE || self.next.1 + height > ATLAS_SIZE {
            return None;
        }
        let spot = self.next;
        self.next.0 += width;
        self.row_height = self.row_height.max(height);
        Some(spot)
    }

    /// Copies a letter with its empty border into the atlas at (x, y).
    fn write(
        &self,
        queue: &wgpu::Queue,
        x: u32,
        y: u32,
        metrics: &fontdue::Metrics,
        coverage: &[u8],
    ) {
        let (width, height) = (metrics.width + 2, metrics.height + 2);
        let mut bordered = vec![0; width * height];
        for row in 0..metrics.height {
            let from = row * metrics.width;
            let to = (row + 1) * width + 1;
            bordered[to..to + metrics.width].copy_from_slice(&coverage[from..from + metrics.width]);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.atlas,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            &bordered,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width as u32),
                rows_per_image: Some(height as u32),
            },
            wgpu::Extent3d {
                width: width as u32,
                height: height as u32,
                depth_or_array_layers: 1,
            },
        );
    }
}

/// The outlines from the bytes of a font file.
fn read(bytes: &[u8]) -> io::Result<fontdue::Font> {
    fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}
