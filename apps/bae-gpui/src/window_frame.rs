use gpui::{Render, TitlebarOptions, WindowDecorations, WindowHandle, WindowOptions};

pub(super) fn primary_options() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            appears_transparent: cfg!(target_os = "windows"),
            ..Default::default()
        }),
        window_decorations: cfg!(target_os = "linux").then_some(WindowDecorations::Client),
        ..Default::default()
    }
}

/// Opens one of the app's windows over what `build` makes. The window draws again each time the
/// desktop starts showing it: GPUI draws nothing on that change, and what a hidden window drew
/// is at rest.
pub(super) fn open<V: Render>(
    cx: &mut App,
    options: WindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui::Result<WindowHandle<V>>> {
    cx.open_window(options, move |window, cx| {
        window
            .observe_window_visibility(|visibility, window, _| {
                if visibility.is_visible() {
                    window.refresh();
                }
            })
            .detach();
        build(window, cx)
    })
}

mod placement;
mod platform;
mod preferences;

#[cfg(test)]
#[path = "window_frame_tests.rs"]
mod tests;

use std::{
    io,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use bae_gpui_bae_kit::unless_released::{UpdateUnlessClosed, UpdateUnlessReleased};
use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, text};
use bae_gpui_services::app_error_alert::AppErrorAlert;
use gpui::{
    App, AppContext, Context, Entity, Pixels, SharedString, Size, Subscription, Task, Window,
    WindowBounds,
};

use crate::window_titles::set_window_title;

use placement::valid_size;
pub(super) use placement::Display;
use preferences::FramePreferences;

const SETTLE: Duration = Duration::from_millis(300);

/// The role determines which part of the normal frame is saved.
#[derive(Clone, Copy)]
pub enum CompanionWindow {
    Settings { content_size: Size<Pixels> },
    StorageManager,
}

#[derive(Debug, thiserror::Error)]
pub enum WindowPlacementError {
    #[error("The desktop did not identify the window's display")]
    UnidentifiedDisplay,
    #[error("The window has invalid bounds")]
    InvalidBounds,
    #[error("Could not read the saved window frame at {path}")]
    Read {
        path: PathBuf,
        #[source]
        error: io::Error,
    },
    #[error("Could not write the window frame at {path}")]
    Write {
        path: PathBuf,
        #[source]
        error: io::Error,
    },
    #[error("The desktop did not complete the window operation")]
    Desktop(#[source] io::Error),
}

impl WindowPlacementError {
    pub fn message(&self, strings: &Strings) -> std::borrow::Cow<'static, str> {
        text!(strings, Core, "ui.gpui.window.position_failed")
    }
}

/// Shows in `window`'s alert that bae could not place a window, or keep its place.
pub(crate) fn report_placement_failure(
    alert: &Entity<AppErrorAlert>,
    strings: &Entity<Strings>,
    error: &WindowPlacementError,
    window: &Window,
    cx: &mut App,
) {
    crate::diagnostics::log_failure("Place a window", error);
    let line = error.message(strings.read(cx)).into_owned();
    let detail = std::error::Error::source(error).map(ToString::to_string);
    let error = DisplayError { detail, offers_retry: false, ..DisplayError::new(line) };
    let window = window.window_handle().window_id();
    alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
}

/// The options and device preferences of a companion window before it opens.
pub struct CompanionPlacement {
    role: CompanionWindow,
    title: SharedString,
    compositor_places: bool,
    preferences: FramePreferences,
}

impl CompanionPlacement {
    pub fn prepare(
        role: CompanionWindow,
        directory: &Path,
        primary: Option<&Window>,
        strings: &Strings,
        cx: &App,
    ) -> Result<(WindowOptions, Self, Vec<WindowPlacementError>), WindowPlacementError> {
        if let CompanionWindow::Settings { content_size } = role {
            if !valid_size(content_size) {
                return Err(WindowPlacementError::InvalidBounds);
            }
        }
        let compositor_places = cx.compositor_name() == "Wayland";
        let (preferences, error) = FramePreferences::open(directory, role, compositor_places);
        let mut warnings: Vec<_> = error.into_iter().collect();
        let displays = if compositor_places {
            Vec::new()
        } else {
            match platform::displays(cx, primary) {
                Ok(displays) if !displays.is_empty() => displays,
                result => {
                    warnings
                        .push(result.err().unwrap_or(WindowPlacementError::UnidentifiedDisplay));
                    platform::gpui_displays(cx)
                }
            }
        };
        let preferred = primary
            .and_then(|window| platform::find_display(cx, &displays, window, window.bounds()));
        let (bounds, display_id) =
            role.restore(preferences.saved(), &displays, preferred, compositor_places);
        let title = match role {
            CompanionWindow::Settings { .. } => text!(strings, Localizable, "Settings"),
            CompanionWindow::StorageManager => text!(strings, Localizable, "Storage Manager"),
        }
        .into();
        let mut options = primary_options();
        options.window_bounds = Some(WindowBounds::Windowed(bounds));
        options.display_id = display_id;
        options.is_resizable = matches!(role, CompanionWindow::StorageManager);
        Ok((options, Self { role, title, compositor_places, preferences }, warnings))
    }

    /// Give the open `window` its title, and save its placement as it changes.
    pub fn observe(
        self,
        window: &mut Window,
        cx: &mut App,
        report: impl Fn(WindowPlacementError, &mut Window, &mut App) + 'static,
    ) -> Entity<WindowFrameAutosave> {
        set_window_title(window, self.title, cx);
        cx.new(|cx| WindowFrameAutosave {
            role: self.role,
            preferences: self.preferences,
            compositor_places: self.compositor_places,
            report: Rc::new(report),
            pending: None,
            _observations: [
                cx.observe_window_bounds(window, WindowFrameAutosave::schedule),
                cx.observe_window_display(window, WindowFrameAutosave::schedule),
            ],
        })
    }
}

type PlacementReport = dyn Fn(WindowPlacementError, &mut Window, &mut App);

/// Saves this window's last settled normal placement.
pub struct WindowFrameAutosave {
    role: CompanionWindow,
    compositor_places: bool,
    preferences: FramePreferences,
    report: Rc<PlacementReport>,
    pending: Option<Task<()>>,
    _observations: [Subscription; 2],
}

impl WindowFrameAutosave {
    fn schedule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let settled = cx.background_executor().timer(SETTLE);
        self.pending = Some(cx.spawn_in(window, async move |owner, cx| {
            settled.await;
            cx.window_handle().update_unless_closed(cx, |window, cx| {
                owner.update_unless_released(cx, |placement, cx| {
                    if let Err(error) = placement.save_normal(window, cx) {
                        let report = placement.report.clone();
                        report(error, window, cx);
                    }
                });
            });
        }));
    }

    /// Flush the normal placement before releasing a window.
    pub fn flush(&mut self, window: &Window, cx: &App) -> Result<(), WindowPlacementError> {
        drop(self.pending.take());
        self.save_normal(window, cx)
    }

    fn save_normal(&mut self, window: &Window, cx: &App) -> Result<(), WindowPlacementError> {
        if self.compositor_places && matches!(self.role, CompanionWindow::Settings { .. }) {
            return Ok(());
        }
        let Some(frame) = platform::normal_bounds(window, cx)? else {
            return Ok(());
        };
        let displays =
            if self.compositor_places { Vec::new() } else { platform::displays(cx, Some(window))? };
        let display = platform::find_display(cx, &displays, window, frame);
        if let Some(saved) = self.role.sample(frame, display, self.compositor_places)? {
            self.preferences.save(saved)?;
        }
        Ok(())
    }
}

/// The display that shows `window`, or else the primary display. None when the desktop names no
/// display.
pub(super) fn usable_display(
    window: Option<&Window>,
    cx: &App,
) -> Result<Option<Display>, WindowPlacementError> {
    let displays = platform::displays(cx, window)?;
    let shown =
        window.and_then(|window| platform::find_display(cx, &displays, window, window.bounds()));
    Ok(Display::preferred_or_primary(&displays, shown).cloned())
}

/// Maximizes `window` or restores it, as `maximized` says. A window that is already so stays.
pub(super) fn set_maximized(window: &Window, maximized: bool, cx: &App) {
    if window.is_resizable() {
        if let Err(error) = platform::set_maximized(window, maximized, cx) {
            crate::diagnostics::log_failure("Change the window's maximized state", &error);
        }
    }
}
