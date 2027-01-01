//! The setup sheet's step that makes this computer the one that keeps the library.

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations};
use gpui::{AnyElement, App, Entity, FocusHandle, SharedString, WeakEntity};

/// The step, which asks for nothing: its message says what to know before *Set up*.
#[derive(Default)]
pub(super) struct ThisComputerStep {
    /// Why the last setup failed.
    pub(super) failure: Option<BridgeError>,
}

impl ThisComputerStep {
    /// What the sheet says under its title, also while the setup runs.
    pub(super) fn message(strings: &Strings) -> SharedString {
        text!(strings, Core, "ui.gpui.sync_setup.this_computer_message").into_owned().into()
    }

    /// The notice of the last setup's failure.
    pub(super) fn notice(
        &self,
        details_focus: &FocusHandle,
        stack: &WeakEntity<Presentations>,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        cx: &App,
    ) -> Option<AnyElement> {
        let words = strings.read(cx);
        let error = reason(self.failure.as_ref()?, words)?;
        let title = text!(words, Localizable, "Could not create the shared copy");
        let notice = FailureNotice {
            id: "sync-setup-failure",
            title: Some(title.into_owned().into()),
            error: &error,
            look: NoticeLook::Quiet(Default::default()),
            retry: None,
            details_focus: details_focus.clone(),
        };
        let line = Some(error.line.clone().into());
        Some(notice.element_advised(line, stack.clone(), strings, theme, cx))
    }
}

/// Why the shared copy could not be made. A full disk is this computer's, which core's line
/// does not say.
fn reason(error: &BridgeError, strings: &Strings) -> Option<DisplayError> {
    let shown = error.display_error(strings)?;
    let BridgeError::Diagnostic { category: BridgeErrorCategory::DiskFull, .. } = error else {
        return Some(shown);
    };
    Some(shown.rewording(|_| text!(strings, Core, "ui.gpui.sync_setup.no_space").into_owned()))
}
