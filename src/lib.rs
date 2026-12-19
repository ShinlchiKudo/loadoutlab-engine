//! Loadout Lab Engine: a small 3D engine for single-player card games.
//!
//! A game implements [`Game`] and starts with [`run`]. The engine opens the window, draws the
//! game's objects every frame and tells the game which keys were pressed.

mod camera;
mod engine;
mod input;
mod mesh;
mod object;
mod renderer;
mod texture;

use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

pub use engine::Engine;
pub use input::Key;
pub use mesh::MeshId;
pub use object::Object;
pub use texture::TextureId;

/// The math library of the engine (vectors and matrices). Games use it through the engine,
/// so both always use the same version.
pub use glam;

/// A game on the engine. The engine creates it once the window is open and tells it what
/// the player does.
pub trait Game {
    /// Creates the game: load images, build meshes, set the camera, fill `engine.objects`.
    fn start(engine: &mut Engine) -> Self;

    /// The player pressed a key (called once per press, not again while the key is held).
    fn key_pressed(&mut self, key: Key, engine: &mut Engine);
}

/// Opens the window with this title, starts the game and runs until the window is closed.
pub fn run<G: Game>(title: &str) {
    let event_loop = EventLoop::new().expect("could not create the event loop");
    let mut app = App::<G> {
        title: title.to_string(),
        window: None,
        engine: None,
        game: None,
    };
    event_loop.run_app(&mut app).expect("the event loop failed");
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
}

impl<G: Game> ApplicationHandler for App<G> {
    /// Called by winit when the app is ready to run. Creates the window, the engine and the
    /// game the first time.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attributes = Window::default_attributes()
                .with_title(self.title.as_str())
                .with_inner_size(LogicalSize::new(1280.0, 720.0));
            // Arc: the window is shared by the app and the renderer.
            let window = Arc::new(
                event_loop
                    .create_window(attributes)
                    .expect("could not create the window"),
            );
            let mut engine = Engine::new(window.clone(), event_loop.owned_display_handle());
            self.game = Some(G::start(&mut engine));
            self.engine = Some(engine);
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
            // A key went down: tell the game, but not the repeats while it is held.
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed
                    && !event.repeat
                    && let Some(key) = input::key_from(&event.logical_key)
                {
                    game.key_pressed(key, engine);
                }
            }
            // Time for a new frame: draw it, then ask for the next one (the frame loop).
            WindowEvent::RedrawRequested => {
                engine.render();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            // All other events are ignored for now.
            _ => {}
        }
    }
}
