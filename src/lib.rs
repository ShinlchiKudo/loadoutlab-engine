//! Loadout Lab Engine: a small 3D engine for single-player card games.

mod camera;
mod mesh;
mod object;
mod renderer;

use std::sync::Arc;

use renderer::Renderer;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// The state of the engine. It holds the window and the renderer once they exist.
#[derive(Default)]
struct App {
    /// The game window; `None` until winit tells me the app is ready.
    window: Option<Arc<Window>>,
    /// Draws into the window; created together with the window.
    renderer: Option<Renderer>,
}

impl ApplicationHandler for App {
    /// Called by winit when the app is ready to run. Creates the window the first time.
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let attributes = Window::default_attributes()
                .with_title("Loadout Lab Engine")
                .with_inner_size(LogicalSize::new(1280.0, 720.0));
            // Arc: the window is shared by the app and the renderer.
            let window = Arc::new(
                event_loop
                    .create_window(attributes)
                    .expect("could not create the window"),
            );
            self.renderer = Some(Renderer::new(
                window.clone(),
                event_loop.owned_display_handle(),
            ));
            // Ask for the first frame; every frame then asks for the next one.
            window.request_redraw();
            self.window = Some(window);
        }
    }

    /// Called by winit whenever something happens to the window.
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            // The player clicked the X: stop the engine.
            WindowEvent::CloseRequested => event_loop.exit(),
            // The window got a new size: the renderer must follow.
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            // Time for a new frame: draw it, then ask for the next one (the frame loop).
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.render();
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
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
