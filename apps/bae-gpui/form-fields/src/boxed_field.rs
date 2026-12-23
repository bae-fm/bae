use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, GpuiWindowTheme};
use gpui::{App, AppContext, Entity, Window};

use crate::{EditorOptions, FieldChrome, InputKind, TextEditor};

pub struct BoxedField;

impl BoxedField {
    pub fn editor(
        options: EditorOptions,
        value: String,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<TextEditor> {
        let input = options.input;
        cx.new(|cx| {
            let mut editor = TextEditor::new(options, value, theme, window, cx);
            let chrome = match input {
                InputKind::Multiline | InputKind::GroupedCode => FieldChrome::Multiline,
                _ => FieldChrome::Boxed,
            };
            editor.set_chrome(chrome);
            if input == InputKind::GroupedCode {
                editor.set_text_style(GpuiThemeTextStyle::MONO);
            }
            editor
        })
    }
}
