//! A release's storage at rest.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle},
    BridgeReleaseStorageState,
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{App, InteractiveElement, ParentElement, Styled};

/// The word Local, Pinned or In cloud, or the device that alone has the release's audio, for
/// where a release's files rest.
pub struct GpuiStorageState(pub BridgeReleaseStorageState);

impl GpuiStorageState {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> impl gpui::IntoElement {
        let word = match self.0 {
            BridgeReleaseStorageState::OnOtherDevice { device } => strings.message(&device.line()),
            BridgeReleaseStorageState::OnOneDevice => text!(strings, Localizable, "Local"),
            BridgeReleaseStorageState::InStorage { pinned: true } => {
                text!(strings, Localizable, "Pinned")
            }
            BridgeReleaseStorageState::InStorage { pinned: false } => {
                text!(strings, Localizable, "In cloud")
            }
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
