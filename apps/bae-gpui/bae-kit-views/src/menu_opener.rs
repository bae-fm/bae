//! What a button that opens a menu keeps between draws.

use gpui::{App, ElementId, Entity, Window};

use crate::{AnchorBounds, MenuRequest, PresentationId, Presentations};

/// A button's place in the window and the menu it opened.
#[derive(Clone)]
pub struct MenuOpener {
    anchor: AnchorBounds,
    open: Entity<Option<PresentationId>>,
    stack: Entity<Presentations>,
}

impl MenuOpener {
    /// The state of the button `id` over `stack`.
    pub fn of(
        id: &ElementId,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let anchor = window
            .use_keyed_state((id.clone(), "menu-anchor"), cx, |_, _| AnchorBounds::default())
            .read(cx)
            .clone();
        let open =
            window.use_keyed_state((id.clone(), "menu-open"), cx, |_, _| None::<PresentationId>);
        Self { anchor, open, stack: stack.clone() }
    }

    pub fn anchor(&self) -> &AnchorBounds {
        &self.anchor
    }

    pub fn is_open(&self, cx: &App) -> bool {
        self.open.read(cx).is_some_and(|id| self.stack.read(cx).is_open(id))
    }

    /// The button's press: opens the menu that `request` builds from the button's bounds, or
    /// closes the button's menu while it is open.
    pub fn press(
        &self,
        request: impl FnOnce(gpui::Bounds<gpui::Pixels>, &mut App) -> MenuRequest,
        window: &mut Window,
        cx: &mut App,
    ) {
        let open = *self.open.read(cx);
        if self.stack.update(cx, |stack, cx| stack.close_if_open(open, window, cx)) {
            return;
        }
        let request = request(self.anchor.get(), cx);
        let id = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        self.open.update(cx, |open, cx| {
            *open = id;
            cx.notify();
        });
    }
}
