//! The notice of a server that failed to start, which both server panes show.

use bae_gpui_bae_kit::{bridge_words::DisplayError, strings::Strings, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    focus::kept_focus, FailureNotice, NoticeLook, Presentations, WindowAction,
};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

/// Why a server isn't running: what `title` says, what that means for the apps
/// in `advice`, the causes behind *Details* and *Retry*.
pub(crate) struct StartFailedNotice {
    /// Names the notice in its window, and keeps its buttons' focus.
    pub(crate) id: &'static str,
    pub(crate) title: SharedString,
    pub(crate) advice: SharedString,
    /// What the system said.
    pub(crate) detail: String,
    /// Sends the saved settings again.
    pub(crate) retry: WindowAction,
}

impl StartFailedNotice {
    /// The notice, whose *Details* alert opens over `presentations`.
    pub(crate) fn element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, title, advice, detail, retry } = self;
        let retry_focus = kept_focus((ElementId::from(id), "retry-focus"), window, cx);
        let details_focus = kept_focus((ElementId::from(id), "details-focus"), window, cx);
        let failure = DisplayError { detail: Some(detail), ..DisplayError::new(title.to_string()) };
        FailureNotice {
            id,
            title: Some(title),
            error: &failure,
            look: NoticeLook::Filled(Default::default()),
            retry: Some((retry, &retry_focus)),
            details_focus,
        }
        .element_advised(Some(advice), presentations.downgrade(), strings, theme, cx)
    }
}
