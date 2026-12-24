//! What the import list shows when it could not be read.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::GpuiTheme,
};
use bae_gpui_bae_kit_views::{
    focus::kept_focus, GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, WindowAction,
};
use bae_gpui_services::{import_list_slot::ImportListSlot, ui_store::UiStore};
use gpui::{App, Entity, IntoElement, RenderOnce, Window};

/// What a failed read of the list does: *Retry* reads it again, and *Details* shows its causes.
pub(crate) fn failed_list_actions(
    list: Entity<ImportListSlot>,
    ui: Entity<UiStore>,
    failure: DisplayError,
) -> (WindowAction, WindowAction) {
    let retry: WindowAction = Rc::new(move |_, cx| list.update(cx, ImportListSlot::retry));
    let details: WindowAction = Rc::new(move |window, cx| {
        let window = window.window_handle().window_id();
        ui.update(cx, |ui, cx| ui.show_error(window, failure.clone(), None, cx));
    });
    (retry, details)
}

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
        let details_focus = kept_focus("import-list-failed-details", window, cx);
        let retry_focus = kept_focus("import-list-failed-retry", window, cx);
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
            focus: details_focus,
            tab_stop: true,
            open: on_details,
        });
        notice.action = NoticeAction::retry(
            &failure,
            "import-list-retry",
            &retry_focus,
            strings,
            move |window, cx| on_retry(window, cx),
        );
        notice.element(theme, strings, cx)
    }
}
