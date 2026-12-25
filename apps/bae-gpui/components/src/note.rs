use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{App, Div, ParentElement, SharedString, Styled};

/// A paragraph aligned with the labels inside a settings box.
pub struct GpuiNote(pub SharedString);

impl GpuiNote {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .px(ThemeSpace::GROUP)
            .pt(ThemeSpace::LINE)
            .child(shown_text(self.0, cx))
    }
}
