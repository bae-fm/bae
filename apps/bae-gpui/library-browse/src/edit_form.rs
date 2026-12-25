//! The person editor's form.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use gpui::{AnyElement, App, IntoElement, ParentElement, RenderOnce, Styled, Window};

/// The person editor's form: its fields, section labels and buttons in a column.
#[derive(IntoElement)]
pub struct GpuiEditForm {
    pub rows: Vec<AnyElement>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiEditForm {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::FIELD_INSET)
            .pt(ThemeSpace::INLINE)
            .px(ThemeSpace::SECTION)
            .pb(ThemeSpace::EDGE)
            .text_align(window.text_start())
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(self.rows)
    }
}
