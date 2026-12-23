use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_recovery_lines,
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeMessage,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, focus::kept_focus,
    AlertAnswer, AlertButtonRole, AlertRequest, ButtonAction, ButtonKind, ButtonTone, GpuiButton,
    GpuiNotice, NoticeAction, NoticeButtons, NoticeCentered, NoticeDetails, NoticeHeading,
    NoticeLook, NoticeOpening, NoticeRow, Presentations,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use bae_gpui_services::load_error::{LoadAction, LoadError};
use gpui::{div, px, App, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::failure_notice::{FailureButton, FailureNotice};

/// Why the screen asks for a reset.
#[derive(Clone, Copy)]
pub enum ResetPrompt {
    /// This computer's copy can't be used; resetting discards its unsynced edits, which the
    /// warning says before the person chooses.
    Offered,
    /// A reset under way stopped partway, and finishing it failed.
    Unfinished,
}

/// What the person chose on the reset screen.
pub enum ResetChoice {
    /// Reset, or finish the reset under way.
    Reset,
    /// Sign in to the provider again and then finish the reset.
    SignIn,
    /// Leave without resetting; a reset under way stays waiting.
    Leave,
}

pub type ResetChoose = Rc<dyn Fn(ResetChoice, &mut Window, &mut App)>;

/// Asks to reset this computer's copy of a library from the cloud, or to finish a reset that
/// stopped partway.
#[derive(IntoElement)]
pub struct GpuiWelcomeReset {
    pub prompt: ResetPrompt,
    /// Why the last reset failed.
    pub error: Option<LoadError>,
    pub choose: ResetChoose,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeReset {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.prompt {
            ResetPrompt::Offered => self.offered(window, cx).into_any_element(),
            ResetPrompt::Unfinished => self.unfinished(window, cx).into_any_element(),
        }
    }
}

impl GpuiWelcomeReset {
    /// The notice shows the reset's line, or after a failed reset the step that failed as its
    /// title, with the error behind Details.
    fn offered(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let cancel_focus = kept_focus("reset-cancel", window, cx);
        let choose = self.choose.clone();
        let cancel = NoticeAction::new(
            Control::new("reset-cancel", cancel_label, &cancel_focus),
            move |window, cx| choose(ResetChoice::Leave, window, cx),
        );
        let look = NoticeLook::Centered(NoticeCentered { leave: Some(cancel) });
        let notice = match &self.error {
            Some(failure) => self.failed(failure, look, window, cx),
            None => Some(self.offer(look, window, cx)),
        };
        div().w_full().h_full().flex().flex_col().children(notice)
    }

    fn offer(&self, look: NoticeLook, window: &mut Window, cx: &mut App) -> gpui::AnyElement {
        let strings = self.strings.read(cx);
        let line = strings.message(&BridgeMessage {
            key: bridge_recovery_lines().device_reset_required,
            args: Vec::new(),
        });
        let label = text!(strings, Localizable, "Reset from cloud…").into_owned();
        let focus = kept_focus("reset-from-cloud", window, cx);
        let (stack, strings, choose) =
            (self.stack.clone(), self.strings.clone(), self.choose.clone());
        let mut notice = GpuiNotice::new(
            "device-reset",
            NoticeHeading::Line(line.into_owned().into()),
            StatusTone::Danger,
            look,
        );
        notice.action = Some(NoticeAction::new(
            Control::new("reset-from-cloud", label, &focus),
            move |window, cx| confirm(&stack, &strings, &choose, window, cx),
        ));
        notice.element(self.theme, self.strings.read(cx), cx)
    }

    fn failed(
        &self,
        failure: &LoadError,
        look: NoticeLook,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::AnyElement> {
        let strings = self.strings.read(cx);
        let shown: DisplayError = failure.error.display_error(strings)?;
        let title = failure.step.title(strings).into_owned();
        let retry_label = text!(strings, Localizable, "Retry").into_owned();
        let retry = (failure.action == Some(LoadAction::Retry)).then(|| {
            let focus = kept_focus("reset-retry", window, cx);
            let choose = self.choose.clone();
            NoticeAction::new(
                Control::new("reset-retry", retry_label, &focus),
                move |window, cx| choose(ResetChoice::Reset, window, cx),
            )
        });
        let mut notice = GpuiNotice::new(
            "device-reset",
            NoticeHeading::Titled { title: title.clone().into(), advice: None, listed: Vec::new() },
            StatusTone::Danger,
            look,
        );
        if let Some(open) = error_details_opener(&shown, title.into(), None, self.stack.downgrade(), &self.strings) {
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: kept_focus("reset-details", window, cx),
                tab_stop: true,
                open,
            });
        }
        notice.action = retry;
        Some(notice.element(self.theme, self.strings.read(cx), cx))
    }

    /// The step that finishes a reset, with why the last try failed.
    fn unfinished(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Finish reset from cloud?").into_owned();
        let line = strings
            .message(&BridgeMessage {
                key: bridge_recovery_lines().reset_unfinished,
                args: Vec::new(),
            })
            .into_owned();
        let close_label = text!(strings, Localizable, "Close").into_owned();
        let sign_in =
            matches!(&self.error, Some(LoadError { action: Some(LoadAction::SignIn(_)), .. }));
        let (finish_id, finish_label) = if sign_in {
            ("reset-sign-in", text!(strings, Localizable, "Sign in again…").into_owned())
        } else {
            ("reset-finish", text!(strings, Localizable, "Finish reset from cloud").into_owned())
        };
        let error = self.error.as_ref().and_then(|failure| {
            FailureNotice {
                id: "reset-failure",
                title: None,
                advice: None,
                error: &failure.error,
                button: None::<FailureButton>,
                look: NoticeLook::Filled(NoticeRow {
                    buttons: NoticeButtons::Below,
                    ..Default::default()
                }),
            }
            .element(&self.stack, self.theme, &self.strings, window, cx)
        });
        let close_focus = kept_focus("reset-close", window, cx);
        let choose = self.choose.clone();
        let close = GpuiButton::default().element(
            Control::new("reset-close", close_label, &close_focus),
            self.theme,
            ButtonAction::Press,
            move |window, cx| choose(ResetChoice::Leave, window, cx),
            cx,
        );
        let finish_focus = kept_focus(finish_id, window, cx);
        let choose = self.choose.clone();
        let button = if sign_in {
            GpuiButton { kind: ButtonKind::Primary, ..Default::default() }
        } else {
            GpuiButton { tone: ButtonTone::Destructive, ..Default::default() }
        };
        let finish = button.element(
            Control::new(finish_id, finish_label, &finish_focus),
            self.theme,
            ButtonAction::Press,
            move |window, cx| {
                let choice = if sign_in { ResetChoice::SignIn } else { ResetChoice::Reset };
                choose(choice, window, cx)
            },
            cx,
        );
        GpuiStep { title: title.into(), text: Some(line.into()), theme: self.theme }.element(
            "reset-finish-title",
            error
                .map(|error| div().w(px(420.)).child(error).into_any_element())
                .into_iter()
                .chain([GpuiStepActions::element(vec![close, finish]).into_any_element()]),
        )
    }
}

/// Ask before this computer resets from the cloud.
fn confirm(
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    choose: &ResetChoose,
    window: &mut Window,
    cx: &mut App,
) {
    let words = strings.read(cx);
    let title = text!(words, Localizable, "Reset from cloud?").into_owned();
    let message = words
        .message(&BridgeMessage { key: bridge_recovery_lines().reset_warning, args: Vec::new() })
        .into_owned();
    let reset_label = text!(words, Localizable, "Reset").into_owned();
    let cancel_label = text!(words, Localizable, "Cancel").into_owned();
    let choose = choose.clone();
    let reset = AlertAnswer {
        label: reset_label.into(),
        role: AlertButtonRole::Destructive,
        choose: Rc::new(move |window, cx| choose(ResetChoice::Reset, window, cx)),
    };
    let cancel = AlertAnswer {
        label: cancel_label.into(),
        role: AlertButtonRole::Cancel,
        choose: Rc::new(|_, _| ()),
    };
    let request = AlertRequest {
        title: title.into(),
        message: Some(message.into()),
        details: None,
        suppression: None,
        answers: vec![reset, cancel],
        states_failure: false,
        scrim: true,
    };
    stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
}
