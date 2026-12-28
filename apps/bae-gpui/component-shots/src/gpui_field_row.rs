use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiRow,
};
use bae_gpui_components::{BoxRow, FieldNote, FieldRowLabel, GpuiBox, GpuiFieldRow, GpuiTextField};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    Field,
    Note,
    ControlAfter,
    NoLabel,
    TextAligned,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.field-row.field", |w, cx| draw(State::Field, w, cx)),
    component("gpui.component.field-row.note", |w, cx| draw(State::Note, w, cx)),
    component("gpui.component.field-row.control-after", |w, cx| draw(State::ControlAfter, w, cx)),
    component("gpui.component.field-row.no-label", |w, cx| draw(State::NoLabel, w, cx)),
    component("gpui.component.field-row.text-aligned", |w, cx| draw(State::TextAligned, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let direction = TextDirection::LeftToRight;
    let options = EditorOptions {
        id: "name".into(),
        label: "Name".into(),
        placeholder: "".into(),
        input: InputKind::Text,
    };
    let window_theme = GpuiWindowTheme::fixed(theme, cx);
    let strings = crate::gpui_presentations::strings(window, cx);
    let editor =
        BoxedField::editor(options, "Home music".to_owned(), strings, window_theme, window, cx);
    editor.update(cx, |editor, _| editor.freeze_caret());
    let note = matches!(state, State::Note)
        .then(|| FieldNote::Note("People in this library see this name.".into()));
    let field = GpuiTextField { label: None, editor, note }.element(None, direction, theme, cx);
    let label = match state {
        State::NoLabel => FieldRowLabel::Hidden,
        State::TextAligned => FieldRowLabel::Aligned,
        State::Field | State::Note | State::ControlAfter => {
            FieldRowLabel::Shown { text: "Name".into(), width: px(90.) }
        }
    };
    let after = matches!(state, State::ControlAfter).then(|| {
        let focus = cx.focus_handle();
        GpuiButton::new(ButtonKind::FieldAction, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new("set-up", "Set up", &focus),
                theme,
                ButtonAction::Press,
                |_, _| {},
                cx,
            )
    });
    let row = GpuiFieldRow { label, field, after }.element(direction, theme, cx);
    let mut rows = Vec::new();
    if matches!(state, State::TextAligned) {
        rows.push(BoxRow::Row(Box::new(GpuiRow::new("Home music"))));
    }
    rows.push(BoxRow::Control(row.into_any_element()));
    preview(GpuiBox { rows, empty: None }.element(theme, &look.strings(), window, cx))
}
