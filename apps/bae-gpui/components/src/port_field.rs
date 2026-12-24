use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, App, AppContext, Context, Entity, IntoElement, ParentElement, SharedString, Styled,
    Task, TextRun, Window,
};

use crate::CommittedTextField;

pub struct GpuiPortField;

impl GpuiPortField {
    pub fn draft(
        id: impl Into<SharedString>,
        value: String,
        theme: Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<TextEditor> {
        let options = options(id, strings.read(cx));
        let editor = BoxedField::editor(options, value, theme, window, cx);
        editor.update(cx, |editor, cx| set_up(editor, strings, cx));
        editor
    }

    pub fn stored(
        id: impl Into<SharedString>,
        value: String,
        theme: Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        save: impl Fn(String, &mut Window, &mut App) -> Task<()> + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<CommittedTextField> {
        let options = options(id, strings.read(cx));
        cx.new(|cx| {
            let field = CommittedTextField::new(options, value, theme, save, window, cx);
            field.editor().update(cx, |editor, cx| set_up(editor, strings, cx));
            field
        })
    }

    pub fn element(field: impl IntoElement, window: &Window) -> impl IntoElement {
        let style = GpuiThemeTextStyle::BODY;
        let run =
            TextRun { len: 5, font: GpuiThemeTextStyle::BODY.tabular_font(), ..TextRun::default() };
        let digits = window.text_system().shape_line("00000".into(), style.size, &[run], None);
        div()
            .flex_none()
            .w(digits.width().ceil() + ThemeSpace::FIELD_INSET * 2. + px(4.))
            .child(field)
    }
}

/// Gives a port field's editor its digits' font, and its name in each language the app turns to.
fn set_up(editor: &mut TextEditor, strings: &Entity<Strings>, cx: &mut Context<TextEditor>) {
    editor.set_font(GpuiThemeTextStyle::BODY.tabular_font());
    cx.observe(strings, |editor, strings, cx| {
        editor.set_words(label(strings.read(cx)), SharedString::default(), cx)
    })
    .detach();
}

fn label(strings: &Strings) -> SharedString {
    text!(strings, Localizable, "Port").into()
}

fn options(id: impl Into<SharedString>, strings: &Strings) -> EditorOptions {
    EditorOptions {
        id: id.into(),
        label: label(strings),
        placeholder: SharedString::default(),
        input: InputKind::Digits(5),
    }
}
