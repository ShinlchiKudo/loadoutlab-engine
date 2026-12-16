//! Loadout Lab Engine: a small 3D engine for single-player card games.

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// The state of the engine. It holds the window once it is open.
#[derive(Default)]
struct App {
    /// The game window; `None` until winit tells me the app is ready.
    window: Option<Window>,
}

impl ApplicationHandler for App {
    /// Called by winit when the app is ready to run. Creates the window the first time.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attributes = Window::default_attributes()
                .with_title("Loadout Lab Engine")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));
            let window = event_loop
                .create_window(attributes)
                .expect("could not create the window");
            self.window = Some(window);
        }
    }

    /// Called by winit whenever something happens to the window.
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            // The player clicked the X: stop the engine.
            WindowEvent::CloseRequested => event_loop.exit(),
            // The window wants a new picture; drawing comes in step 2.
            WindowEvent::RedrawRequested => {}
            // All other events are ignored for now.
            _ => {}
        }
    }
}

/// Opens the window and runs the engine until the window is closed.
pub fn run() {
    let event_loop = EventLoop::new().expect("could not create the event loop");
    let mut app = App::default();
    event_loop.run_app(&mut app).expect("the event loop failed");
}
