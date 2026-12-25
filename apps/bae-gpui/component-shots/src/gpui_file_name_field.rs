use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::{BoxRow, FileNameAdd, FileNameNote, GpuiBox, GpuiFileNameField};
use bae_gpui_form_fields::{BoxedField, ChipValue, EditorOptions, FieldPiece, InputKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::strings,
    scenes::{component, preview, ComponentDraw},
};

#[derive(Clone, Copy)]
enum State {
    FileName,
    TypedText,
    Error,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.file-name-field.file-name", |w, cx| draw(State::FileName, w, cx)),
    component("gpui.component.file-name-field.typed-text", |w, cx| draw(State::TypedText, w, cx)),
    component("gpui.component.file-name-field.error", |w, cx| draw(State::Error, w, cx)),
];

/// The chips of the preview's field: the values of a file name, in the order of its *Add:* row
/// once the pattern's two are placed.
const VALUES: [(&str, &str); 8] = [
    ("trackNumber", "Track №"),
    ("title", "Title"),
    ("artist", "Artist"),
    ("album", "Album"),
    ("albumYear", "Album year"),
    ("releaseYear", "Release year"),
    ("discNumber", "Disc №"),
    ("trackTotal", "Track total"),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let between = match state {
        State::FileName => " ",
        State::TypedText => " - ",
        State::Error => " / ",
    };
    let pattern = [FieldPiece::Chip(0), FieldPiece::Text(between.into()), FieldPiece::Chip(1)];
    let note = match state {
        State::FileName => FileNameNote::Preview("04 Track title.flac".into()),
        State::TypedText => FileNameNote::Preview("04 - Track title.flac".into()),
        State::Error => FileNameNote::Error("A name cannot contain “/”.".into()),
    };
    let options = EditorOptions {
        id: "file-name".into(),
        label: "File name".into(),
        placeholder: "".into(),
        input: InputKind::Text,
    };
    let values = VALUES.iter().map(|&(kind, name)| ChipValue { kind, name: name.into() }).collect();
    let window_theme = GpuiWindowTheme::fixed(theme, cx);
    let editor = BoxedField::chips(options, values, strings(window, cx), window_theme, window, cx);
    editor.update(cx, |editor, cx| {
        editor.freeze_caret();
        editor.set_pieces(&pattern, window, cx);
        editor.set_invalid(matches!(state, State::Error), cx);
    });
    let add = VALUES[2..]
        .iter()
        .map(|&(kind, name)| {
            let focus = bae_gpui_bae_kit_views::focus::kept_focus(kind, window, cx);
            FileNameAdd { control: Control::new(kind, name, &focus), add: Rc::new(|_, _| ()) }
        })
        .collect();
    let strings = strings(window, cx);
    let strings = strings.read(cx);
    let field = GpuiFileNameField {
        id: "file-name",
        label: "File name".into(),
        field: editor.into_any_element(),
        note,
        add,
    }
    .element(theme, strings, cx);
    let rows = GpuiBox { rows: vec![BoxRow::Control(field)], empty: None };
    preview(div().w_full().child(rows.element(theme, strings, window, cx)))
}
