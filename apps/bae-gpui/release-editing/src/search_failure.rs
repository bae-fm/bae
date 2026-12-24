//! The notice a picker shows when its search fails.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    theme::GpuiTheme,
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    focus::kept_focus, GpuiNotice, NoticeDetails, NoticeHeading, NoticeLook, NoticeRow,
    Presentations,
};
use gpui::{AnyElement, App, ElementId, Entity, SharedString, Window};

/// Why a search failed. *Details* opens the causes in an alert over `stack`.
pub(crate) fn search_failure(
    id: &'static str,
    error: &BridgeError,
    stack: &Entity<Presentations>,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let error = DisplayError::from_error(error, strings.read(cx))?;
    let line: SharedString = error.line.clone().into();
    let focus = kept_focus((ElementId::from(id), "details-focus"), window, cx);
    let mut notice = GpuiNotice::new(
        id,
        NoticeHeading::Line(line.clone()),
        StatusTone::Danger,
        NoticeLook::Quiet(NoticeRow::default()),
    );
    notice.details = NoticeDetails::alert(stack.downgrade(), strings.clone(), focus, &error);
    Some(notice.element(theme, strings.read(cx), cx))
}
