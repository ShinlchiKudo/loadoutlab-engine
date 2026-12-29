//! The loading screen: a small window with a picture and a bar, until the game is ready.
//!
//! Loading happens in a thread, so the bar never stands still. The graphics card can't draw this
//! window, because opening the card is a big part of the work. So the processor does it, and the
//! library softbuffer puts the finished pixels into the window.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use glam::Vec2;
use image::RgbaImage;
use image::imageops::{self, FilterType};
use softbuffer::{Context, Surface};
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::{ActiveEventLoop, OwnedDisplayHandle};
use winit::monitor::MonitorHandle;
use winit::window::{Window, WindowAttributes, WindowId};

/// The size of the window in points.
const SIZE: Vec2 = Vec2::new(1280.0, 720.0);

/// The biggest part of the screen it takes, in both directions. It is meant to be a small window.
const PART_OF_SCREEN: f32 = 0.7;

/// The picture has this many units in both directions, in whatever size it is shown.
const UNITS: Vec2 = Vec2::new(1920.0, 1080.0);

/// About how long opening the graphics card takes, in seconds. Nobody tells how far it is, so the
/// bar has to guess. NVIDIA's network makes it much longer.
const CARD_TIME: f32 = if cfg!(feature = "dlss") { 2.7 } else { 0.4 };

/// About how long a texture takes, in seconds.
const TEXTURE_TIME: f32 = 0.006;

/// How fast the bar follows what is done: it goes this many times the way in a second.
const GLIDE: f32 = 12.0;

/// A small window without a frame that a game shows while it loads (see `Game::loading_screen`).
#[derive(Debug, Clone)]
pub struct LoadingScreen {
    pub picture: PathBuf,               // An image file (PNG) in the shape 16:9.
    pub bar: Bar,
    pub textures: u32,                  // How many textures `Game::start` makes. The bar counts them.
}

/// The bar on the picture. All lengths are in units, and the picture is 1920 x 1080 units big. The
/// colors are red, green and blue as in a paint program.
#[derive(Debug, Clone, Copy)]
pub struct Bar {
    pub center: Vec2,
    pub size: Vec2,                     // With the rim.
    pub rim: f32,                       // How thick the rim is.
    pub rim_color: [u8; 3],
    pub empty: [u8; 3],                 // The part that is still missing.
    pub full: [[u8; 3]; 2],             // The part that is done: its color at the top and the bottom.
}

/// How much is done: first the graphics card, then every texture. The thread that loads counts,
/// and the window reads it.
#[derive(Clone, Default)]
pub(crate) struct Progress(Arc<AtomicU32>);

impl Progress {
    /// Something is done.
    pub(crate) fn step(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    /// How much of the bar is full after this many seconds, from 0 to 1.
    fn part(&self, textures: u32, seconds: f32) -> f32 {
        let textures = textures as f32;
        let card = CARD_TIME / (CARD_TIME + textures * TEXTURE_TIME);
        match self.0.load(Ordering::Relaxed) {
            0 => card * guess(seconds / CARD_TIME),
            steps => {
                let made = (steps - 1) as f32 / textures.max(1.0);
                card + (1.0 - card) * made.min(1.0)
            }
        }
    }
}

/// How far something probably is after this part of its usual time. When it takes longer, the bar
/// gets slower and slower, but it never stands still and never says that it is done.
fn guess(time: f32) -> f32 {
    const EVEN: f32 = 0.8;
    if time < EVEN {
        return time;
    }
    let rest = 1.0 - EVEN;
    EVEN + rest * (1.0 - (-(time - EVEN) / rest).exp())
}

/// The window with the loading screen.
pub(crate) struct Splash {
    window: Arc<Window>,
    surface: Surface<OwnedDisplayHandle, Arc<Window>>,
    screen: LoadingScreen,
    original: RgbaImage,                // The picture as it is in the file.
    picture: Pixels,                    // The same as big as the window, without the bar.
    progress: Progress,
    start: Instant,
    last: Instant,                      // When the bar moved the last time.
    part: f32,                          // How much of the bar is full.
}

impl Splash {
    /// Opens the window in the middle of the screen. `None` if that doesn't work; then the game
    /// loads without it.
    pub(crate) fn open(
        event_loop: &ActiveEventLoop,
        attributes: WindowAttributes,
        monitor: Option<MonitorHandle>,
        screen: LoadingScreen,
        progress: Progress,
    ) -> Option<Self> {
        let start = Instant::now();
        let original = match image::open(&screen.picture) {
            Ok(picture) => picture.to_rgba8(),
            Err(error) => {
                eprintln!("could not load {}: {error}", screen.picture.display());
                return None;
            }
        };
        let (corner, size) = match monitor {
            Some(monitor) => {
                let scale = monitor.scale_factor() as f32;
                place(monitor.position(), monitor.size(), scale)
            }
            None => (PhysicalPosition::default(), pixels(SIZE)),
        };
        let attributes = attributes
            .with_decorations(false)
            .with_resizable(false)
            .with_inner_size(size)
            .with_position(corner)
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(attributes).ok()?);
        let context = Context::new(event_loop.owned_display_handle()).ok()?;
        let surface = Surface::new(&context, window.clone()).ok()?;
        let mut splash = Self {
            surface,
            picture: Pixels::new(&original, window.inner_size()),
            original,
            window,
            screen,
            progress,
            start,
            last: start,
            part: 0.0,
        };
        // Windows forgets what was drawn into a hidden window. So it is shown first, and the picture
        // follows at once.
        splash.window.set_visible(true);
        splash.draw();
        Some(splash)
    }

    /// True for the events of this window.
    pub(crate) fn has(&self, id: WindowId) -> bool {
        self.window.id() == id
    }

    /// Moves the bar on and draws it.
    pub(crate) fn update(&mut self) {
        let seconds = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        let time = self.start.elapsed().as_secs_f32();
        let part = self.progress.part(self.screen.textures, time);
        self.part += (part - self.part).max(0.0) * (seconds * GLIDE).min(1.0);
        self.draw();
    }

    /// Everything is loaded: fills the bar.
    pub(crate) fn finish(&mut self) {
        self.part = 1.0;
        self.draw();
    }

    /// Draws the picture with the bar.
    pub(crate) fn draw(&mut self) {
        let size = self.window.inner_size();
        let (Ok(width), Ok(height)) = (size.width.try_into(), size.height.try_into()) else {
            return;
        };
        if self.picture.size != size {
            self.picture = Pixels::new(&self.original, size);
        }
        // An error here only means that this frame is missing.
        if self.surface.resize(width, height).is_err() {
            return;
        }
        let Ok(mut buffer) = self.surface.buffer_mut() else {
            return;
        };
        buffer.copy_from_slice(&self.picture.colors);
        draw_bar(&mut buffer, size, &self.screen.bar, self.part);
        self.window.pre_present_notify();
        let _ = buffer.present();
    }
}

/// An image as softbuffer wants it: one number per pixel, and in it 8 bits each for red, green and
/// blue.
struct Pixels {
    size: PhysicalSize<u32>,
    colors: Vec<u32>,
}

impl Pixels {
    /// The image in this size.
    fn new(image: &RgbaImage, size: PhysicalSize<u32>) -> Self {
        let (width, height) = (size.width.max(1), size.height.max(1));
        let image = imageops::resize(image, width, height, FilterType::CatmullRom);
        let color = |pixel: &image::Rgba<u8>| {
            let [red, green, blue, _] = pixel.0;
            u32::from_be_bytes([0, red, green, blue])
        };
        Self {
            size,
            colors: image.pixels().map(color).collect(),
        }
    }
}

/// Where the window lies and how big it is, both in pixels: in the middle of a screen with this
/// corner, this size and this scale (1.5 where the system makes everything bigger by half).
fn place(
    corner: PhysicalPosition<i32>,
    screen: PhysicalSize<u32>,
    scale: f32,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let whole = Vec2::new(screen.width as f32, screen.height as f32);
    let scale = scale.min((whole * PART_OF_SCREEN / SIZE).min_element());
    let size = SIZE * scale;
    let free = (whole - size) / 2.0;
    let corner = PhysicalPosition::new(corner.x + free.x as i32, corner.y + free.y as i32);
    (corner, pixels(size))
}

/// This size in whole pixels.
fn pixels(size: Vec2) -> PhysicalSize<u32> {
    let size = size.round().max(Vec2::ONE);
    PhysicalSize::new(size.x as u32, size.y as u32)
}

/// Draws the bar over a picture of this size; `part` of it is full.
fn draw_bar(colors: &mut [u32], size: PhysicalSize<u32>, bar: &Bar, part: f32) {
    let window = Vec2::new(size.width as f32, size.height as f32);
    let scale = window / UNITS;
    // One scale for both directions, so its ends stay round in every window.
    let (center, zoom) = (bar.center * scale, scale.min_element());
    let whole = Pill::new(center, bar.size * zoom);
    let inside = Pill::new(center, (bar.size - 2.0 * bar.rim) * zoom);
    // The full part has a round end, too. At the beginning it comes out of the left end.
    let length = 2.0 * inside.half.x;
    let end = inside.center.x - inside.half.x + length * part.clamp(0.0, 1.0);
    let long = (length * part).max(2.0 * inside.half.y);
    let full = Pill::new(
        Vec2::new(end - long / 2.0, center.y),
        Vec2::new(long, 2.0 * inside.half.y),
    );

    let first = (whole.center - whole.half)
        .floor()
        .max(Vec2::ZERO)
        .as_uvec2();
    let last = (whole.center + whole.half).ceil().min(window).as_uvec2();
    for y in first.y..last.y {
        let row = (y * size.width) as usize;
        // From 0 at the top of the full part to 1 at its bottom.
        let depth = (y as f32 + 0.5 - center.y) / (2.0 * inside.half.y) + 0.5;
        let [top, bottom] = bar.full;
        let gold = [0, 1, 2].map(|i| {
            let (top, bottom) = (f32::from(top[i]), f32::from(bottom[i]));
            (top + (bottom - top) * depth.clamp(0.0, 1.0)).round() as u8
        });
        for x in first.x..last.x {
            let place = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let color = &mut colors[row + x as usize];
            *color = mix(*color, bar.rim_color, whole.covers(place));
            let covered = inside.covers(place);
            *color = mix(*color, bar.empty, covered);
            *color = mix(*color, gold, full.covers(place).min(covered));
        }
    }
}

/// A long shape with round ends.
struct Pill {
    center: Vec2,
    half: Vec2,                         // Half its size.
}

impl Pill {
    fn new(center: Vec2, size: Vec2) -> Self {
        let half = size / 2.0;
        Self { center, half }
    }

    /// How much of the pixel around this place it covers: 0 is nothing, 1 is all of it. The pixels
    /// along the edge get a part of the color, so it looks smooth.
    fn covers(&self, place: Vec2) -> f32 {
        // The middle line from the center of one round end to the center of the other.
        let line = (self.half.x - self.half.y).max(0.0);
        let along = ((place.x - self.center.x).abs() - line).max(0.0);
        let distance = Vec2::new(along, place.y - self.center.y).length();
        (self.half.y - distance + 0.5).clamp(0.0, 1.0)
    }
}

/// Puts this much of a color over another one.
fn mix(below: u32, above: [u8; 3], part: f32) -> u32 {
    let [_, red, green, blue] = below.to_be_bytes();
    let mix = |below: u8, above: u8| {
        let (below, above) = (f32::from(below), f32::from(above));
        (below + (above - below) * part).round() as u8
    };
    let [r, g, b] = above;
    u32::from_be_bytes([0, mix(red, r), mix(green, g), mix(blue, b)])
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: Bar = Bar {
        center: Vec2::new(960.0, 540.0),
        size: Vec2::new(1000.0, 40.0),
        rim: 4.0,
        rim_color: [9, 9, 9],
        empty: [1, 1, 1],
        full: [[200, 200, 200]; 2],
    };

    #[test]
    fn the_bar_only_goes_forward_and_is_full_at_the_end() {
        let progress = Progress::default();
        let mut last = 0.0;
        let mut now = |progress: &Progress, seconds| {
            let part = progress.part(70, seconds);
            assert!(part >= last && part <= 1.0, "{part} after {last}");
            last = part;
            part
        };
        // The card takes ten times as long as usual.
        for tenth in 0..100 {
            now(&progress, tenth as f32 * CARD_TIME / 10.0);
        }
        progress.step();
        let card = now(&progress, 0.0);
        assert!(card > 0.2 && card < 0.9, "{card}");
        for _ in 0..70 {
            progress.step();
            now(&progress, 0.0);
        }
        assert_eq!(now(&progress, 0.0), 1.0);
        // More textures than the game said, or a game without any.
        progress.step();
        assert_eq!(progress.part(70, 0.0), 1.0);
        assert_eq!(progress.part(0, 0.0), 1.0);
    }

    #[test]
    fn the_guess_has_no_jump_and_never_reaches_the_end() {
        for step in 0..500 {
            let (now, next) = (guess(step as f32 / 100.0), guess((step + 1) as f32 / 100.0));
            assert!(next >= now && next - now < 0.011 && next <= 1.0);
        }
        assert!(guess(1.5) < 1.0);
    }

    #[test]
    fn the_window_is_small_and_in_the_middle_of_every_screen() {
        let place = |x, y, width, height, scale| {
            let (corner, size) = place(
                PhysicalPosition::new(x, y),
                PhysicalSize::new(width, height),
                scale,
            );
            (corner.x, corner.y, size.width, size.height)
        };
        assert_eq!(place(0, 0, 2560, 1440, 1.0), (640, 360, 1280, 720));
        // The second screen, to the left of the first one.
        assert_eq!(place(-1920, 0, 1920, 1080, 1.0), (-1600, 180, 1280, 720));
        // 1280 x 720 points would be the whole screen here.
        assert_eq!(place(0, 0, 1920, 1080, 1.5), (288, 162, 1344, 756));
        assert_eq!(place(0, 0, 3840, 2160, 1.5), (960, 540, 1920, 1080));
    }

    #[test]
    fn the_bar_fills_up_from_the_left() {
        let size = PhysicalSize::new(1920, 1080);
        let row = |part| {
            let mut colors = vec![0; 1920 * 1080];
            draw_bar(&mut colors, size, &BAR, part);
            colors[540 * 1920..541 * 1920].to_vec()
        };
        let gold = u32::from_be_bytes([0, 200, 200, 200]);
        let count = |part| row(part).iter().filter(|&&color| color == gold).count();
        assert_eq!(count(0.0), 0);
        assert!((490..=497).contains(&count(0.5)), "{}", count(0.5));
        assert!((985..=992).contains(&count(1.0)), "{}", count(1.0));
        // Outside of the bar the picture stays as it is.
        let row = row(1.0);
        assert_eq!((row[455], row[1465]), (0, 0));
    }

    #[test]
    fn a_bar_beyond_the_edge_of_a_tiny_window_is_fine() {
        for (width, height) in [(1, 1), (3, 200), (200, 3)] {
            let mut colors = vec![0; (width * height) as usize];
            let bar = Bar {
                center: Vec2::new(1900.0, 1075.0),
                ..BAR
            };
            draw_bar(&mut colors, PhysicalSize::new(width, height), &bar, 0.7);
        }
    }

    #[test]
    fn colors_keep_their_order() {
        let image = RgbaImage::from_pixel(4, 4, image::Rgba([0x11, 0x22, 0x33, 0xff]));
        let pixels = Pixels::new(&image, PhysicalSize::new(2, 2));
        assert_eq!(pixels.colors, [0x0011_2233; 4]);
        assert_eq!(mix(0x0011_2233, [0x44, 0x55, 0x66], 1.0), 0x0044_5566);
        assert_eq!(mix(0x0011_2233, [0x44, 0x55, 0x66], 0.0), 0x0011_2233);
    }
}
