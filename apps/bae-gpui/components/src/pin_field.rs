use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::GpuiErrorLine;
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use gpui::{
    div, prelude::FluentBuilder, App, AppContext, Entity, IntoElement, ParentElement, SharedString,
    Styled, Window,
};

pub struct GpuiPinField {
    pub editor: Entity<TextEditor>,
}

impl GpuiPinField {
    pub fn new(
        id: impl Into<SharedString>,
        value: String,
        count: usize,
        theme: Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let options = EditorOptions {
            id: id.into(),
            label: text!(strings.read(cx), Localizable, "PIN").into(),
            placeholder: SharedString::default(),
            input: InputKind::Digits(count),
        };
        let strings = strings.clone();
        let editor = cx.new(|cx| {
            let mut editor = TextEditor::new(options, value, strings, theme, window, cx);
            editor.set_pin_cells();
            editor
        });
        Self { editor }
    }

    pub fn element(
        &self,
        error: Option<SharedString>,
        theme: GpuiTheme,
        cx: &App,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(ThemeSpace::INLINE)
            .child(self.editor.clone())
            .when_some(error, |view, message| {
                view.child(GpuiErrorLine::element(
                    ("pin-error", self.editor.entity_id().as_u64()),
                    message,
                    theme,
                    cx,
                ))
            })
    }
}
