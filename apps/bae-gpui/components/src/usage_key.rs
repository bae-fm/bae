use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{div, px, App, Div, ParentElement, Rgba, SharedString, Styled};

use crate::facts_grid::TABULAR;

/// One kind in a storage legend: its colour's dot, its name and its size.
pub struct GpuiUsageKey {
    pub color: Rgba,
    pub title: SharedString,
    pub size: SharedString,
}

impl GpuiUsageKey {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex()
            .flex_none()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .whitespace_nowrap()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(div().size(px(8.)).flex_none().rounded_full().bg(self.color))
            .child(shot_text(self.title, cx))
            .child(
                div()
                    .font_features(TABULAR.clone())
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(self.size, cx)),
            )
    }
}
