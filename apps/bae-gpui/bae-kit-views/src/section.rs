use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ParentElement, SharedString, Styled,
};

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};

use crate::shot_elements::shown_text;

/// A settings section in reading order.
pub struct GpuiSection {
    pub eyebrow: Option<AnyElement>,
    pub title: Option<SharedString>,
    pub content: AnyElement,
    /// What the section says under its content, such as a note or a notice.
    pub footer: Option<AnyElement>,
}

impl GpuiSection {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> Div {
        div()
            .flex()
            .flex_col()
            .children(self.eyebrow)
            .when_some(self.title, |section, title| {
                section.child(
                    GpuiThemeTextStyle::STRONG
                        .styled_div(true)
                        .px(ThemeSpace::INLINE)
                        .mb(ThemeSpace::COMPACT)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shown_text(title, cx)),
                )
            })
            .child(self.content)
            .when_some(self.footer, |section, footer| {
                section.child(div().mt(ThemeSpace::COMPACT).child(footer))
            })
    }
}
