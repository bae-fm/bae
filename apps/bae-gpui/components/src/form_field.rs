use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled,
};

use crate::FieldNote;

pub struct GpuiFormField;

impl GpuiFormField {
    pub fn element(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        control: impl IntoElement,
        note: Option<FieldNote>,
        theme: GpuiTheme,
        cx: &App,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shown_text(label, cx)),
            )
            .child(control)
            .when_some(note, |view, note| view.child(note.element("note", theme, cx)))
    }
}
