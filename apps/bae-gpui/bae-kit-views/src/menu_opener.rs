//! What a button that opens a menu keeps between draws.

use gpui::{App, ElementId, Entity, Window};

use crate::{AnchorBounds, MenuRequest, PresentationId, Presentations};

/// A button's place in the window and the menu it opened, as one draw of the button reads them.
#[derive(Clone)]
pub struct MenuOpener {
    anchor: AnchorBounds,
    open: Entity<Option<PresentationId>>,
    stack: Entity<Presentations>,
    /// Whether the menu was open at this draw, which the button shows.
    shows_open: bool,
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
        let shows_open = open.read(cx).is_some_and(|id| stack.read(cx).is_open(id));
        Self { anchor, open, stack: stack.clone(), shows_open }
    }

    pub fn anchor(&self) -> &AnchorBounds {
        &self.anchor
    }

    /// Whether the button shows its menu open.
    pub fn is_open(&self) -> bool {
        self.shows_open
    }

    /// The button's press: opens the menu that `request` builds from the button's bounds when
    /// the button shows it closed, and closes it when the button shows it open. Returns the
    /// menu that this press opened.
    pub fn press(
        &self,
        request: impl FnOnce(gpui::Bounds<gpui::Pixels>, &mut App) -> MenuRequest,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<PresentationId> {
        let opened = *self.open.read(cx);
        let open = !self.shows_open;
        if !self.stack.update(cx, |stack, cx| stack.set_open(opened, open, window, cx)) {
            return None;
        }
        let request = request(self.anchor.get(), cx);
        let id = self.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx));
        self.open.update(cx, |open, cx| {
            *open = id;
            cx.notify();
        });
        id
    }
}
