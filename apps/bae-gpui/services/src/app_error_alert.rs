//! The app's alert: the errors the person hasn't dismissed, and the questions about removed
//! devices' cut-offs they haven't answered.

use std::{collections::VecDeque, rc::Rc};

use bae_gpui_bae_kit::{bridge_words::DisplayError, diagnostics};
use bae_gpui_bae_kit_services::DeviceCutOffStep;
use gpui::{App, Context, Subscription, Window, WindowId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowAlertId(u64);

/// What a press of an alert's button does, in the alert's window.
pub type AlertPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// Shows an error that its caller has already worded.
pub type ShowWordedError = Rc<dyn Fn(DisplayError, &mut App)>;

/// An error alert's button that puts right what the alert says is wrong.
#[derive(Clone)]
pub struct ErrorFix {
    pub label: String,
    pub run: AlertPress,
}

/// What the alert says.
pub enum AppAlert {
    Error {
        error: DisplayError,
        /// The alert's title, which says what failed when the window the alert is in doesn't:
        /// "Error" when none.
        title: Option<String>,
        fix: Option<ErrorFix>,
    },
    /// What a removed device leaves to do at the provider, and `confirm`, which the person's
    /// button for it runs.
    CutOff { step: DeviceCutOffStep, confirm: AlertPress },
}

pub struct WindowAlert {
    pub id: WindowAlertId,
    pub alert: AppAlert,
    window: Option<WindowId>,
}

/// What the alert still has to say, oldest first, of which it shows the first. It lasts as long
/// as the app, and each library's `UiStore` writes the same one, so a failure or a step that
/// arrives after its library closed still shows.
pub struct AppErrorAlert {
    alerts: VecDeque<WindowAlert>,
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
            alerts: VecDeque::new(),
            windows: Vec::new(),
            reported: 0,
            _window_closed: window_closed,
        }
    }

    /// Shows `error` once the person has answered the alerts before it. An error whose title and
    /// words match one of those adds nothing.
    pub fn report(
        &mut self,
        window: WindowId,
        error: DisplayError,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.push_error(window, error, title, None, cx);
    }

    /// [`Self::report`], with a button that does `fix`.
    pub fn report_with_fix(
        &mut self,
        window: WindowId,
        error: DisplayError,
        fix: ErrorFix,
        cx: &mut Context<Self>,
    ) {
        self.push_error(window, error, None, Some(fix), cx);
    }

    fn push_error(
        &mut self,
        window: WindowId,
        error: DisplayError,
        title: Option<String>,
        fix: Option<ErrorFix>,
        cx: &mut Context<Self>,
    ) {
        let repeats = self.alerts.iter().any(|waiting| {
            matches!(&waiting.alert, AppAlert::Error { error: other, title: heading, .. }
                if *other == error && *heading == title)
        });
        if repeats {
            diagnostics::info_repeated_error(&error.line);
            return;
        }
        self.push(window, AppAlert::Error { error, title, fix }, cx);
    }

    /// Asks about a removed device's `step` once the person has answered the alerts before it.
    pub fn ask_about_cut_off(
        &mut self,
        window: WindowId,
        step: DeviceCutOffStep,
        confirm: AlertPress,
        cx: &mut Context<Self>,
    ) {
        self.push(window, AppAlert::CutOff { step, confirm }, cx);
    }

    fn push(&mut self, window: WindowId, alert: AppAlert, cx: &mut Context<Self>) {
        self.reported += 1;
        let id = WindowAlertId(self.reported);
        self.alerts.push_back(WindowAlert { id, alert, window: Some(window) });
        // With no alert ahead of it, this one's turn is now.
        if self.alerts.len() == 1 {
            self.move_first_off_closed_window();
        }
        cx.notify();
    }

    /// The open window with an `ErrorAlert` that the person used last.
    pub fn last_used(&self) -> Option<WindowId> {
        self.windows.last().copied()
    }

    /// What `window`'s alert shows now.
    pub fn shown(&self, window: WindowId) -> Option<&WindowAlert> {
        self.alerts.front().filter(|first| first.window == Some(window))
    }

    /// The error `window`'s alert shows now, none while it shows a question.
    pub fn shown_error(&self, window: WindowId) -> Option<&DisplayError> {
        match &self.shown(window)?.alert {
            AppAlert::Error { error, .. } => Some(error),
            AppAlert::CutOff { .. } => None,
        }
    }

    /// Records that the person used `window`, which has an `ErrorAlert`, last, and gives it the
    /// alert to show when that one arrived with every window closed.
    pub fn place_pending(&mut self, window: WindowId, cx: &mut Context<Self>) {
        self.windows.retain(|open| *open != window);
        self.windows.push(window);
        if let Some(first) = self.alerts.front_mut().filter(|first| first.window.is_none()) {
            first.window = Some(window);
            cx.notify();
        }
    }

    /// Ends the alert with `id`, and shows the next one waiting.
    pub fn dismiss(&mut self, id: WindowAlertId, cx: &mut Context<Self>) {
        if self.alerts.front().is_some_and(|first| first.id == id) {
            self.alerts.pop_front();
            self.move_first_off_closed_window();
            cx.notify();
        }
    }

    /// The Mac app moves an alert only as its turn comes. GPUI also moves one while it shows,
    /// because a closed window's id doesn't come back, so the alert would block those behind it.
    fn close_window(&mut self, window: WindowId, cx: &mut Context<Self>) {
        self.windows.retain(|open| *open != window);
        if self.alerts.front().is_some_and(|first| first.window == Some(window)) {
            self.move_first_off_closed_window();
            cx.notify();
        }
    }

    /// Moves the first alert, when its window isn't open, to the window used last. While no window
    /// is open it waits for one.
    fn move_first_off_closed_window(&mut self) {
        if let Some(first) = self.alerts.front_mut() {
            if !first.window.is_some_and(|window| self.windows.contains(&window)) {
                first.window = self.windows.last().copied();
            }
        }
    }
}
