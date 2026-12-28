use std::time::Duration;

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiSpinner, MotionSettings};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, IntoElement, ParentElement, Render,
    TestAppContext, Window,
};

use super::{mount, theme};
use crate::painted_scene::{Painted, Painter};
use crate::test_strings::english;
use crate::FakeApp;

struct SpinnerFixture {
    shown: bool,
    label: Option<Strings>,
}

impl Render for SpinnerFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let root = div().when(self.shown, |root| {
            let spinner = match &self.label {
                Some(strings) => GpuiSpinner::unnamed(strings, theme()),
                None => GpuiSpinner::new("Reading audio…", theme()),
            };
            root.child(spinner)
        });
        ViewWorkCounter::root(root, cx)
    }
}

fn advance(app: &FakeApp, elapsed: u64) {
    app.cx.executor().advance_clock(Duration::from_millis(elapsed));
    app.cx.run_until_parked();
}

/// What a window paints of a spinner under a fixed clock or not.
fn painted_spinner(fixed: bool) -> Painted {
    let mut painter = Painter::new();
    painter.cx.update(|cx| {
        cx.set_reduce_motion(false);
        let motion = MotionSettings::default();
        motion.set_fixed(fixed, cx);
        cx.set_global(motion);
    });
    painter.paint(|_, cx| cx.new(|_| SpinnerFixture { shown: true, label: None }))
}

/// A window with a spinner renders its view once while it waits: the window turns the spokes it
/// painted. With reduced motion the view draws again at each step.
#[gpui::test]
async fn turns_in_a_window_whatever_the_transaction(_cx: &mut TestAppContext) {
    assert!(painted_spinner(false).moves());

    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        ViewWorkCounter::install(cx)
    });
    let (_, mut input) =
        mount(&app, 220., 40., |_, cx| cx.new(|_| SpinnerFixture { shown: true, label: None }))
            .await;
    counter.take();
    for _ in 0..8 {
        advance(&app, 100);
        let callbacks = input.visual.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(callbacks, 0, "the spinner asks for no frame");
        app.cx.run_until_parked();
    }
    WorkBudget::discrete("Turn a spinner")
        .allow_draws(0, "The window turns the spokes it painted")
        .check(&counter.take())
        .unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn steps_with_reduced_motion(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(true);
        ViewWorkCounter::install(cx)
    });
    let (handle, mut input) =
        mount(&app, 220., 40., |_, cx| cx.new(|_| SpinnerFixture { shown: true, label: None }))
            .await;
    counter.take();
    for _ in 0..8 {
        advance(&app, 299);
        assert!(counter.take().is_empty());
        advance(&app, 1);
        assert_eq!(counter.take()[&handle.window_id()].draws, 1);
    }
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn stops_when_it_leaves_the_window_and_starts_when_a_window_takes_it_back(
    _cx: &mut TestAppContext,
) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    // Only with reduced motion does the spinner keep a timer of its own to stop.
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(true);
        ViewWorkCounter::install(cx)
    });
    let (handle, mut input) =
        mount(&app, 220., 40., |_, cx| cx.new(|_| SpinnerFixture { shown: true, label: None }))
            .await;
    app.cx
        .update(|cx| {
            handle.update(cx, |root, _, cx| {
                root.shown = false;
                cx.notify();
            })
        })
        .unwrap();
    app.settle().unwrap();
    counter.take();
    advance(&app, 300);
    assert!(counter.take().is_empty());
    app.cx
        .update(|cx| {
            handle.update(cx, |root, _, cx| {
                root.shown = true;
                cx.notify();
            })
        })
        .unwrap();
    app.settle().unwrap();
    counter.take();
    advance(&app, 300);
    assert_eq!(counter.take()[&handle.window_id()].draws, 1);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn holds_still_in_a_window_that_holds_spinners_still(_cx: &mut TestAppContext) {
    let held = painted_spinner(true);
    assert!(!held.moves());
    assert_eq!(
        held.sprites.len(),
        painted_spinner(false).sprites.len(),
        "the spokes show all the same"
    );

    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let motion = MotionSettings::default();
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(true);
        ViewWorkCounter::install(cx)
    });
    app.cx.update(|cx| cx.set_global(motion.clone()));
    let (handle, mut input) = mount(&app, 220., 40., |_, cx| {
        cx.new(|_| SpinnerFixture { shown: true, label: Some(english()) })
    })
    .await;
    let draws_in_300_ms = || {
        counter.take();
        advance(&app, 300);
        counter.take().get(&handle.window_id()).map_or(0, |work| work.draws)
    };
    assert_eq!(draws_in_300_ms(), 1);

    app.cx.update(|cx| motion.set_fixed(true, cx));
    assert_eq!(draws_in_300_ms(), 0);

    app.cx.update(|cx| motion.set_fixed(false, cx));
    assert_eq!(draws_in_300_ms(), 1);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
