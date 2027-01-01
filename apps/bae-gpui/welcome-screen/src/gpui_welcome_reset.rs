use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_reset_words, bridge_words::StatusTone, strings::Strings, text, theme::GpuiTheme,
    BridgeMessage, BridgeResetWords, BridgeStoredAt, BridgeSyncResetCause,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, AlertAnswer, AlertButtonRole, AlertRequest, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiNotice, NoticeAction, NoticeButtons,
    NoticeCentered, NoticeHeading, NoticeLook, NoticeRow, Presentations,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use bae_gpui_services::load_error::{LoadAction, LoadError, LoadStep};
use gpui::{div, px, App, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::failure_notice::{
    damaged_library_line, FailureButton, FailureNotice, FailureTitle, UnderTitle,
};

/// A reset that the screen asks for.
#[derive(Clone)]
pub struct ResetPrompt {
    /// Where the library is stored, which the reset loads it from.
    pub from: BridgeStoredAt,
    pub reason: ResetReason,
}

/// Why the screen asks for a reset.
#[derive(Clone, Copy)]
pub enum ResetReason {
    /// This computer's copy can't be used; resetting discards its unsynced edits, which the
    /// warning says before the person chooses.
    Offered(ResetCause),
    /// A reset under way stopped partway, and finishing it failed.
    Unfinished,
}

/// Why this computer's copy of a library can't be used.
#[derive(Clone, Copy)]
pub enum ResetCause {
    /// It did not open.
    Damaged,
    /// Sync stopped on it, for the cause the Sync page's fix carries.
    Sync(BridgeSyncResetCause),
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

/// Asks to load the library on this computer again from where it is stored, or to finish a reset
/// that stopped partway.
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
        let words = bridge_reset_words(self.prompt.from.clone());
        match self.prompt.reason {
            ResetReason::Offered(cause) => {
                self.offered(cause, words, window, cx).into_any_element()
            }
            ResetReason::Unfinished => self.unfinished(words, window, cx).into_any_element(),
        }
    }
}

impl GpuiWelcomeReset {
    /// The notice says what is wrong with the library and offers the reset. After a failed reset
    /// it shows the step that failed as its title, with the error behind Details.
    fn offered(
        self,
        cause: ResetCause,
        words: BridgeResetWords,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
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
            None => Some(self.offer(cause, words, look, window, cx)),
        };
        div().w_full().h_full().flex().flex_col().children(notice)
    }

    fn offer(
        &self,
        cause: ResetCause,
        words: BridgeResetWords,
        look: NoticeLook,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::AnyElement {
        let strings = self.strings.read(cx);
        let (title, line) = match cause {
            ResetCause::Damaged => {
                (LoadStep::open_title(strings).into_owned(), damaged_library_line(strings))
            }
            ResetCause::Sync(BridgeSyncResetCause::Replaced) => (
                text!(strings, Core, "core.sync.status.device_needs_reset").into_owned(),
                text!(strings, Core, "ui.gpui.sync.replaced_computer").into_owned(),
            ),
            ResetCause::Sync(BridgeSyncResetCause::DataDamaged) => (
                text!(strings, Core, "core.sync.status.device_needs_reset").into_owned(),
                strings.message(&words.data_damaged).into_owned(),
            ),
        };
        let label = strings.message(&words.offer).into_owned();
        let focus = kept_focus("ask-to-reset", window, cx);
        let (stack, strings, choose) =
            (self.stack.clone(), self.strings.clone(), self.choose.clone());
        let mut notice = GpuiNotice::new(
            "device-reset",
            NoticeHeading::Titled {
                title: title.into(),
                advice: Some(line.into()),
                listed: Vec::new(),
            },
            StatusTone::Danger,
            look,
        );
        notice.action = Some(NoticeAction::new(
            Control::new("ask-to-reset", label, &focus),
            move |window, cx| confirm(&words.question, &stack, &strings, &choose, window, cx),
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
        let title = failure.step.title(strings).into_owned();
        let choose = self.choose.clone();
        let button = match failure.action {
            Some(LoadAction::Retry) => Some(FailureButton::Retry(
                "reset-retry",
                Rc::new(move |window, cx| choose(ResetChoice::Reset, window, cx)),
            )),
            Some(LoadAction::SignIn(_)) => Some(FailureButton::Offer(
                "reset-sign-in",
                text!(strings, Localizable, "Sign in again…").into_owned(),
                Rc::new(move |window, cx| choose(ResetChoice::SignIn, window, cx)),
            )),
            _ => None,
        };
        // A refused sign-in says that the person is signed out, which is why the button asks them
        // to sign in again.
        let under = match failure.action {
            Some(LoadAction::SignIn(_)) => UnderTitle::ErrorLine,
            _ => UnderTitle::Nothing,
        };
        FailureNotice {
            id: "device-reset",
            title: Some(FailureTitle { words: title.into(), under }),
            error: &failure.error,
            button,
            look,
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }

    /// The step that finishes a reset, with why the last try failed.
    fn unfinished(
        self,
        words: BridgeResetWords,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let title = strings.message(&words.finish_question).into_owned();
        let line = strings.message(&words.unfinished).into_owned();
        let close_label = text!(strings, Localizable, "Close").into_owned();
        let sign_in =
            matches!(&self.error, Some(LoadError { action: Some(LoadAction::SignIn(_)), .. }));
        let (finish_id, finish_label) = if sign_in {
            ("reset-sign-in", text!(strings, Localizable, "Sign in again…").into_owned())
        } else {
            ("reset-finish", strings.message(&words.finish).into_owned())
        };
        let error = self.error.as_ref().and_then(|failure| {
            FailureNotice {
                id: "reset-failure",
                title: None,
                error: &failure.error,
                button: None,
                look: NoticeLook::Filled(NoticeRow {
                    buttons: NoticeButtons::Below,
                    ..Default::default()
                }),
            }
            .element(&self.stack, self.theme, &self.strings, window, cx)
        });
        let close_focus = kept_focus("reset-close", window, cx);
        let choose = self.choose.clone();
        let close =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("reset-close", close_label, &close_focus),
                    self.theme,
                    ButtonAction::Press,
                    move |window, cx| choose(ResetChoice::Leave, window, cx),
                    cx,
                );
        let finish_focus = kept_focus(finish_id, window, cx);
        let choose = self.choose.clone();
        let button = if sign_in {
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
        } else {
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Destructive)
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

/// Ask `question` before the library on this computer is loaded again.
fn confirm(
    question: &BridgeMessage,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    choose: &ResetChoose,
    window: &mut Window,
    cx: &mut App,
) {
    let words = strings.read(cx);
    let title = words.message(question).into_owned();
    let message = text!(words, Core, "ui.gpui.device_reset.warning").into_owned();
    let reset_label = text!(words, Localizable, "Reset").into_owned();
    let choose = choose.clone();
    let reset = AlertAnswer {
        label: reset_label.into(),
        role: AlertButtonRole::Destructive,
        choose: Rc::new(move |window, cx| choose(ResetChoice::Reset, window, cx)),
    };
    let cancel = AlertAnswer::cancel(Rc::new(|_, _| ()), words);
    let request = AlertRequest {
        title: title.into(),
        message: Some(message.into()),
        details: None,
        suppression: None,
        first_answer: reset,
        other_answers: vec![cancel],
        states_failure: false,
    };
    stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
}
