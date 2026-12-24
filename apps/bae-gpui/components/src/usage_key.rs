use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{div, px, App, Div, Font, ParentElement, Rgba, SharedString, Styled, Window};

use crate::line_width::shaped_width;

/// One kind in a storage legend: its colour's dot, its name and its size.
pub struct GpuiUsageKey {
    pub color: Rgba,
    pub title: SharedString,
    pub size: SharedString,
}

impl GpuiUsageKey {
    pub fn element(self, theme: GpuiTheme, window: &Window, cx: &App) -> Div {
        let style = GpuiThemeTextStyle::DETAIL;
        // Each text's box is as wide as its glyphs. A box GPUI measures itself is rounded up to a
        // whole point, which adds up along a legend's row of keys.
        let words = |words: SharedString, font: Font| {
            let width = shaped_width(words.clone(), font.clone(), style.size, window);
            div().flex_none().w(width).font(font).child(shot_text(words, cx))
        };
        style
            .styled_div(true)
            .flex()
            .flex_none()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .whitespace_nowrap()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(div().size(px(8.)).flex_none().rounded_full().bg(self.color))
            .child(words(self.title, style.font()))
            .child(
                words(self.size, style.tabular_font())
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY)),
            )
    }
}
