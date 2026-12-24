//! A playlist read that failed, said where its rows would be.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{focus::kept_focus, LibraryReadFailure, Presentations, WindowAction};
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
    let retry_focus = kept_focus("playlist-read-failure-retry", window, cx);
    let details_focus = kept_focus("playlist-read-failure-details", window, cx);
    LibraryReadFailure {
        id: "playlist-read-failure",
        error,
        retry: Some((retry, &retry_focus)),
        details_focus,
    }
    .element(stack, strings, theme, cx)
}
