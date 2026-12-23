//! A playlist read that failed, said where its rows would be.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    error_details_alert, GpuiErrorDetailsText, GpuiNotice, NoticeDetails, NoticeHeading,
    NoticeLook, NoticeOpening, Presentations,
};
use gpui::{AnyElement, App, Entity, FocusHandle, SharedString};

/// The notice for `error`, with a button that shows its causes where it has
/// any.
pub(crate) fn read_failure(
    error: &DisplayError,
    focus: &FocusHandle,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let title: SharedString =
        text!(strings.read(cx), Localizable, "Could not read your library").into_owned().into();
    let mut notice = GpuiNotice::new(
        "playlist-read-failure",
        NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() },
        StatusTone::Danger,
        NoticeLook::Centered(Default::default()),
    );
    notice.details = GpuiErrorDetailsText::from_failure(error, &title).map(|causes| {
        let (stack, strings) = (stack.clone(), strings.clone());
        NoticeDetails {
            opening: NoticeOpening::Button,
            focus: focus.clone(),
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let alert =
                    error_details_alert(causes.clone(), title.clone(), None, strings.read(cx));
                stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
            }),
        }
    });
    notice.element(theme, strings.read(cx), cx)
}
