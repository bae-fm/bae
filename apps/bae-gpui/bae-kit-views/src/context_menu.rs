//! The ways a row or a card opens its menu.

use gpui::{
    App, Entity, FocusHandle, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent,
    Stateful, Window,
};

use crate::{
    AnchorBounds, MenuEntry, MenuKind, MenuLines, MenuPlacement, MenuRequest, Presentations,
};

/// The menu of the thing a view stands for.
#[derive(Clone)]
pub struct ContextMenu {
    pub stack: Entity<Presentations>,
    /// The focus of the row or card, which gets the keys back.
    pub focus: FocusHandle,
    pub anchor: AnchorBounds,
    pub entries: MenuLines,
}

impl ContextMenu {
    /// Open the menu on a right click, the Menu key and Shift-F10. The view
    /// must track `self.focus` and draw `self.anchor`'s record.
    pub fn attach(self, view: Stateful<gpui::Div>) -> Stateful<gpui::Div> {
        let keys = self.clone();
        view.on_mouse_down(MouseButton::Right, move |event: &MouseDownEvent, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
            self.open(MenuPlacement::At(event.position), false, window, cx);
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let key = event.keystroke.key.as_str();
            let modifiers = event.keystroke.modifiers;
            let asks = (key == "menu" && !modifiers.modified())
                || (key == "f10" && modifiers.shift && !modifiers.control && !modifiers.alt);
            if asks && keys.focus.is_focused(window) {
                cx.stop_propagation();
                keys.open(MenuPlacement::Below(keys.anchor.get()), true, window, cx);
            }
        })
    }

    fn open(&self, placement: MenuPlacement, keyboard: bool, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus, cx);
        let entries = (self.entries)(cx);
        // A menu opened from the keyboard starts on its first line.
        let highlighted =
            keyboard.then(|| entries.iter().position(MenuEntry::is_choosable)).flatten();
        let request = MenuRequest { entries, kind: MenuKind::Menu, placement, highlighted };
        self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
    }
}
