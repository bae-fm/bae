use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle};
use gpui::{App, Div, ParentElement, SharedString, Styled};

use crate::shot_elements::shown_text;

/// A label above a group or column.
pub struct GpuiEyebrow(pub SharedString);

impl GpuiEyebrow {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        GpuiThemeTextStyle::EYEBROW
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(self.0, cx))
    }
}
