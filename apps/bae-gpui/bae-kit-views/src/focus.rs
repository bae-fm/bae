//! Keyboard focus and actions shared by the desktop views.

use gpui::{
    actions, App, Div, FocusHandle, Hsla, InteractiveElement, KeyBinding, MouseDownEvent, Styled,
    WeakFocusHandle, Window,
};

mod list;
mod radio;

pub use list::ListFocus;
pub use radio::{radio_group, RadioOption};

actions!(
    bae,
    [
        FocusNext,
        FocusPrevious,
        CloseWindow,
        CancelPresentation,
        ConfirmPresentation,
        FocusLibrarySearch,
    ]
);

/// The key context on the window's root.
pub const WINDOW: &str = "BaeWindow";
/// The key context on the view that can focus Library search.
pub const LIBRARY: &str = "BaeLibrary";
/// The key context on the element that receives text input.
pub const EDITOR: &str = "BaeEditor";
/// The key context on the top menu or sheet.
pub const PRESENTATION: &str = "BaePresentation";

/// Install the app's bindings on its GPUI context.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, Some(WINDOW)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(WINDOW)),
        KeyBinding::new("ctrl-w", CloseWindow, Some("BaeWindow && !BaePresentation")),
        KeyBinding::new("escape", CancelPresentation, Some(PRESENTATION)),
        KeyBinding::new("enter", ConfirmPresentation, Some(PRESENTATION)),
        KeyBinding::new(
            "/",
            FocusLibrarySearch,
            Some("BaeLibrary && !BaeEditor && !BaePresentation"),
        ),
    ]);
    radio::bind_keys(cx);
}

/// Direct Tab and Shift-Tab to GPUI's stops in visual order. A presentation
/// renders its stops while omitting the stops of the content it covers.
pub fn window_root(element: Div, focus: &FocusHandle) -> Div {
    element
        .track_focus(focus)
        .key_context(WINDOW)
        .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
        .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
}

/// Give an enabled control its own keyboard ring. The caller retains the
/// handle and sets its tab stop state, including for radio groups.
pub fn control<T: InteractiveElement + Styled>(element: T, focus: &FocusHandle, ring: Hsla) -> T {
    element
        .track_focus(focus)
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(move |style| style.border_color(ring))
}

/// Make a menu take the keyboard and consume an outside press.
pub fn menu(
    element: Div,
    scope: &FocusHandle,
    dismiss: impl Fn(&mut Window, &mut App) + Clone + 'static,
) -> Div {
    let dismiss_on_click = dismiss.clone();
    element
        .occlude()
        .track_focus(scope)
        .key_context(PRESENTATION)
        .on_action(move |_: &CancelPresentation, window, cx| dismiss(window, cx))
        .on_mouse_down_out(move |_, window, cx| {
            dismiss_on_click(window, cx);
            cx.stop_propagation();
        })
}

/// Give a sheet its own cancel and default actions. Install the default
/// handler only while its control is safe and enabled.
pub fn sheet(
    element: Div,
    scope: &FocusHandle,
    dismiss: impl Fn(&CancelPresentation, &mut Window, &mut App) + 'static,
) -> Div {
    element.occlude().track_focus(scope).key_context(PRESENTATION).on_action(dismiss)
}

/// Dismiss search in the capture phase and let the press reach its target.
pub fn dismiss_search_on_click_out(
    element: Div,
    dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    element.on_mouse_down_out(dismiss)
}

/// The focus to restore when a menu or sheet closes. Each presentation keeps
/// its own record so dismissing an inner presentation returns to its parent.
pub struct PresentationFocus {
    invoker: WeakFocusHandle,
}

impl PresentationFocus {
    /// Move focus into a presentation without retaining its invoker.
    pub fn enter(
        invoker: &FocusHandle,
        scope: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        window.focus(scope, cx);
        Self { invoker: invoker.downgrade() }
    }

    /// Restore the invoker if the parent still contains it. Otherwise focus
    /// the parent scope. Call after the parent has rendered if it was hidden.
    pub fn restore(self, parent: &FocusHandle, window: &mut Window, cx: &mut App) {
        let invoker = self.invoker.upgrade();
        let target =
            invoker.as_ref().filter(|invoker| parent.contains(invoker, window)).unwrap_or(parent);
        window.focus(target, cx);
    }
}
