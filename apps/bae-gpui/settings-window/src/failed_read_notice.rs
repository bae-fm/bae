use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    focus::kept_focus, GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook,
    Presentations, WindowAction,
};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

/// Why a pane's read failed. *Details* opens the causes, and *Retry* shows when
/// reading again can help.
pub struct FailedReadNotice {
    /// Names the notice among the pane's, and keeps its buttons' focus.
    pub id: &'static str,
    pub error: DisplayError,
    /// Reads again.
    pub retry: WindowAction,
}

impl FailedReadNotice {
    /// The notice, whose *Details* alert opens over `presentations`.
    pub fn element(
        self,
        presentations: &Entity<Presentations>,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { id, error, retry } = self;
        let retry_focus = kept_focus((ElementId::from(id), "retry-focus"), window, cx);
        let details_focus = kept_focus((ElementId::from(id), "details-focus"), window, cx);
        let line: SharedString = error.line.clone().into();
        let mut notice = GpuiNotice::new(
            id,
            NoticeHeading::Line(line),
            StatusTone::Danger,
            NoticeLook::Filled(Default::default()),
        );
        notice.action = NoticeAction::retry(
            &error,
            (ElementId::from(id), "retry"),
            &retry_focus,
            strings.read(cx),
            move |window, cx| retry(window, cx),
        );
        notice.details =
            NoticeDetails::alert(presentations.downgrade(), strings.clone(), details_focus, &error);
        notice.element(theme, strings.read(cx), cx)
    }
}
