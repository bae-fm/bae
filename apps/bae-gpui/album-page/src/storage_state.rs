//! A release's storage at rest.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle},
    BridgeReleaseStorageState, LibraryHome,
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{App, InteractiveElement, ParentElement, Styled};

/// Where a release's files rest: the word Local, Pinned or In cloud, the computer that keeps the
/// library in place of the cloud ("On Ana’s Mac"), the device that alone has its audio, or this
/// computer, which keeps the library.
pub struct GpuiStorageState(pub BridgeReleaseStorageState);

impl GpuiStorageState {
    /// The state, in a library kept at `home`.
    pub fn element(
        self,
        home: &LibraryHome,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> impl gpui::IntoElement {
        let word = match self.0 {
            BridgeReleaseStorageState::OnOtherDevice { device } => strings.message(&device.line()),
            BridgeReleaseStorageState::OnThisComputer { .. } => {
                LibraryHome::ThisComputer.resting_line(strings)
            }
            BridgeReleaseStorageState::OnOneDevice => text!(strings, Localizable, "Local"),
            BridgeReleaseStorageState::InStorage { pinned: true } => {
                text!(strings, Localizable, "Pinned")
            }
            BridgeReleaseStorageState::InStorage { pinned: false } => home.resting_line(strings),
        }
        .into_owned();
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .debug_selector(|| "storage-state".into())
            .flex_none()
            .whitespace_nowrap()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(word, cx))
    }
}
