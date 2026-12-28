//! The main window's sizes and size limits. The window takes them from what it shows, never
//! from its content's measured sizes.

use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{
    bounds, point, px, size, App, Entity, Pixels, Point, Size, Task, Window, WindowBounds,
    WindowHandle, WindowOptions,
};

use crate::{
    window_frame::{self, Display},
    LibraryBootstrapHost, RootView, WindowPlacementError,
};

/// The main window's sizes while a library is open.
pub struct MainWindow;

impl MainWindow {
    pub const MIN_SIZE: Size<Pixels> = size(px(900.), px(600.));
    /// The size a library opens at on a display with room for it.
    pub const DEFAULT_SIZE: Size<Pixels> = size(px(1350.), px(850.));

    /// The size a library opens at on a display whose usable area is `area`: the default size,
    /// cut down to fit in the area, and never under the minimum size.
    pub fn size_fitting(area: Size<Pixels>) -> Size<Pixels> {
        Self::DEFAULT_SIZE.min(&area).max(&Self::MIN_SIZE)
    }
}

/// The setup screens' size.
pub struct WelcomeWindow;

impl WelcomeWindow {
    pub const SIZE: Size<Pixels> = size(px(690.), px(600.));
}

/// The main window's size limits for what it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MainWindowLimits {
    /// The library: never under [`MainWindow::MIN_SIZE`], and as large as the person makes it.
    Library,
    /// A setup screen, fixed at its size.
    Fixed(Size<Pixels>),
}

impl MainWindowLimits {
    fn min_size(self) -> Size<Pixels> {
        match self {
            Self::Library => MainWindow::MIN_SIZE,
            Self::Fixed(size) => size,
        }
    }

    fn max_size(self) -> Option<Size<Pixels>> {
        match self {
            Self::Library => None,
            Self::Fixed(size) => Some(size),
        }
    }

    /// Gives `window` these limits, and sizes its content into them where its size falls
    /// outside them. The platforms that let an app place a window keep its top left corner.
    pub fn apply(self, window: &mut Window, cx: &App) {
        // A full screen or maximized window has the display's size, whatever its limits.
        if matches!(self, Self::Fixed(_)) {
            if window.is_fullscreen() {
                window.toggle_fullscreen();
            } else if window.is_maximized() {
                window_frame::set_maximized(window, false, cx);
            }
        }
        window.set_size_limits(self.min_size(), self.max_size());
        let shown = window.viewport_size();
        let mut fitted = shown.max(&self.min_size());
        if let Some(max) = self.max_size() {
            fitted = fitted.min(&max);
        }
        if fitted != shown {
            window.resize(fitted);
        }
    }
}

/// The size a library opens at on a display, or without one, as on a Wayland desktop that
/// names none.
fn opening_size(display: Option<&Display>) -> Size<Pixels> {
    display
        .map_or(MainWindow::DEFAULT_SIZE, |display| MainWindow::size_fitting(display.usable.size))
}

/// Gives `window`, which shows a setup screen as a library opens, the library's limits and
/// the size a library opens at on its display. Where the desktop's displays can't be read, the
/// window takes the limits and keeps its size within them.
pub(crate) fn open_library_size(window: &mut Window, cx: &App) -> Result<(), WindowPlacementError> {
    match window_frame::usable_display(Some(window), cx) {
        Ok(display) => {
            window.set_size_limits(MainWindow::MIN_SIZE, None);
            window.resize(opening_size(display.as_ref()));
            Ok(())
        }
        Err(error) => {
            MainWindowLimits::Library.apply(window, cx);
            Err(error)
        }
    }
}

/// The options the main window opens with: the size a library opens at, in the middle of the
/// primary display. Where the desktop's displays can't be read, the window opens at its default
/// size, and the failure comes with the options.
fn options(cx: &App) -> (WindowOptions, Option<WindowPlacementError>) {
    let mut options = window_frame::primary_options();
    let (display, unplaced) = match window_frame::usable_display(None, cx) {
        Ok(display) => (display, None),
        Err(error) => (None, Some(error)),
    };
    let size = opening_size(display.as_ref());
    let origin = display.as_ref().map_or_else(Point::default, |display| {
        let centre = display.usable.center();
        point(centre.x - size.width / 2., centre.y - size.height / 2.).max(&display.usable.origin)
    });
    options.window_bounds = Some(WindowBounds::Windowed(bounds(origin, size)));
    options.display_id = display.and_then(|display| display.gpui_id);
    (options, unplaced)
}

/// Opens the main window over `root`, whose alert says when the window could not be placed.
pub(crate) fn open<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    cx: &mut App,
    root: impl FnOnce(&mut Window, &mut App) -> Entity<RootView<H>> + 'static,
) -> Task<gpui::Result<WindowHandle<RootView<H>>>> {
    let (options, unplaced) = options(cx);
    let opening = window_frame::open(cx, options, root);
    let Some(error) = unplaced else { return opening };
    cx.spawn(async move |cx| {
        let opened = opening.await?;
        opened.update(cx, |root, window, cx| root.report_placement_failure(&error, window, cx))?;
        Ok(opened)
    })
}
