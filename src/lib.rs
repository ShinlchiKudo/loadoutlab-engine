//! Loadout Lab Engine: a small 3D engine for single-player card games.
//!
//! A game implements [`Game`] and starts with [`run`]. The engine opens the window, draws the
//! game's objects, plates, pictures and labels every frame and tells the game which keys were pressed
//! and where the player clicked.

mod arm;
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
mod loading;
mod mesh;
mod motion;
mod object;
mod overlay;
mod pace;
mod picture;
mod plate;
mod projector;
mod renderer;
mod scene;
mod settings;
mod shadow;
mod smoothing;
mod sound;
mod taa;
mod texts;
mod texture;
mod video;
mod webm;
mod window;

use std::panic;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use glam::Vec2;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle};
use winit::window::{Window, WindowAttributes, WindowId};

pub use arm::bend_arm;
pub use engine::Engine;
pub use font::FontId;
pub use input::Key;
pub use label::{Anchor, Label};
pub use light::{Light, Shadow, Shine};
pub use loading::{Bar, LoadingScreen};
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

use loading::{Progress, Splash};
use pace::Pace;

/// The math library of the engine (vectors and matrices). Games use it through the engine,
/// so both always use the same version.
pub use glam;

/// The longest time one frame may count, in seconds. After a pause (the window was hidden or
/// the computer slept) the game goes on from where it was instead of jumping ahead.
const LONGEST_FRAME: f32 = 0.1;

/// How long the bar of the loading screen waits until it moves on: about 60 times per second.
const LOADING_PAUSE: Duration = Duration::from_millis(16);

/// A game on the engine. The engine creates it once the graphics card is open and tells it what
/// the player does. It is created in a thread, so everything in it has to be `Send`.
pub trait Game: Send + Sized + 'static {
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

    /// A small window that is shown while the game loads. Without one the player sees nothing until
    /// the first frame is ready.
    fn loading_screen() -> Option<LoadingScreen> {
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
        loading: None,
        splash: None,
        closed: false,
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

/// Starts a thread that opens the graphics card for the window and then starts the game.
fn load<G: Game>(
    window: Arc<Window>,
    display: OwnedDisplayHandle,
    mode: WindowMode,
    progress: Progress,
) -> JoinHandle<(Engine, G)> {
    thread::spawn(move || {
        let screen = window::screen(&window);
        let mut engine = Engine::new(window, display, G::id(), progress);
        engine.set_resolution(mode.resolution());
        engine.set_screen(screen);
        let game = G::start(&mut engine);
        (engine, game)
    })
}

/// The state of the engine. It holds the window, the engine and the game once they exist.
struct App<G> {
    /// The window's title.
    title: String,
    /// The game window; `None` until winit tells us the app is ready.
    window: Option<Arc<Window>>,
    /// The thread that opens the graphics card and starts the game, until it is done.
    loading: Option<JoinHandle<(Engine, G)>>,
    /// The loading screen, until the game is there.
    splash: Option<Splash>,
    /// True when the player closed the loading screen.
    closed: bool,
    /// Draws into the window; `None` while the game loads.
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

impl<G: Game> App<G> {
    /// The game is loaded: draws the first frame, and then the big window takes over from the
    /// loading screen.
    fn begin(&mut self, event_loop: &ActiveEventLoop, loading: JoinHandle<(Engine, G)>) {
        // A crash in the thread has been reported there. It ends the program here, too.
        let loaded = loading.join();
        let (mut engine, game) = loaded.unwrap_or_else(|crash| panic::resume_unwind(crash));
        if self.closed {
            event_loop.exit();
            return;
        }
        let Some(window) = self.window.clone() else {
            return;
        };
        if let Some(splash) = &mut self.splash {
            splash.finish();
        }
        // Nobody listened to the window while the game was loading.
        let size = window.inner_size();
        engine.resize(size.width, size.height);
        engine.set_screen(window::screen(&window));
        self.engine = Some(engine);
        self.game = Some(game);
        event_loop.set_control_flow(ControlFlow::Wait);
        // Loading took a while; the first frame starts counting now.
        self.last_frame = Instant::now();
        // The window was hidden until now, because Windows shows an empty one in white.
        self.frame(event_loop);
        window.set_visible(true);
        window.focus_window();
        self.splash = None;
        window.request_redraw();
    }

    /// One frame: lets the game move on, draws it, and then asks for the next frame or plans it
    /// (the frame loop).
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(engine), Some(game)) = (&mut self.engine, &mut self.game) else {
            return;
        };
        let seconds = self.last_frame.elapsed().as_secs_f32().min(LONGEST_FRAME);
        self.last_frame = Instant::now();
        engine.advance(seconds);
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

    /// Something happened to the loading screen.
    fn splash_event(&mut self, event: WindowEvent) {
        match event {
            // The player doesn't want to play after all. The thread can't be stopped halfway, so
            // the program ends as soon as it is done.
            WindowEvent::CloseRequested => {
                self.closed = true;
                self.splash = None;
            }
            // It came out from behind another window, or it got another size.
            WindowEvent::RedrawRequested | WindowEvent::Resized(_) => {
                if let Some(splash) = &mut self.splash {
                    splash.draw();
                }
            }
            _ => {}
        }
    }
}

impl<G: Game> ApplicationHandler for App<G> {
    /// Called by winit when the app is ready to run. Creates the window the first time and starts to
    /// load the game.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let mode = G::window();
        // Nobody sees the window until the first frame is drawn (see `begin`).
        let attributes = attributes(&self.title, mode).with_visible(false);
        // Arc: the window is shared by the app and the renderer.
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("could not create the window"),
        );
        let progress = Progress::default();
        let display = event_loop.owned_display_handle();
        self.loading = Some(load(window.clone(), display, mode, progress.clone()));
        self.splash = G::loading_screen().and_then(|screen| {
            let attributes = Window::default_attributes().with_title(&self.title);
            let monitor = window.current_monitor();
            let monitor = monitor.or_else(|| event_loop.available_monitors().next());
            Splash::open(event_loop, attributes, monitor, screen, progress)
        });
        self.window = Some(window);
    }

    /// Called by winit whenever something happens to the window.
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.splash.as_ref().is_some_and(|splash| splash.has(id)) {
            self.splash_event(event);
            return;
        }
        if matches!(event, WindowEvent::RedrawRequested) {
            self.frame(event_loop);
        }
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
        // While the game loads, only the bar moves.
        if let Some(loading) = self.loading.take_if(|loading| loading.is_finished()) {
            self.begin(event_loop, loading);
        } else if self.loading.is_some() {
            if let Some(splash) = &mut self.splash {
                splash.update();
            }
            let next = Instant::now() + LOADING_PAUSE;
            event_loop.set_control_flow(ControlFlow::WaitUntil(next));
        }
        if self.next_frame.is_some_and(|time| time <= Instant::now()) {
            self.next_frame = None;
            event_loop.set_control_flow(ControlFlow::Wait);
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}
