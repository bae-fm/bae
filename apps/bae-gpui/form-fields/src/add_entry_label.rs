use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text};
use gpui::{App, IntoElement, ParentElement, SharedString, Styled};

pub struct AddEntryLabel;

impl AddEntryLabel {
    pub fn element(words: impl Into<SharedString>, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        let icon = symbol("add.svg", GpuiThemeIcon::SMALL.symbol_size(), theme.accent());
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .items_center()
            .gap(ThemeSpace::LINE)
            .text_color(theme.accent())
            .child(icon)
            .child(shown_text(words, cx))
    }
}
