//! A playlist read that failed, said where its rows would be.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{FailedReadNotice, NoticeLook, Presentations, WindowAction};
use gpui::{AnyElement, App, Entity, Window};

/// The notice for `error`, whose Retry runs `retry`.
pub(crate) fn read_failure(
    error: &DisplayError,
    retry: WindowAction,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let title = text!(strings.read(cx), Localizable, "Could not read your library").into_owned();
    FailedReadNotice {
        id: "playlist-read-failure",
        title: Some(title.into()),
        look: NoticeLook::Centered(Default::default()),
        error: error.clone(),
        retry,
    }
    .element(stack, strings, theme, window, cx)
}
