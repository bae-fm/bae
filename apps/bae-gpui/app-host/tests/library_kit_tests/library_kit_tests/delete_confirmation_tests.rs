use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AlertRequest, Presentations};
use bae_gpui_library_kit::{delete_album_confirmation, delete_release_confirmation};
use gpui::{
    div, App, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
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

type Confirmation = fn(&Strings, Box<dyn Fn(&mut Window, &mut App)>) -> AlertRequest;

/// Ask with `confirmation`, press the alert's button `answer`, and count the deletes.
async fn deletes_on(confirmation: Confirmation, answer: &'static str) -> usize {
    let mut window = LayerWindow::open("en-US", |parts, _, _| Alerts(parts.stack.clone())).await;
    let deleted = Rc::new(Cell::new(0));
    let count = deleted.clone();
    window.component.update("Ask before deleting", |alerts, window, cx| {
        let request = confirmation(&english(), Box::new(move |_, _| count.set(count.get() + 1)));
        alerts.0.update(cx, |stack, cx| {
            stack.open_alert(request, window, cx);
        });
    });
    window.input("Answer the alert", 2, "The alert closes", |input| input.click(answer));
    window.close();
    deleted.get()
}

#[gpui::test]
async fn delete_album_runs_the_delete_once(_cx: &mut TestAppContext) {
    let ask: Confirmation = |strings, delete| delete_album_confirmation(strings, delete);
    assert_eq!(deletes_on(ask, "alert-answer-0").await, 1);
}

#[gpui::test]
async fn delete_release_runs_the_delete_once(_cx: &mut TestAppContext) {
    let ask: Confirmation = |strings, delete| delete_release_confirmation(strings, delete);
    assert_eq!(deletes_on(ask, "alert-answer-0").await, 1);
}

#[gpui::test]
async fn cancel_deletes_nothing(_cx: &mut TestAppContext) {
    let ask: Confirmation = |strings, delete| delete_album_confirmation(strings, delete);
    assert_eq!(deletes_on(ask, "alert-answer-1").await, 0);
}
