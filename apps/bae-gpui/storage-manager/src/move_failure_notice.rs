use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text, BridgeMoveFailure, LibraryHome,
};
use bae_gpui_bae_kit_views::{
    control::Control, GpuiNotice, NoticeAction, NoticeButtons, NoticeHeading, NoticeLook,
    NoticeRow, Presentations, WindowAction,
};
use gpui::{App, Entity, FocusHandle, SharedString};

use crate::notice_details;

/// The notice of a failed move to the library's home, the cloud or the computer that keeps it, as the Storage Manager's inspector and a release's
/// Storage sheet show it: the file whose original changed since import, Details when coven kept
/// the error, and Cancel upload, which ends the move.
pub struct MoveFailureNotice<'a> {
    /// What the notice and its button are named by.
    pub id: &'static str,
    pub failure: &'a BridgeMoveFailure,
    /// Where the library is kept.
    pub home: &'a LibraryHome,
    /// The focus of Cancel upload.
    pub cancel: &'a FocusHandle,
    pub details: &'a FocusHandle,
    pub on_cancel: WindowAction,
    /// The window's stack, which Details opens its alert in.
    pub presentations: &'a Entity<Presentations>,
}

impl MoveFailureNotice<'_> {
    /// The notice in `look`, which puts its buttons under its words.
    pub fn notice(
        self,
        look: fn(NoticeRow) -> NoticeLook,
        entity: &Entity<Strings>,
        cx: &App,
    ) -> GpuiNotice {
        let strings = entity.read(cx);
        let title: SharedString = self.home.move_failed_label(strings).into_owned().into();
        let changed = self.failure.changed.as_str();
        let advice = SharedString::from(
            text!(strings, Localizable, "%@ changed since import.", changed).into_owned(),
        );
        let mut reason = DisplayError::new(title.to_string());
        reason.detail = self.failure.detail.clone();
        let cancel = Control::new(
            SharedString::from(format!("{}-action", self.id)),
            text!(strings, Localizable, "Cancel upload").into_owned(),
            self.cancel,
        );
        let on_cancel = self.on_cancel;
        let details = notice_details(
            reason,
            title.clone(),
            Some(advice.clone()),
            self.details,
            self.presentations,
            entity,
        );
        let mut notice = GpuiNotice::new(
            SharedString::from(format!("{}-notice", self.id)),
            NoticeHeading::Titled { title, advice: Some(advice), listed: Vec::new() },
            StatusTone::Danger,
            look(NoticeRow { buttons: NoticeButtons::Below, dismiss: None }),
        );
        notice.action = Some(NoticeAction::new(cancel, move |window, cx| on_cancel(window, cx)));
        notice.details = details;
        notice
    }
}
