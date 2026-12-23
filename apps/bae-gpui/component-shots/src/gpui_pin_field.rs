use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_components::GpuiPinField;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Focusable, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    Resting,
    Focused,
    Error,
    ErrorSelected,
    Off,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.pin-field.empty", |w, cx| draw(4, "", State::Resting, w, cx)),
    component("gpui.component.pin-field.focused", |w, cx| draw(4, "48", State::Focused, w, cx)),
    component("gpui.component.pin-field.filled", |w, cx| draw(4, "4821", State::Resting, w, cx)),
    component("gpui.component.pin-field.error", |w, cx| draw(4, "4821", State::Error, w, cx)),
    component("gpui.component.pin-field.error-selected", |w, cx| {
        draw(4, "4821", State::ErrorSelected, w, cx)
    }),
    component("gpui.component.pin-field.off", |w, cx| draw(4, "4821", State::Off, w, cx)),
    component("gpui.component.pin-field.six-digits", |w, cx| {
        draw(6, "4821", State::Resting, w, cx)
    }),
];

fn draw(count: usize, value: &str, state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let field = GpuiPinField::new("pin", value.to_owned(), count, theme, &strings, window, cx);
    let invalid = matches!(state, State::Error | State::ErrorSelected);
    field.editor.update(cx, |editor, cx| {
        editor.freeze_caret();
        editor.set_invalid(invalid, cx);
        editor.set_enabled(!matches!(state, State::Off), window, cx);
        match state {
            State::Focused => editor.focus_handle(cx).focus(window, cx),
            State::ErrorSelected => editor.focus_and_select(window, cx),
            _ => {}
        }
    });
    let error = invalid.then(|| "That PIN did not match.".into());
    preview(field.element(error, look.theme(), cx))
}
