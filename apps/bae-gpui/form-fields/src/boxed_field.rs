use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiThemeTextStyle, GpuiWindowTheme},
};
use gpui::{App, AppContext, Entity, Window};

use crate::{ChipValue, EditorOptions, FieldChrome, InputKind, TextEditor};

pub struct BoxedField;

impl BoxedField {
    /// A field that draws `values` as chips among its typed text. Return ends its typing.
    pub fn chips(
        options: EditorOptions,
        values: Vec<ChipValue>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<TextEditor> {
        cx.new(|cx| {
            let mut editor = TextEditor::new(options, String::new(), strings, theme, window, cx);
            editor.set_chrome(FieldChrome::Multiline);
            editor.set_submit_handler();
            editor.set_chips(values, cx);
            editor
        })
    }

    pub fn editor(
        options: EditorOptions,
        value: String,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<TextEditor> {
        let input = options.input;
        cx.new(|cx| {
            let mut editor = TextEditor::new(options, value, strings, theme, window, cx);
            let chrome = match input {
                InputKind::GroupedCode => FieldChrome::Multiline,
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
