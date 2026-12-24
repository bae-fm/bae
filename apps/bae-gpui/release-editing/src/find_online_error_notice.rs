//! A run that broke on bae's side.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeInternalFailure,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading,
    NoticeLook, NoticeOpening, Presentations,
};
use gpui::{
    div, AnyElement, App, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Window,
};

/// A quiet centred notice, with the error's own words behind Details and Retry beside it.
pub(crate) struct FindOnlineErrorNotice<'a> {
    pub failure: &'a BridgeInternalFailure,
    pub details_focus: &'a FocusHandle,
    pub retry_focus: &'a FocusHandle,
    pub stack: &'a Entity<Presentations>,
}

impl FindOnlineErrorNotice<'_> {
    pub(crate) fn element(
        self,
        words: &Strings,
        strings: &Entity<Strings>,
        theme: GpuiTheme,
        retry: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let title: SharedString =
            text!(words, Localizable, "Could not identify this folder.").into_owned().into();
        let mut error = DisplayError::new(title.to_string());
        error.detail = Some(self.failure.detail.clone());
        let mut notice = GpuiNotice::new(
            "find-online-error",
            NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() },
            StatusTone::Warning,
            NoticeLook::Centered(Default::default()),
        );
        let label = text!(words, Localizable, "Retry").into_owned();
        notice.action = Some(NoticeAction::new(
            Control::new("find-online-error-retry", label, self.retry_focus),
            retry,
        ));
        if let Some(open) =
            error_details_opener(&error, title, None, self.stack.downgrade(), strings)
        {
            notice.details = Some(NoticeDetails {
                opening: NoticeOpening::Button,
                focus: self.details_focus.clone(),
                tab_stop: true,
                open,
            });
        }
        div()
            .w_full()
            .px(ThemeSpace::EDGE)
            .debug_selector(|| "find-online-error-notice".into())
            .child(notice.element(theme, words, cx))
            .into_any_element()
    }
}
