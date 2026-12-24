//! The app's error alert: the errors the person hasn't dismissed.

use std::collections::VecDeque;

use bae_gpui_bae_kit::{bridge_words::DisplayError, diagnostics};
use gpui::{Context, Subscription, WindowId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowErrorId(u64);

pub struct WindowError {
    pub id: WindowErrorId,
    pub error: DisplayError,
    /// The alert's title, which says what failed when the window the alert is in doesn't:
    /// "Error" when none.
    pub title: Option<String>,
    window: Option<WindowId>,
}

/// The errors the person hasn't dismissed, oldest first, of which the alert shows the first. It
/// lasts as long as the app, and each library's `UiStore` writes the same one, so a failure that
/// arrives after its library closed still shows.
pub struct AppErrorAlert {
    errors: VecDeque<WindowError>,
    /// The open windows that have an `ErrorAlert`, the one used last at the end. The Mac app asks
    /// AppKit for the frontmost window, but GPUI's `window_stack` returns `None` on Windows and
    /// Wayland, and `App::windows` also lists notice windows, which have no `ErrorAlert`.
    windows: Vec<WindowId>,
    reported: u64,
    _window_closed: Subscription,
}

impl AppErrorAlert {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let alert = cx.weak_entity();
        let window_closed = cx.on_window_closed(move |cx, window| {
            if let Some(alert) = alert.upgrade() {
                alert.update(cx, |alert, cx| alert.close_window(window, cx));
            }
        });
        Self {
            errors: VecDeque::new(),
            windows: Vec::new(),
            reported: 0,
            _window_closed: window_closed,
        }
    }

    /// Shows `error` once the person has dismissed the errors reported before it. An error whose
    /// title and words match one of those adds nothing.
    pub fn report(
        &mut self,
        window: WindowId,
        error: DisplayError,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.errors.iter().any(|waiting| waiting.error == error && waiting.title == title) {
            diagnostics::info_repeated_error(&error.line);
            return;
        }
        self.reported += 1;
        let id = WindowErrorId(self.reported);
        self.errors.push_back(WindowError { id, error, title, window: Some(window) });
        // With no error ahead of it, this one's turn is now.
        if self.errors.len() == 1 {
            self.move_first_off_closed_window();
        }
        cx.notify();
    }

    /// The open window with an `ErrorAlert` that the person used last.
    pub fn last_used(&self) -> Option<WindowId> {
        self.windows.last().copied()
    }

    /// The error `window`'s alert shows now.
    pub fn shown(&self, window: WindowId) -> Option<&WindowError> {
        self.errors.front().filter(|first| first.window == Some(window))
    }

    /// Records that the person used `window`, which has an `ErrorAlert`, last, and gives it the
    /// error to show when that one arrived with every window closed.
    pub fn place_pending(&mut self, window: WindowId, cx: &mut Context<Self>) {
        self.windows.retain(|open| *open != window);
        self.windows.push(window);
        if let Some(first) = self.errors.front_mut().filter(|first| first.window.is_none()) {
            first.window = Some(window);
            cx.notify();
        }
    }

    /// Ends the alert of the error with `id`, and shows the next one waiting.
    pub fn dismiss(&mut self, id: WindowErrorId, cx: &mut Context<Self>) {
        if self.errors.front().is_some_and(|first| first.id == id) {
            self.errors.pop_front();
            self.move_first_off_closed_window();
            cx.notify();
        }
    }

    /// The Mac app moves an error only as its turn comes. GPUI also moves one while its alert
    /// shows, because a closed window's id doesn't come back, so the error would block those
    /// behind it.
    fn close_window(&mut self, window: WindowId, cx: &mut Context<Self>) {
        self.windows.retain(|open| *open != window);
        if self.errors.front().is_some_and(|first| first.window == Some(window)) {
            self.move_first_off_closed_window();
            cx.notify();
        }
    }

    /// Moves the first error, when its window isn't open, to the window used last. While no window
    /// is open it waits for one.
    fn move_first_off_closed_window(&mut self) {
        if let Some(first) = self.errors.front_mut() {
            if !first.window.is_some_and(|window| self.windows.contains(&window)) {
                first.window = self.windows.last().copied();
            }
        }
    }
}
