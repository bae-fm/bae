//! The notice of a server that failed to start, which both server panes show.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, focus::kept_focus, GpuiNotice, NoticeAction,
    NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, Presentations, WindowAction,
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
        let details = error_details_opener(
            &failure,
            title.clone(),
            Some(advice.clone()),
            presentations.downgrade(),
            strings,
        );
        let heading = NoticeHeading::Titled { title, advice: Some(advice), listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            id,
            heading,
            StatusTone::Danger,
            NoticeLook::Filled(Default::default()),
        );
        notice.details = details.map(|open| NoticeDetails {
            opening: NoticeOpening::Button,
            focus: details_focus,
            tab_stop: true,
            open,
        });
        let label = text!(strings.read(cx), Localizable, "Retry").into_owned();
        let control = Control::new((ElementId::from(id), "retry"), label, &retry_focus);
        notice.action = Some(NoticeAction::new(control, move |window, cx| retry(window, cx)));
        notice.element(theme, strings.read(cx), cx)
    }
}
