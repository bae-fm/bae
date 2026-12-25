//! The now-playing card's strip along the playing track's line.

use std::{cell::Cell, rc::Rc, time::Duration};

use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences, line_clock::LineNow, theme::GpuiWindowTheme,
    BridgePlaybackTimeline, BridgeTimelinePoint,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, OwedAnswers};
use bae_gpui_playback_panes::GpuiProgressStrip;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext,
    Window,
};

use crate::{
    component_window::ComponentWindow,
    followed_stores::{follow_playback, no_failure, stopped_sources, Followed},
    test_strings::english,
    FakeApp,
};

/// The clock the test's lines are measured on, at the start.
const START: i64 = 1_000_000;

/// A strip over a playback store that the test gives its lines.
pub(super) struct Strip {
    followed: Followed,
    strip: Entity<GpuiProgressStrip>,
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().w_full().child(self.strip.clone()), cx)
    }
}

pub(super) async fn open(clock: Rc<Cell<i64>>) -> ComponentWindow<Strip> {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let settings = crate::settings_directory();
    let preferences = GpuiAppearancePreferences::open(settings.path());
    app.cx.update(|cx| cx.set_global(preferences));
    ComponentWindow::open_in(app, move |window, cx| {
        let followed = follow_playback(
            stopped_sources(),
            &OwedAnswers::default(),
            &UnansweredCount::default(),
            no_failure,
            cx,
        );
        let (strings, theme) = (english().into_entity(cx), GpuiWindowTheme::observe(window, cx));
        let now: LineNow = Rc::new(move || clock.get());
        let store = followed.stores.playback.clone();
        let report = Rc::new(|bug: &str| panic!("{bug}"));
        let strip = cx.new(|cx| GpuiProgressStrip::new(&store, now, strings, theme, report, cx));
        Strip { followed, strip }
    })
    .await
}

/// Core says the playing track is `position_ms` into its three minutes.
fn follow(window: &mut ComponentWindow<Strip>, position_ms: i64, moving: bool, seeks: u64) {
    let timeline = BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: "track".into(),
            position_ms,
            duration_ms: Some(180_000),
            moving,
            at_ms: START,
            seeks,
        }),
        preview: None,
    };
    let handle = window.window;
    window.app.cx.update(|cx| {
        handle
            .update(cx, |strip, _, cx| {
                let store = strip.followed.stores.playback.clone();
                store.update(cx, |store, cx| store.apply_timeline(timeline, cx));
            })
            .unwrap();
    });
    window.app.settle().unwrap();
}

/// The elapsed time the strip paints.
pub(super) fn elapsed(window: &mut ComponentWindow<Strip>) -> Vec<String> {
    window.input.painted_words()
}

/// The percent of the track the strip's bar says it has filled.
pub(super) fn filled(window: &mut ComponentWindow<Strip>) -> Option<String> {
    window.input.activate_accessibility();
    // A moving line's frames never settle.
    window.app.cx.run_until_parked();
    let bar = window
        .input
        .read_in_order()
        .into_iter()
        .find(|node| node["aria"]["label"] == "Playback position")
        .expect("a screen reader reads the strip");
    bar["aria"]["numeric_value"].as_f64().map(|percent| percent.round().to_string())
}

#[gpui::test]
async fn strip_follows_the_line(_cx: &mut TestAppContext) {
    let clock = Rc::new(Cell::new(START));
    let mut window = open(clock.clone()).await;
    follow(&mut window, 45_000, true, 0);
    assert_eq!(elapsed(&mut window), ["0:45"]);
    assert_eq!(filled(&mut window).as_deref(), Some("25"));

    // Under reduced motion the bar stands where its line started, so the motion goes on
    // here. The bar samples the line at each display frame.
    window.app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        cx.refresh_windows();
    });
    clock.set(START + 1_000);
    window.app.cx.executor().advance_clock(Duration::from_secs(1));
    window.app.cx.run_until_parked();
    window.input.visual.update(|window, cx| window.simulate_next_frame(cx));
    window.app.cx.run_until_parked();
    assert_eq!(elapsed(&mut window), ["0:46"]);
    assert_eq!(filled(&mut window).as_deref(), Some("26"));

    follow(&mut window, 92_000, false, 1);
    assert_eq!(elapsed(&mut window), ["1:32"]);
    // A line that stands asks for no draw, however long it stands.
    let standing = WorkBudget::discrete("A standing strip").allow_draws(0, "the line stands");
    clock.set(START + 60_000);
    window
        .counted(standing, |input| input.visual.executor().advance_clock(Duration::from_secs(60)));
    assert_eq!(filled(&mut window).as_deref(), Some("51"));
    window.finish();
}
