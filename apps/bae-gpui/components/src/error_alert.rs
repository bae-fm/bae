//! The app's alert in one window.

use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, text};
use bae_gpui_bae_kit_views::{
    AlertAnswer, AlertButtonRole, AlertRequest, GpuiErrorDetailsText, Presentations, WindowAction,
};
use bae_gpui_services::app_error_alert::{AppAlert, AppErrorAlert, ErrorFix, WindowAlertId};
use gpui::{Context, Entity, SharedString, Subscription, Window};

use crate::cut_off_alert::cut_off_alert;

/// The alert titled `title` that says why something failed, as `error` words it, with `answers`.
pub fn failure_alert(
    title: SharedString,
    error: &DisplayError,
    answers: Vec<AlertAnswer>,
) -> AlertRequest {
    AlertRequest {
        title,
        message: Some(error.line.clone().into()),
        details: GpuiErrorDetailsText::from_failure(error, &error.line),
        suppression: None,
        answers,
        states_failure: true,
        scrim: true,
    }
}

/// An alert's *OK*, which runs `choose`.
pub fn ok_answer(role: AlertButtonRole, choose: WindowAction, strings: &Strings) -> AlertAnswer {
    let label = text!(strings, Localizable, "OK").into_owned().into();
    AlertAnswer { label, role, choose }
}

/// Opens an alert over its window for what `AppErrorAlert` gives the window. It draws nothing:
/// the window's `Presentations` draws the alert.
pub struct ErrorAlert {
    alert: Entity<AppErrorAlert>,
    presentations: Entity<Presentations>,
    strings: Entity<Strings>,
    /// The alert this opened last.
    raised: Option<WindowAlertId>,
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
        // An alert that already waits for this window notifies no one.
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
        let dismissed = self.alert.clone();
        let dismiss: WindowAction = Rc::new(move |_, cx| {
            dismissed.update(cx, |alert, cx| alert.dismiss(id, cx));
        });
        let request = match &shown.alert {
            AppAlert::Error { error, title, fix } => {
                let title = match title {
                    Some(title) => title.clone().into(),
                    None => text!(strings, Localizable, "Error").into_owned().into(),
                };
                let answers = match fix.clone() {
                    None => vec![ok_answer(AlertButtonRole::Action, dismiss, strings)],
                    // The fix is the default, and OK leaves things as they are.
                    Some(ErrorFix { label, run }) => {
                        let dismissed = dismiss.clone();
                        vec![
                            AlertAnswer {
                                label: label.into(),
                                role: AlertButtonRole::Action,
                                choose: Rc::new(move |window, cx| {
                                    dismissed(window, cx);
                                    run(window, cx);
                                }),
                            },
                            ok_answer(AlertButtonRole::Cancel, dismiss, strings),
                        ]
                    }
                };
                failure_alert(title, error, answers)
            }
            AppAlert::CutOff { step, confirm } => {
                cut_off_alert(step, confirm.clone(), strings, dismiss)
            }
        };
        self.raised = Some(id);
        self.presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }
}
