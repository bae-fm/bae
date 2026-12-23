//! The app's error alert in one window.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{
    AlertAnswer, AlertButtonRole, AlertRequest, GpuiErrorDetailsText, Presentations,
};
use bae_gpui_services::app_error_alert::{AppErrorAlert, WindowErrorId};
use gpui::{Context, Entity, Subscription, Window};

/// Opens an alert over its window for the error `AppErrorAlert` gives the window. It draws
/// nothing: the window's `Presentations` draws the alert.
pub struct ErrorAlert {
    alert: Entity<AppErrorAlert>,
    presentations: Entity<Presentations>,
    strings: Entity<Strings>,
    /// The error whose alert this opened last.
    raised: Option<WindowErrorId>,
    _subscriptions: [Subscription; 2],
}

impl ErrorAlert {
    pub fn new(
        alert: Entity<AppErrorAlert>,
        presentations: Entity<Presentations>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let activation = cx.observe_window_activation(window, |view, window, cx| {
            // GPUI also reports a window that stops being active.
            if window.is_window_active() {
                view.place_pending(window, cx);
            }
        });
        let errors = cx.observe_in(&alert, window, |view, _, window, cx| {
            view.raise_shown(window, cx);
        });
        let mut view = Self {
            alert,
            presentations,
            strings,
            raised: None,
            _subscriptions: [activation, errors],
        };
        view.place_pending(window, cx);
        // An error that already waits for this window notifies no one.
        view.raise_shown(window, cx);
        view
    }

    fn place_pending(&mut self, window: &Window, cx: &mut Context<Self>) {
        let window = window.window_handle().window_id();
        self.alert.update(cx, |alert, cx| alert.place_pending(window, cx));
    }

    fn raise_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self
            .alert
            .read(cx)
            .shown(window.window_handle().window_id())
            .filter(|shown| self.raised != Some(shown.id))
        else {
            return;
        };
        let id = shown.id;
        let strings = self.strings.read(cx);
        let title = match &shown.title {
            Some(title) => title.clone().into(),
            None => text!(strings, Localizable, "Error").into_owned().into(),
        };
        let dismissed = self.alert.clone();
        let request = AlertRequest {
            title,
            message: Some(shown.error.line.clone().into()),
            details: GpuiErrorDetailsText::from_failure(&shown.error, &shown.error.line),
            suppression: None,
            answers: vec![AlertAnswer {
                label: text!(strings, Localizable, "OK").into_owned().into(),
                role: AlertButtonRole::Action,
                choose: Rc::new(move |_, cx| {
                    dismissed.update(cx, |alert, cx| alert.dismiss(id, cx));
                }),
            }],
            states_failure: true,
            scrim: true,
        };
        self.raised = Some(id);
        self.presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }
}
