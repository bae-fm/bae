//! A playlist read that failed, said where its rows would be.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    error_details_opener, focus::kept_focus, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

/// Names the notice and keeps its buttons' focus.
const ID: &str = "playlist-read-failure";

/// The notice for `error`, with Details for its causes and, where reading
/// again can get past it, Retry, which runs `retry`.
pub(crate) fn read_failure(
    error: &DisplayError,
    retry: WindowAction,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title: SharedString =
        text!(strings.read(cx), Localizable, "Could not read your library").into_owned().into();
    let mut notice = GpuiNotice::new(
        ID,
        NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() },
        StatusTone::Danger,
        NoticeLook::Centered(Default::default()),
    );
    let retry_focus = kept_focus((ElementId::from(ID), "retry-focus"), window, cx);
    notice.action = NoticeAction::retry(
        error,
        (ElementId::from(ID), "retry"),
        &retry_focus,
        strings.read(cx),
        move |window, cx| retry(window, cx),
    );
    if let Some(open) = error_details_opener(error, title, None, stack.downgrade(), strings) {
        notice.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: kept_focus((ElementId::from(ID), "details-focus"), window, cx),
            tab_stop: true,
            open,
        });
    }
    notice.element(theme, strings.read(cx), cx)
}
