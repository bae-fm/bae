use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_reset_words,
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, focus::kept_focus, GpuiNotice, NoticeAction,
    NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
};
use bae_gpui_services::load_error::{LoadAction, LoadError, LoadStep};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

use crate::{WelcomeChoice, WelcomeChoose};

/// A failed call on the welcome screen, with Details for its causes.
pub(crate) struct FailureNotice<'a> {
    pub(crate) id: &'static str,
    /// What failed. Without one the error's line stands alone.
    pub(crate) title: Option<FailureTitle<'a>>,
    pub(crate) error: &'a BridgeError,
    /// The button that does something about the failure.
    pub(crate) button: Option<FailureButton>,
    pub(crate) look: NoticeLook,
}

/// A failure notice's title, with what stands under it.
pub(crate) struct FailureTitle<'a> {
    pub(crate) words: Cow<'a, str>,
    pub(crate) under: UnderTitle,
}

/// What stands under a failure notice's title.
pub(crate) enum UnderTitle {
    /// The error's line.
    ErrorLine,
    /// What the person can do, in place of the error's line.
    Advice(String),
    /// Nothing: Details says what failed.
    Nothing,
}

/// A failure notice's button: its id and what it does.
pub(crate) enum FailureButton {
    /// Retry, which shows only for a failure the same call can get past.
    Retry(&'static str, WindowAction),
    /// A fix the failed step names, under its label.
    Offer(&'static str, String, WindowAction),
    /// A fix that can't start now, its button off.
    Off(&'static str, String),
}

impl FailureNotice<'_> {
    /// Nothing for a cancelled call, which is no failure.
    pub(crate) fn element(
        self,
        stack: &Entity<Presentations>,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let shown = self.error.display_error(strings.read(cx))?;
        let (title, advice, heading) = match self.title {
            Some(FailureTitle { words, under }) => {
                let title: SharedString = words.into_owned().into();
                let advice: Option<SharedString> = match under {
                    UnderTitle::ErrorLine => Some(shown.line.clone().into()),
                    UnderTitle::Advice(advice) => Some(advice.into()),
                    UnderTitle::Nothing => None,
                };
                let heading = NoticeHeading::Titled {
                    title: title.clone(),
                    advice: advice.clone(),
                    listed: Vec::new(),
                };
                (title, advice, heading)
            }
            None => {
                let line: SharedString = shown.line.clone().into();
                (line.clone(), None, NoticeHeading::Line(line))
            }
        };
        let mut notice = GpuiNotice::new(self.id, heading, StatusTone::Danger, self.look);
        if let Some(open) = error_details_opener(&shown, title, advice, stack.downgrade(), strings)
        {
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: kept_focus((ElementId::from(self.id), "details"), window, cx),
                tab_stop: true,
                open,
            });
        }
        notice.action = self.button.and_then(|button| match button {
            FailureButton::Retry(id, press) => {
                let focus = kept_focus(id, window, cx);
                let strings = strings.read(cx);
                NoticeAction::retry(&shown, id, &focus, strings, move |window, cx| {
                    press(window, cx)
                })
            }
            FailureButton::Offer(id, label, press) => {
                let focus = kept_focus(id, window, cx);
                Some(NoticeAction::new(Control::new(id, label, &focus), move |window, cx| {
                    press(window, cx)
                }))
            }
            FailureButton::Off(id, label) => {
                let focus = kept_focus(id, window, cx);
                Some(NoticeAction::new(Control::new(id, label, &focus), |_, _| {}).enabled(false))
            }
        });
        Some(notice.element(theme, strings.read(cx), cx))
    }
}

/// A failed step the app ran for a library, with the button that gets past it: a reset for a
/// copy core says it can recover, else Retry when the same step can get past it.
pub(crate) fn load_error_notice(
    failure: &LoadError,
    look: NoticeLook,
    choose: &WelcomeChoose,
    stack: &Entity<Presentations>,
    theme: GpuiTheme,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let words = strings.read(cx);
    let title = failure.step.title(words).into_owned();
    let (under, button) = match (&failure.action, &failure.step) {
        (Some(LoadAction::Retry), _) => {
            let (choose, failure) = (choose.clone(), failure.clone());
            let press: WindowAction = Rc::new(move |window, cx| {
                choose(WelcomeChoice::Retry(failure.clone()), window, cx)
            });
            (UnderTitle::ErrorLine, Some(FailureButton::Retry("retry-library", press)))
        }
        (Some(LoadAction::OfferReset(from)), LoadStep::Open { library_id }) => {
            let advice = damaged_library_line(words);
            let label = words.message(&bridge_reset_words(from.clone()).offer).into_owned();
            let (choose, library_id, from) = (choose.clone(), library_id.clone(), from.clone());
            let press: WindowAction = Rc::new(move |window, cx| {
                choose(WelcomeChoice::Reset(library_id.clone(), from.clone()), window, cx)
            });
            (UnderTitle::Advice(advice), Some(FailureButton::Offer("reset-library", label, press)))
        }
        // The app finishes a reset or restore under way itself, and records an unfinished
        // removal in its own notice.
        (_, step) => match step.advice(words) {
            Some(advice) => (UnderTitle::Advice(advice.into_owned()), None),
            None => (UnderTitle::ErrorLine, None),
        },
    };
    FailureNotice {
        id: "library",
        title: Some(FailureTitle { words: title.into(), under }),
        error: &failure.error,
        button,
        look,
    }
    .element(stack, theme, strings, window, cx)
}

/// What is wrong with a library whose copy on this computer a reset makes again.
pub(crate) fn damaged_library_line(strings: &Strings) -> String {
    text!(strings, Localizable, "Something is wrong with this library’s data.").into_owned()
}
