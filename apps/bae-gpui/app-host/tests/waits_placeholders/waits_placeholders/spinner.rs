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
    scope: MotionSettings,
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
            root.child(spinner.in_motion_scope(self.scope.clone()))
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
    let (handle, mut input) = mount(&app, 220., 40., |_, cx| {
        cx.new(|_| SpinnerFixture { scope: MotionSettings::default(), shown: true, label: None })
    })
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
    let (handle, mut input) = mount(&app, 220., 40., |_, cx| {
        cx.new(|_| SpinnerFixture { scope: MotionSettings::default(), shown: true, label: None })
    })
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

/// A spinner in the scope `nested` makes of a window's settings turns, then stops once the
/// window holds its spinners still if `fixed`, and turns once the window lets them go.
async fn check_fixed_scope(nested: impl FnOnce(&MotionSettings) -> MotionSettings, fixed: bool) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let parent = MotionSettings::default();
    let counter = app.cx.update(ViewWorkCounter::install);
    let scope = nested(&parent);
    let (handle, mut input) = mount(&app, 220., 40., |_, cx| {
        cx.new(|_| SpinnerFixture { scope, shown: true, label: Some(english()) })
    })
    .await;
    let draws_in_300_ms = || {
        counter.take();
        advance(&app, 300);
        counter.take().get(&handle.window_id()).map_or(0, |work| work.draws)
    };
    assert_eq!(draws_in_300_ms(), 1);

    app.cx.update(|cx| parent.set_fixed(true, cx));
    assert_eq!(draws_in_300_ms(), usize::from(!fixed));

    app.cx.update(|cx| parent.set_fixed(false, cx));
    assert_eq!(draws_in_300_ms(), 1);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn holds_still_in_a_window_that_holds_spinners_still(_cx: &mut TestAppContext) {
    check_fixed_scope(Clone::clone, true).await;
}

#[gpui::test]
async fn holds_still_in_a_child_window_of_a_window_that_holds_spinners_still(
    _cx: &mut TestAppContext,
) {
    check_fixed_scope(|parent| parent.child(None), true).await;
}

#[gpui::test]
async fn holds_still_in_a_sheet_of_a_window_that_holds_spinners_still(_cx: &mut TestAppContext) {
    check_fixed_scope(|parent| parent.child(None).child(None), true).await;
}

#[gpui::test]
async fn a_window_set_on_its_own_ignores_its_parent(_cx: &mut TestAppContext) {
    check_fixed_scope(|parent| parent.child(Some(false)), false).await;
}
