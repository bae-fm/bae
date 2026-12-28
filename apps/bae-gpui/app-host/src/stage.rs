//! A test window of one drawing, and what a drawing in it asks for.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiWindowTheme};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_test_support::test_strings::english;
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, Styled, Window, WindowAppearance,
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

/// A window whose root draws over its content the stack that opens its menus,
/// sheets and alerts.
struct Stacked<F: 'static> {
    stack: Entity<Presentations>,
    root: FocusHandle,
    draw: F,
}

impl<F: Fn(&Entity<Presentations>, &mut Window, &mut App) -> AnyElement + 'static> Render
    for Stacked<F>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let drawing = (self.draw)(&self.stack, window, cx);
        let content = div().size_full().relative().child(drawing).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

pub async fn stacked(
    app: &FakeApp,
    draw: impl Fn(&Entity<Presentations>, &mut Window, &mut App) -> AnyElement + 'static,
) -> (HarnessWindow, Entity<Presentations>) {
    let opening = app.cx.update(|cx| {
        cx.open_window(Default::default(), |window, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), window_theme, strings, true, window, cx)
            });
            cx.new(|_| Stacked { stack, root, draw })
        })
    });
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let stack = app
        .cx
        .update(|cx| handle.update(cx, |stacked, _, _| stacked.stack.clone()))
        .expect("the window is open");
    let mut window = HarnessWindow::new(handle.into(), &app.cx);
    window.set_viewport();
    window.visual.update(|window, _| window.activate_window());
    app.cx.run_until_parked();
    (window, stack)
}
