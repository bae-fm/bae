//! Keyboard actions shared by the desktop views.

use gpui::{actions, App, Div, FocusHandle, InteractiveElement, KeyBinding, Window};

actions!(
    bae,
    [FocusNext, FocusPrevious, CloseWindow, ToggleWindowMaximized, ConfirmControl, Leaving]
);

const WINDOW: &str = "BaeWindow";

/// Install the app's keyboard bindings.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, Some(WINDOW)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(WINDOW)),
        KeyBinding::new("ctrl-w", CloseWindow, Some(WINDOW)),
        KeyBinding::new("enter", ConfirmControl, Some(WINDOW)),
    ]);
}

/// Declare the view in `element` on its way out: Tab and Shift-Tab pass over
/// its controls.
pub fn leaving(element: Div) -> Div {
    // The window asks whether a control has a handler of this action above it,
    // and never dispatches the action.
    element.on_action(|_: &Leaving, _, _| {})
}

/// Route Tab and Shift-Tab through the window's registered tab stops.
pub fn window_root(element: Div, focus: &FocusHandle) -> Div {
    element
        .track_focus(focus)
        .key_context(WINDOW)
        .on_action(|_: &FocusNext, window, cx| step(Window::focus_next, window, cx))
        .on_action(|_: &FocusPrevious, window, cx| step(Window::focus_prev, window, cx))
}

/// Move the focus by `to_next` to a control that is not leaving. When each tab
/// stop is, the focus stays where it was.
fn step(to_next: fn(&mut Window, &mut App), window: &mut Window, cx: &mut App) {
    let start = window.focused(cx);
    let mut passed = Vec::new();
    loop {
        to_next(window, cx);
        let Some(focused) = window.focused(cx) else { return };
        if !window.is_action_available_in(&Leaving, &focused, cx) {
            return;
        }
        if passed.contains(&focused) {
            break;
        }
        passed.push(focused);
    }
    match start {
        Some(start) => window.focus(&start, cx),
        None => window.blur(cx),
    }
}
