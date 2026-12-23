//! The notice a picker shows when its search fails.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    error_details_alert, focus::kept_focus, GpuiErrorDetailsText, GpuiNotice, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, NoticeRow, Presentations,
};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

/// Why a search failed. *Details* opens the causes in an alert over `stack`.
pub(crate) fn search_failure(
    id: &'static str,
    error: &BridgeError,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let error = DisplayError::from_error(error, strings.read(cx))?;
    let line: SharedString = error.line.clone().into();
    let focus = kept_focus((ElementId::from(id), "details-focus"), window, cx);
    let mut notice = GpuiNotice::new(
        id,
        NoticeHeading::Line(line.clone()),
        StatusTone::Danger,
        NoticeLook::Quiet(NoticeRow::default()),
    );
    // A failure with no causes says all it has in its line.
    notice.details = GpuiErrorDetailsText::from_failure(&error, &line).map(|causes| {
        let (stack, strings) = (stack.clone(), strings.clone());
        NoticeDetails {
            opening: NoticeOpening::Button,
            focus,
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let request =
                    error_details_alert(causes.clone(), line.clone(), None, strings.read(cx));
                stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
            }),
        }
    });
    Some(notice.element(theme, strings.read(cx), cx))
}
