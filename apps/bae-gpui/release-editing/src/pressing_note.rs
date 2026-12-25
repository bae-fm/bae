//! A line of words under a found pressing's row.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{div, App, Div, ParentElement, Pixels, SharedString, Styled};

/// Why the release found was not picked, in the warning colour, or else what a source left
/// out, in tertiary text. It starts where a row's text does.
pub struct GpuiPressingNote {
    pub text: SharedString,
    pub warning: bool,
}

impl GpuiPressingNote {
    pub fn element(self, theme: GpuiTheme, direction: TextDirection, cx: &App) -> Div {
        let color =
            if self.warning { GpuiThemeColor::WARNING } else { GpuiThemeColor::TEXT_TERTIARY };
        direction
            .pad(GpuiThemeTextStyle::DETAIL.styled_div(true), ThemeSpace::RELATED, Pixels::ZERO)
            .text_color(theme.color(color))
            .child(div().child(shown_text(self.text, cx)))
    }
}
