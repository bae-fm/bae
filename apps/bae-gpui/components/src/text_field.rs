use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use bae_gpui_form_fields::TextEditor;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Entity, IntoElement, ParentElement, Pixels,
    SharedString, Styled,
};

use crate::FieldNote;

pub struct GpuiTextField {
    pub label: Option<SharedString>,
    pub editor: Entity<TextEditor>,
    pub note: Option<FieldNote>,
}

impl GpuiTextField {
    pub fn element(
        self,
        width: Option<Pixels>,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let editor = self.editor.read(cx);
        let enabled = editor.enabled();
        let field_height = editor.height();
        let id = ("field-note", self.editor.entity_id().as_u64());
        let note = self.note.map(|note| note.element(id, theme, cx).into_any_element());
        let field = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(self.editor)
            .when_some(note, |view, note| {
                // The note starts where the field's text does and runs to the field's end.
                let inset = ThemeSpace::FIELD_INSET;
                let note = match direction.is_rtl() {
                    true => div().pr(inset).child(note),
                    false => div().pl(inset).child(note),
                };
                view.child(note)
            });
        direction
            .row(div())
            .items_start()
            .gap(ThemeSpace::GROUP)
            .when_some(self.label, |view, label| {
                view.child(
                    GpuiThemeTextStyle::BODY
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                        .flex()
                        .items_center()
                        .h(field_height)
                        .flex_none()
                        .when(direction.is_rtl(), Styled::justify_start)
                        .when(!direction.is_rtl(), Styled::justify_end)
                        .when(!enabled, |label| label.opacity(ThemeOpacity::OFF))
                        .when_some(width, |label, width| label.w(width))
                        .child(shown_text(label, cx)),
                )
            })
            .child(field)
            .into_any_element()
    }
}
