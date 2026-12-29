//! The window: in which mode it is, and how it changes while the game runs.

use std::sync::Arc;

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};
use winit::window::{Fullscreen, Window};

/// How the game is shown on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindowMode {
    /// A window. The size is the one of the picture inside it, without title bar and frame. It
    /// is counted in points: where the system makes everything bigger, for example 150 %, the
    /// window grows with it.
    Window { width: u32, height: u32 },
    /// The whole screen. The 3D picture is calculated in this resolution, in pixels, and
    /// stretched over the screen; texts stay sharp. `None`, or more than the screen has, means
    /// the resolution of the screen.
    Fullscreen { resolution: Option<(u32, u32)> },
}

impl WindowMode {
    /// The resolution of the 3D picture; `None` where it is the one of the window.
    pub(crate) fn resolution(self) -> Option<(u32, u32)> {
        match self {
            Self::Window { .. } => None,
            Self::Fullscreen { resolution } => resolution,
        }
    }
}

/// How big a screen is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// In pixels, as a resolution for fullscreen counts.
    pub pixels: (u32, u32),
    /// In points, as the size of a window counts (see `WindowMode::Window`).
    pub points: (u32, u32),
}

impl Default for WindowMode {
    /// A window that fits every screen.
    fn default() -> Self {
        Self::Window {
            width: 1280,
            height: 720,
        }
    }
}

/// Fullscreen as a window without a frame over the whole screen, so nothing flickers.
pub(crate) fn fullscreen() -> Fullscreen {
    Fullscreen::Borderless(None)
}

/// Changes the mode of an open window.
pub(crate) fn set_mode(window: &Window, mode: WindowMode) {
    let WindowMode::Window { width, height } = mode else {
        // Maybe only the resolution of the picture is new.
        if window.fullscreen().is_none() {
            window.set_fullscreen(Some(fullscreen()));
        }
        return;
    };
    window.set_fullscreen(None);
    // A maximized window would keep its size.
    window.set_maximized(false);
    // The new size arrives as a `Resized` event, like when the player drags the frame.
    let size = LogicalSize::new(width, height);
    let _ = window.request_inner_size(size);
    // In the middle of the screen, so a bigger window doesn't hang over its edge.
    if let Some(screen) = window.current_monitor() {
        let size = size.to_physical::<i32>(screen.scale_factor());
        let (corner, whole) = (screen.position(), screen.size().cast::<i32>());
        window.set_outer_position(PhysicalPosition::new(
            corner.x + (whole.width - size.width).max(0) / 2,
            corner.y + (whole.height - size.height).max(0) / 2,
        ));
    }
}

/// The window as the graphics card needs it. The card is opened in a thread, and on Windows winit
/// gives a window only to the thread it was made in, unless somebody asks for it like this.
pub(crate) struct Canvas(pub(crate) Arc<Window>);

impl HasWindowHandle for Canvas {
    #[cfg(windows)]
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        use winit::platform::windows::WindowExtWindows;
        // SAFETY: wgpu only draws into the window. Windows allows that from every thread.
        unsafe { self.0.window_handle_any_thread() }
    }

    #[cfg(not(windows))]
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl HasDisplayHandle for Canvas {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.0.display_handle()
    }
}

/// The screen the window is on.
pub(crate) fn screen(window: &Window) -> Option<Screen> {
    let screen = window.current_monitor()?;
    let pixels = screen.size();
    let points = pixels.to_logical::<u32>(screen.scale_factor());
    Some(Screen {
        pixels: pixels.into(),
        points: points.into(),
    })
}
