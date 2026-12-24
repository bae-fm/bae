use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, text, theme::GpuiTheme, BridgeError,
};
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations, WindowAction};
use gpui::{AnyElement, App, Entity, FocusHandle};

/// A pane's read of the library that failed, said where its rows would be.
pub(crate) struct LibraryReadFailure<'a> {
    /// Names the notice.
    pub id: &'static str,
    pub error: &'a BridgeError,
    /// Reads again, on a pane that can.
    pub retry: Option<(WindowAction, &'a FocusHandle)>,
    pub details_focus: FocusHandle,
}

impl LibraryReadFailure<'_> {
    /// The notice, whose *Details* alert opens over `stack`.
    pub(crate) fn element(
        self,
        stack: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> Option<AnyElement> {
        let Self { id, error, retry, details_focus } = self;
        let title =
            text!(strings.read(cx), Localizable, "Could not read your library").into_owned();
        let notice = FailureNotice {
            id,
            title: Some(title.into()),
            error: &error.display_error(strings.read(cx))?,
            look: NoticeLook::Centered(Default::default()),
            retry,
            details_focus,
        };
        Some(notice.element(stack.downgrade(), strings, theme, cx))
    }
}
