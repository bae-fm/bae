use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    error_details_alert, GpuiErrorDetailsText, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, NoticeRow, Presentations,
};
use gpui::{AnyElement, App, ElementId, Entity, FocusHandle, SharedString, Window};

/// A failed call on the welcome screen, with Details for its causes.
pub(crate) struct FailureNotice<'a> {
    pub(crate) id: &'static str,
    /// What failed. Without one the error's line stands alone.
    pub(crate) title: Option<Cow<'a, str>>,
    /// What the person can do, in place of the error's line under the title.
    pub(crate) advice: Option<String>,
    pub(crate) error: &'a BridgeError,
    /// The Retry button's id and what it does, for a failure the same call can get past.
    pub(crate) retry: Option<(&'static str, Rc<dyn Fn(&mut Window, &mut App)>)>,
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
        let mut notice = GpuiNotice::new(
            self.id,
            heading,
            StatusTone::Danger,
            NoticeLook::Filled(NoticeRow::default()),
        );
        let said = advice.as_ref().unwrap_or(&title);
        if GpuiErrorDetailsText::from_failure(&shown, said).is_some() {
            let (stack, strings) = (stack.clone(), strings.clone());
            let shown = shown.clone();
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: focus_of((ElementId::from(self.id), "details"), window, cx),
                tab_stop: true,
                open: Rc::new(move |window, cx| {
                    let ask = error_details_alert(
                        &shown,
                        title.clone(),
                        advice.clone(),
                        strings.read(cx),
                    );
                    if let Some(ask) = ask {
                        stack.update(cx, |stack, cx| stack.open_alert(ask, window, cx));
                    }
                }),
            });
        }
        notice.action = self.retry.and_then(|(id, press)| {
            let focus = focus_of(id, window, cx);
            let strings = strings.read(cx);
            NoticeAction::retry(&shown, id, &focus, strings, move |window, cx| press(window, cx))
        });
        Some(notice.element(theme, strings.read(cx), cx))
    }
}

/// The focus of a control, kept while the window draws it.
pub(crate) fn focus_of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state((id.into(), "focus"), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}
