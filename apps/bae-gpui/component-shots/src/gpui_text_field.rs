use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_components::{FieldColumn, FieldNote, GpuiTextField};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Focusable, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    Resting,
    Focused,
    Selected,
    Empty,
    Note,
    Error,
    Off,
    Secret,
    LabelInside,
    Code,
    LabelColumn,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.text-field.resting", |w, cx| draw(State::Resting, w, cx)),
    component("gpui.component.text-field.focused", |w, cx| draw(State::Focused, w, cx)),
    component("gpui.component.text-field.selected", |w, cx| draw(State::Selected, w, cx)),
    component("gpui.component.text-field.empty", |w, cx| draw(State::Empty, w, cx)),
    component("gpui.component.text-field.note", |w, cx| draw(State::Note, w, cx)),
    component("gpui.component.text-field.error", |w, cx| draw(State::Error, w, cx)),
    component("gpui.component.text-field.off", |w, cx| draw(State::Off, w, cx)),
    component("gpui.component.text-field.secret", |w, cx| draw(State::Secret, w, cx)),
    component("gpui.component.text-field.label-inside", |w, cx| draw(State::LabelInside, w, cx)),
    component("gpui.component.text-field.code", |w, cx| draw(State::Code, w, cx)),
    component("gpui.component.text-field.label-column", |w, cx| draw(State::LabelColumn, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let label_inside = matches!(state, State::LabelInside);
    let value = if matches!(state, State::Empty | State::Error | State::LabelInside) {
        ""
    } else {
        "Home music"
    };
    let options = EditorOptions {
        id: "name".into(),
        label: "Name".into(),
        placeholder: if label_inside { "Name".into() } else { "".into() },
        input: match state {
            State::Code => InputKind::GroupedCode,
            State::Secret => InputKind::Secret,
            _ => InputKind::Text,
        },
    };
    let window_theme = GpuiWindowTheme::fixed(theme, cx);
    let strings = crate::gpui_presentations::strings(window, cx);
    let editor = BoxedField::editor(options, value.to_owned(), strings, window_theme, window, cx);
    editor.update(cx, |editor, cx| {
        editor.freeze_caret();
        editor.set_invalid(matches!(state, State::Error), cx);
        editor.set_enabled(!matches!(state, State::Off), window, cx);
        match state {
            State::Selected => editor.focus_and_select(window, cx),
            State::Focused => editor.focus_handle(cx).focus(window, cx),
            _ => {}
        }
    });
    let field = GpuiTextField {
        label: (!label_inside).then(|| "Name".into()),
        editor,
        note: match state {
            State::Note => Some(FieldNote::Note("People in this library see this name.".into())),
            State::Error => Some(FieldNote::Error("Enter a name.".into())),
            _ => None,
        },
    };
    preview(div().w_full().child(FieldColumn::element(
        vec![field],
        matches!(state, State::LabelColumn).then(|| px(90.)),
        ThemeSpace::RELATED,
        false,
        TextDirection::LeftToRight,
        theme,
        window,
        cx,
    )))
}
