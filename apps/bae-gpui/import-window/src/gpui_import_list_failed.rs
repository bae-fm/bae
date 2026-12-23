//! What the import list shows when it could not be read.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, WindowAction,
};
use gpui::{App, Entity, IntoElement, RenderOnce, Window};

/// Shown in place of the list, instead of an empty state that would say no folder is watched.
/// Details opens the causes, and Retry reads the list again unless core says making the same call
/// again cannot get past the failure.
#[derive(IntoElement)]
pub(crate) struct GpuiImportListFailed {
    pub(crate) failure: DisplayError,
    pub(crate) theme: GpuiTheme,
    pub(crate) strings: Entity<Strings>,
    pub(crate) on_retry: WindowAction,
    /// Shows the failure's causes.
    pub(crate) on_details: WindowAction,
}

impl RenderOnce for GpuiImportListFailed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { failure, theme, strings, on_retry, on_details } = self;
        let focus = window
            .use_keyed_state("import-list-failed-focus", cx, |_, cx| {
                [cx.focus_handle(), cx.focus_handle()]
            })
            .read(cx)
            .clone();
        let strings = strings.read(cx);
        let heading = NoticeHeading::Titled {
            title: text!(strings, Localizable, "The import list could not be read")
                .into_owned()
                .into(),
            advice: None,
            listed: Vec::new(),
        };
        let mut notice = GpuiNotice::new(
            "import-list-failed",
            heading,
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        notice.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: focus[0].clone(),
            tab_stop: true,
            open: on_details,
        });
        notice.action = NoticeAction::retry(
            &failure,
            "import-list-retry",
            &focus[1],
            strings,
            move |window, cx| on_retry(window, cx),
        );
        notice.element(theme, strings, cx)
    }
}
