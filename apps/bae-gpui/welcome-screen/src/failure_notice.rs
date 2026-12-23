use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::kept_focus, error_details_alert, GpuiErrorDetailsText, GpuiNotice, NoticeAction,
    NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
};
use bae_gpui_services::load_error::{LoadAction, LoadError};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

use crate::{WelcomeChoice, WelcomeChoose};

/// A failed call on the welcome screen, with Details for its causes.
pub(crate) struct FailureNotice<'a> {
    pub(crate) id: &'static str,
    /// What failed. Without one the error's line stands alone.
    pub(crate) title: Option<Cow<'a, str>>,
    /// What the person can do, in place of the error's line under the title.
    pub(crate) advice: Option<String>,
    pub(crate) error: &'a BridgeError,
    /// The Retry button's id and what it does, for a failure the same call can get past.
    pub(crate) retry: Option<(&'static str, WindowAction)>,
    pub(crate) look: NoticeLook,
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
            Some(title) => {
                let title: SharedString = title.into_owned().into();
                let advice: SharedString = self.advice.unwrap_or_else(|| shown.line.clone()).into();
                let heading = NoticeHeading::Titled {
                    title: title.clone(),
                    advice: Some(advice.clone()),
                    listed: Vec::new(),
                };
                (title, Some(advice), heading)
            }
            None => {
                let line: SharedString = shown.line.clone().into();
                (line.clone(), None, NoticeHeading::Line(line))
            }
        };
        let mut notice = GpuiNotice::new(self.id, heading, StatusTone::Danger, self.look);
        if let Some(open) = details_opener(shown.clone(), title, advice, stack, strings) {
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: kept_focus((ElementId::from(self.id), "details"), window, cx),
                tab_stop: true,
                open,
            });
        }
        notice.action = self.retry.and_then(|(id, press)| {
            let focus = kept_focus(id, window, cx);
            let strings = strings.read(cx);
            NoticeAction::retry(&shown, id, &focus, strings, move |window, cx| press(window, cx))
        });
        Some(notice.element(theme, strings.read(cx), cx))
    }
}

/// Open the alert with the causes of the failure `title` and `advice` tell of, none for a
/// failure with no causes.
pub(crate) fn details_opener(
    shown: DisplayError,
    title: SharedString,
    advice: Option<SharedString>,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
) -> Option<WindowAction> {
    // The causes leave out a line the alert already says.
    let said = advice.as_ref().filter(|advice| advice.as_ref() == shown.line).unwrap_or(&title);
    let causes = GpuiErrorDetailsText::from_failure(&shown, said)?;
    let (stack, strings) = (stack.clone(), strings.clone());
    Some(Rc::new(move |window, cx| {
        let ask =
            error_details_alert(causes.clone(), title.clone(), advice.clone(), strings.read(cx));
        stack.update(cx, |stack, cx| stack.open_alert(ask, window, cx));
    }))
}

/// A failed step the app ran for a library, with Retry when the same step can get past it.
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
    let title = failure.step.title(strings.read(cx)).into_owned();
    let retry = (failure.action == Some(LoadAction::Retry)).then(|| {
        let (choose, failure) = (choose.clone(), failure.clone());
        let press: WindowAction =
            Rc::new(move |window, cx| choose(WelcomeChoice::Retry(failure.clone()), window, cx));
        ("retry-library", press)
    });
    FailureNotice {
        id: "library",
        title: Some(title.into()),
        advice: None,
        error: &failure.error,
        retry,
        look,
    }
    .element(stack, theme, strings, window, cx)
}
