//! Keyboard actions shared by the desktop views.

use gpui::{actions, App, Div, FocusHandle, InteractiveElement, KeyBinding};

actions!(bae, [FocusNext, FocusPrevious, CloseWindow, ToggleWindowMaximized, ConfirmControl]);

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

/// Route Tab and Shift-Tab through the window's registered tab stops.
pub fn window_root(element: Div, focus: &FocusHandle) -> Div {
    element
        .track_focus(focus)
        .key_context(WINDOW)
        .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
        .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
}
