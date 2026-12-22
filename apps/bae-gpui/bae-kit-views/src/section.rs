use gpui::{div, prelude::FluentBuilder, AnyElement, Div, ParentElement, Styled};

use bae_gpui_bae_kit::theme::ThemeSpace;

/// A settings section in reading order.
pub struct GpuiSection {
    pub eyebrow: Option<AnyElement>,
    pub header: Option<AnyElement>,
    pub content: AnyElement,
    pub footer: Option<SectionFooter>,
}

pub enum SectionFooter {
    Note(AnyElement),
    Block(AnyElement),
}

impl GpuiSection {
    pub fn element(self) -> Div {
        div()
            .flex()
            .flex_col()
            .children(self.eyebrow)
            .when_some(self.header, |section, header| {
                section.child(div().mb(ThemeSpace::COMPACT).child(header))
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
