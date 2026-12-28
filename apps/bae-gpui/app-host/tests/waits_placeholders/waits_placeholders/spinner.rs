use std::time::Duration;

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiSpinner, MotionSettings};
use bae_gpui_fake_core::FakeBridgeHost;
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, IntoElement, ParentElement, Render,
    TestAppContext, Window,
};

use super::{mount, theme};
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

async fn check_cadence(reduced: bool) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(|cx| {
        cx.set_reduce_motion(reduced);
        ViewWorkCounter::install(cx)
    });
    let (handle, mut input) =
        mount(&app, 220., 40., |_, cx| cx.new(|_| SpinnerFixture { shown: true, label: None }))
            .await;
    let interval = if reduced { 300 } else { 100 };
    counter.take();
    for _ in 0..8 {
        advance(&app, interval - 1);
        assert!(counter.take().is_empty());
        advance(&app, 1);
        let work = counter.take();
        assert_eq!(work[&handle.window_id()].draws, 1);
    }
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn turns_in_a_window_whatever_the_transaction(_cx: &mut TestAppContext) {
    check_cadence(false).await;
    check_cadence(true).await;
}

#[gpui::test]
async fn stops_when_it_leaves_the_window_and_starts_when_a_window_takes_it_back(
    _cx: &mut TestAppContext,
) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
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
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let motion = MotionSettings::default();
    let counter = app.cx.update(ViewWorkCounter::install);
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
