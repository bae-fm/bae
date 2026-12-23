use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, ThemeSpace},
};
use gpui::{div, AnyElement, App, Div, IntoElement, ParentElement, Styled};

use crate::GpuiFieldRow;

/// One part under a settings row.
pub enum NestedPart {
    Field(GpuiFieldRow),
    /// A notice or a paragraph, on the rows' edges.
    Content(AnyElement),
}

/// What belongs to the row above it in a settings box, such as a field under a
/// switch: the box draws no line between them.
pub struct GpuiNested {
    pub parts: Vec<NestedPart>,
}

impl GpuiNested {
    pub fn element(self, direction: TextDirection, theme: GpuiTheme, cx: &App) -> Div {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .pb(ThemeSpace::GROUP)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children(self.parts.into_iter().map(|part| match part {
                NestedPart::Field(row) => row.draw(true, direction, theme, cx).into_any_element(),
                NestedPart::Content(content) => {
                    div().px(ThemeSpace::GROUP).child(content).into_any_element()
                }
            }))
    }
}
