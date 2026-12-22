use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ParentElement, SharedString, Styled,
};

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};

use crate::shot_elements::shot_text;

/// A settings section in reading order.
pub struct GpuiSection {
    pub eyebrow: Option<AnyElement>,
    pub title: Option<SharedString>,
    pub content: AnyElement,
    pub footer: Option<SectionFooter>,
}

pub enum SectionFooter {
    Note(AnyElement),
    Block(AnyElement),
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
                        .child(shot_text(title, cx)),
                )
            })
            .child(self.content)
            .when_some(self.footer, |section, footer| {
                let (gap, content) = match footer {
                    SectionFooter::Note(content) => (ThemeSpace::COMPACT, content),
                    SectionFooter::Block(content) => {
                        (ThemeSpace::GROUP + ThemeSpace::LINE, content)
                    }
                };
                section.child(div().mt(gap).child(content))
            })
    }
}
