use bae_gpui_bae_kit::{BridgePlaybackValueState, BridgeRepeatMode};
use bae_gpui_bae_kit_services::{fixed_value, PlaybackSources};
use bae_gpui_bae_kit_views::MotionSettings;
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

use super::{nodes, open, paused, status, values, waiting, Transport};
use crate::{
    followed_stores::stopped_sources,
    painted_scene::{Painted, Painter},
};

/// What the transport paints in `state`, under a fixed clock when `fixed`.
fn painted(state: BridgePlaybackValueState, fixed: bool) -> Painted {
    let mut painter = Painter::new();
    painter.cx.update(|cx| {
        cx.set_reduce_motion(false);
        let motion = MotionSettings::default();
        motion.set_fixed(fixed, cx);
        cx.set_global(motion);
    });
    let sources = PlaybackSources {
        values: fixed_value(values(state)),
        queue_status: fixed_value(status(BridgeRepeatMode::Off)),
        ..stopped_sources()
    };
    painter.paint(|window, cx| {
        cx.new(|cx| {
            let reads = OwedAnswers::default();
            Transport::new(sources, &reads, OwedAnswers::default(), window, cx)
        })
    })
}

#[gpui::test]
async fn wait_turns_the_arc(_cx: &mut TestAppContext) {
    assert!(painted(waiting(), false).moves());

    let mut window = open(waiting(), BridgeRepeatMode::Off).await.window;
    window.app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        cx.refresh_windows();
    });
    window.app.settle().unwrap();
    // The window moves the arc it painted, so a frame of the turn draws and renders nothing.
    let turning = WorkBudget::discrete("A frame of the turning arc")
        .allow_draws(0, "the window moves the painted arc");
    let handle = window.window;
    window.app.counted(turning, |app| {
        app.cx.update(|cx| {
            handle.update(cx, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
        });
    });
    window.finish();

    let mut window = open(waiting(), BridgeRepeatMode::Off).await.window;
    let arcs = nodes(&mut window, "ProgressIndicator");
    assert_eq!(arcs, [("Downloading the track…".to_owned(), None)]);
    let read = window.input.read_in_order();
    let at = |label: &str| {
        read.iter()
            .position(|node| node["aria"]["label"] == label)
            .expect("a screen reader reads the node")
    };
    // A screen reader reads the arc before the button it turns round.
    assert!(at("Downloading the track…") < at("Pause"));
    window.finish();
}

#[test]
fn a_track_that_does_not_wait_shows_no_arc() {
    assert!(!painted(paused(), false).moves());
}

#[test]
fn fixed_clock_holds_the_arc() {
    let held = painted(waiting(), true);
    assert!(!held.moves());
    // The arc is painted all the same: one picture more than a transport that waits on nothing.
    let without = painted(paused(), true);
    assert_eq!(held.sprites.len(), without.sprites.len() + 1);
}
