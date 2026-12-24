//! A failure that Find online states where what failed would show.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations};
use gpui::{
    div, AnyElement, App, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
};

/// A failed command's or read's line, with *Details* where it has causes. It offers no Retry:
/// core answers a read again when what it reads changes, and the pane states a failed command
/// until its next one starts.
pub(crate) struct FindOnlineFailureNotice<'a> {
    pub id: &'static str,
    pub error: &'a DisplayError,
    pub details_focus: &'a FocusHandle,
    pub stack: &'a Entity<Presentations>,
}

impl FindOnlineFailureNotice<'_> {
    pub(crate) fn element(
        self,
        words: &Strings,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let id = self.id;
        let notice = FailureNotice {
            id,
            title: None,
            error: self.error,
            look: NoticeLook::Filled(Default::default()),
            retry: None,
            details_focus: self.details_focus.clone(),
        };
        div()
            .debug_selector(move || id.into())
            .child(notice.element_worded(words, self.stack.downgrade(), strings, theme, cx))
            .into_any_element()
    }
}
