//! Keyboard actions shared by the desktop views.

use gpui::{actions, App, Div, ElementId, FocusHandle, InteractiveElement, KeyBinding, Window};

use crate::PRESENTED_CONTEXT;

actions!(
    bae,
    [FocusNext, FocusPrevious, CloseWindow, ToggleWindowMaximized, ConfirmControl, Leaving]
);

/// The key context of a window's root, which a window's shortcuts name.
pub const WINDOW: &str = "BaeWindow";

/// Install the app's keyboard bindings.
pub fn bind_keys(cx: &mut App) {
    // A menu, a sheet and an alert keep the key that closes the window.
    let unpresented = format!("{WINDOW} && !{PRESENTED_CONTEXT}");
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, Some(WINDOW)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(WINDOW)),
        KeyBinding::new("ctrl-w", CloseWindow, Some(&unpresented)),
        KeyBinding::new("enter", ConfirmControl, Some(WINDOW)),
    ]);
}

/// The focus handle the window keeps for the control under `key` while it is drawn.
pub fn kept_focus(key: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state((key.into(), "focus"), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

/// Declare the view in `element` on its way out: its controls take no focus
/// from Tab, Shift-Tab or a presentation that closes.
pub fn leaving(element: Div) -> Div {
    // The window asks whether a control has a handler of this action above it,
    // and never dispatches the action.
    element.on_action(|_: &Leaving, _, _| {})
}

/// Whether `control` is in a view on its way out, as [`leaving`] declares.
pub(crate) fn is_leaving(control: &FocusHandle, window: &Window, cx: &App) -> bool {
    window.is_action_available_in(&Leaving, control, cx)
}

/// Route Tab and Shift-Tab through the window's registered tab stops.
pub fn window_root(element: Div, focus: &FocusHandle) -> Div {
    element
        .track_focus(focus)
        .key_context(WINDOW)
        .on_action(|_: &FocusNext, window, cx| {
            step(Window::focus_next, |to, window, cx| !is_leaving(to, window, cx), window, cx)
        })
        .on_action(|_: &FocusPrevious, window, cx| {
            step(Window::focus_prev, |to, window, cx| !is_leaving(to, window, cx), window, cx)
        })
}

/// Keep Tab and Shift-Tab among the controls inside `scope`, as a sheet does.
pub fn keep_tab_inside<E: InteractiveElement>(element: E, scope: &FocusHandle) -> E {
    let (next, previous) = (scope.clone(), scope.clone());
    element
        .on_action(move |_: &FocusNext, window, cx| {
            step(Window::focus_next, |to, window, _| next.contains(to, window), window, cx)
        })
        .on_action(move |_: &FocusPrevious, window, cx| {
            step(Window::focus_prev, |to, window, _| previous.contains(to, window), window, cx)
        })
}

/// Move the focus by `to_next` until it reaches a control that `takes` it.
/// When no tab stop does, the focus stays where it was.
pub(crate) fn step(
    to_next: fn(&mut Window, &mut App),
    takes: impl Fn(&FocusHandle, &Window, &App) -> bool,
    window: &mut Window,
    cx: &mut App,
) {
    let start = window.focused(cx);
    let mut passed = Vec::new();
    loop {
        to_next(window, cx);
        let Some(focused) = window.focused(cx) else { return };
        if takes(&focused, window, cx) {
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
