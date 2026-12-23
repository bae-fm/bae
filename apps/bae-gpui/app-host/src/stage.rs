//! A test window of one drawing, and what a drawing in it asks for.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    div, AnyElement, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowAppearance,
};

use crate::FakeApp;

/// A window of one drawing, for a component that its caller draws as a value.
struct Stage<F: 'static>(F);

impl<F: Fn(&mut Window, &mut App) -> AnyElement + 'static> Render for Stage<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let drawing = (self.0)(window, cx);
        ViewWorkCounter::root(div().size_full().child(drawing), cx)
    }
}

pub async fn stage(
    app: &FakeApp,
    draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> HarnessWindow {
    let opening =
        app.cx.update(|cx| cx.open_window(Default::default(), |_, cx| cx.new(|_| Stage(draw))));
    app.cx.run_until_parked();
    let mut window = HarnessWindow::new(opening.await.unwrap().into(), &app.cx);
    window.set_viewport();
    app.cx.run_until_parked();
    window
}

pub fn close(mut window: HarnessWindow) {
    window.visual.update(|window, _| window.remove_window());
}

pub fn theme() -> GpuiTheme {
    GpuiTheme::resolve(Default::default(), WindowAppearance::Light)
}

/// What the person's presses asked for, in order.
#[derive(Clone, Default)]
pub struct Asked(Rc<RefCell<Vec<&'static str>>>);

impl Asked {
    pub fn press(&self, what: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
        let asked = self.clone();
        move |_, _| asked.0.borrow_mut().push(what)
    }

    pub fn take(&self) -> Vec<&'static str> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}
