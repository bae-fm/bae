use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::LibraryHome;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_library_kit::delete_album_confirmation;
use gpui::{
    div, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::{layer_window::LayerWindow, test_strings::english};

/// A view that draws the window's stack alone.
struct Alerts(Entity<Presentations>);

impl Render for Alerts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.0.clone()), cx)
    }
}

#[gpui::test]
async fn cancel_deletes_nothing(_cx: &mut TestAppContext) {
    let mut window = LayerWindow::open("en-US", |parts, _, _| Alerts(parts.stack.clone())).await;
    let deleted = Rc::new(Cell::new(0));
    let count = deleted.clone();
    window.component.update("Ask before deleting", |alerts, window, cx| {
        let delete = Box::new(move |_: &mut Window, _: &mut gpui::App| count.set(count.get() + 1));
        let request = delete_album_confirmation(&LibraryHome::Cloud, &english(), delete);
        alerts.0.update(cx, |stack, cx| {
            stack.open_alert(request, window, cx);
        });
    });
    window.input("Answer the alert", 2, "The alert closes", |input| input.click("alert-answer-1"));
    window.close();
    assert_eq!(deleted.get(), 0);
}
