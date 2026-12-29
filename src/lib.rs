//! Loadout Lab Engine: a small 3D engine for single-player card games.
//!
//! A game implements [`Game`] and starts with [`run`]. The engine opens the window, draws the
//! game's objects, plates, pictures and labels every frame and tells the game which keys were pressed
//! and where the player clicked.

mod camera;
#[cfg(feature = "dlss")]
mod dlss;
#[cfg(not(feature = "dlss"))]
#[path = "no_dlss.rs"]
mod dlss;
mod engine;
mod font;
mod input;
mod label;
mod light;
mod mesh;
mod motion;
mod object;
mod overlay;
mod pace;
mod picture;
mod plate;
mod renderer;
mod scene;
mod settings;
mod shadow;
mod smoothing;
mod taa;
mod texts;
mod texture;
mod window;

use std::sync::Arc;
use std::time::Instant;

use glam::Vec2;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

pub use engine::Engine;
pub use font::FontId;
pub use input::Key;
pub use label::{Anchor, Label};
pub use light::{Light, Shadow, Shine};
pub use mesh::{MeshId, Vertex};
pub use motion::{Move, Mover, Pose, ease_in_out};
pub use object::{Object, Thing};
pub use picture::Picture;
pub use plate::Plate;
pub use settings::{SettingValue, SettingsFile, system_language};
pub use smoothing::{DlssQuality, Smoothing};
pub use texts::{TextValue, Texts};
pub use texture::TextureId;
pub use window::{Screen, WindowMode};

use pace::Pace;

/// The math library of the engine (vectors and matrices). Games use it through the engine,
/// so both always use the same version.
pub use glam;

/// The longest time one frame may count, in seconds. After a pause (the window was hidden or
/// the computer slept) the game goes on from where it was instead of jumping ahead.
const LONGEST_FRAME: f32 = 0.1;

/// A game on the engine. The engine creates it once the window is open and tells it what
/// the player does.
pub trait Game {
    /// How the window opens. Called once, before there is an engine; a game with settings
    /// reads them here. Later `engine.set_window` changes it.
    fn window() -> WindowMode {
        WindowMode::default()
    }

    /// A number that only this game has, made up once and never changed. NVIDIA wants it for DLAA
    /// and DLSS; a game without one doesn't get them.
    fn id() -> Option<u128> {
        None
    }

    /// Creates the game: load images, build meshes, set the camera, fill `engine.objects`.
    fn start(engine: &mut Engine) -> Self;

    /// The player pressed a key (called once per press, not again while the key is held).
    fn key_pressed(&mut self, key: Key, engine: &mut Engine);

    /// The player clicked the left mouse button at `position`, in the units of the labels
    /// (see label.rs); `engine.label_at` tells which label is there. A game without the mouse
    /// leaves this out: then a click does nothing.
    fn clicked(&mut self, _position: Vec2, _engine: &mut Engine) {}

    /// Called before every frame. `seconds` is the time since the last frame (about 0.017 at
    /// 60 frames per second); a game adds it up to wait, and later to move things.
    fn update(&mut self, seconds: f32, engine: &mut Engine);
}

/// Opens the window with this title, starts the game and runs until the window is closed.
pub fn run<G: Game>(title: &str) {
    let event_loop = EventLoop::new().expect("could not create the event loop");
    let mut app = App::<G> {
        title: title.to_string(),
        window: None,
        engine: None,
        game: None,
        last_frame: Instant::now(),
        pace: Pace::new(Instant::now()),
        next_frame: None,
    };
    event_loop.run_app(&mut app).expect("the event loop failed");
}

/// The window as the game wants it to open.
fn attributes(title: &str, mode: WindowMode) -> WindowAttributes {
    let attributes = Window::default_attributes().with_title(title);
    match mode {
        WindowMode::Window { width, height } => {
            attributes.with_inner_size(LogicalSize::new(width, height))
        }
        WindowMode::Fullscreen { .. } => attributes.with_fullscreen(Some(window::fullscreen())),
    }
}

/// The state of the engine. It holds the window, the engine and the game once they exist.
struct App<G> {
    /// The window's title.
    title: String,
    /// The game window; `None` until winit tells us the app is ready.
    window: Option<Arc<Window>>,
    /// Draws into the window; created together with the window.
    engine: Option<Engine>,
    /// The game; created right after the engine.
    game: Option<G>,
    /// When the last frame was drawn, to know how much time has passed since.
    last_frame: Instant,
    /// Plans the frames when the game limits them.
    pace: Pace,
    /// When the next frame starts, while the engine waits for it.
    next_frame: Option<Instant>,
}

impl<G: Game> ApplicationHandler for App<G> {
    /// Called by winit when the app is ready to run. Creates the window, the engine and the
    /// game the first time.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let mode = G::window();
            let attributes = attributes(&self.title, mode);
            // Arc: the window is shared by the app and the renderer.
            let window = Arc::new(
                event_loop
                    .create_window(attributes)
                    .expect("could not create the window"),
            );
            let mut engine =
                Engine::new(window.clone(), event_loop.owned_display_handle(), G::id());
            engine.set_resolution(mode.resolution());
            engine.set_screen(window::screen(&window));
            self.game = Some(G::start(&mut engine));
            self.engine = Some(engine);
            // Loading took a while; the first frame starts counting now.
            self.last_frame = Instant::now();
            // Ask for the first frame; every frame then asks for the next one.
            window.request_redraw();
            self.window = Some(window);
        }
    }

    /// Called by winit whenever something happens to the window.
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let (Some(engine), Some(game)) = (&mut self.engine, &mut self.game) else {
            return;
        };
        match event {
            // The player clicked the X: stop the engine.
            WindowEvent::CloseRequested => event_loop.exit(),
            // The window got a new size: the renderer must follow.
            WindowEvent::Resized(size) => engine.resize(size.width, size.height),
            // Maybe the player moved the window to another screen. Some systems only know the
            // screen once the window is there, so coming to the front asks again, too.
            WindowEvent::Moved(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Focused(true) => {
                if let Some(window) = &self.window {
                    engine.set_screen(window::screen(window));
                }
            }
            // Another window came to the front: this one won't hear when the button goes up.
            WindowEvent::Focused(false) => engine.set_mouse_held(false),
            // A key went down: tell the game, but not the repeats while it is held.
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && !event.repeat
                    && let Some(key) = input::key_from(&event.logical_key)
                {
                    game.key_pressed(key, engine);
                }
            }
            // The mouse moved; the engine keeps it in pixels, so it stays right when the
            // window changes its size.
            WindowEvent::CursorMoved { position, .. } => {
                let pixels = Vec2::new(position.x as f32, position.y as f32);
                engine.set_mouse(Some(pixels));
            }
            WindowEvent::CursorLeft { .. } => engine.set_mouse(None),
            // A click with the left button: tell the game where.
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                engine.set_mouse_held(true);
                if let Some(position) = engine.mouse() {
                    game.clicked(position, engine);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => engine.set_mouse_held(false),
            // Time for a new frame: let the game move on, draw it, then ask for the next one
            // or plan it (the frame loop).
            WindowEvent::RedrawRequested => {
                let seconds = self.last_frame.elapsed().as_secs_f32().min(LONGEST_FRAME);
                self.last_frame = Instant::now();
                game.update(seconds, engine);
                engine.render();
                self.next_frame = self.pace.next(Instant::now(), engine.frame_rate());
                match (self.next_frame, &self.window) {
                    // Sleep until then; `about_to_wait` asks for the frame.
                    (Some(time), _) => event_loop.set_control_flow(ControlFlow::WaitUntil(time)),
                    (None, Some(window)) => window.request_redraw(),
                    (None, None) => {}
                }
            }
            // All other events are ignored for now.
            _ => {}
        }
        // The game asked for another window (see `Engine::set_window`).
        if let Some(mode) = engine.take_window_mode()
            && let Some(window) = &self.window
        {
            engine.set_resolution(mode.resolution());
            window::set_mode(window, mode);
        }
        // The game asked to stop (see `Engine::close`).
        if engine.closing() {
            event_loop.exit();
        }
    }

    /// Called by winit whenever all events are handled, also when the time of a planned frame
    /// has come: then it asks for that frame.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.next_frame.is_some_and(|time| time <= Instant::now()) {
            self.next_frame = None;
            event_loop.set_control_flow(ControlFlow::Wait);
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}
