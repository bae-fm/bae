use std::rc::Rc;

use bae_gpui_app_host::{
    now_playing_window::{BarSetup, BarWindow, PLAYING_TRACK},
    view_stage::painted_parts,
};
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiTheme, BridgeLoadingTrack, BridgePlaybackValueState,
    BridgeRepeatMode,
};
use bae_gpui_bae_kit_views::MotionSettings;
use bae_gpui_fake_core::fake_current_track;
use bae_gpui_now_playing::GpuiTransport;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, IntoElement, Render, TestAppContext, Window};

use crate::{
    painted_scene::{Painted, Painter},
    test_strings::english,
};

/// The transport of a track that waits on storage, or of a paused one, which takes no press.
struct Still {
    waits_on_storage: bool,
    theme: GpuiTheme,
    strings: Entity<Strings>,
}

impl Render for Still {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        GpuiTransport {
            is_playing: self.waits_on_storage,
            waits_on_storage: self.waits_on_storage,
            shuffled: false,
            repeat_mode: Some(BridgeRepeatMode::Off),
            on_set_playing: Rc::new(|_, _, _| {}),
            on_next: Rc::new(|_, _| {}),
            on_previous: Rc::new(|_, _| {}),
            on_set_shuffle: Rc::new(|_, _, _| {}),
            on_set_repeat_mode: Rc::new(|_, _, _| {}),
            theme: self.theme,
            strings: self.strings.clone(),
        }
    }
}

/// What the transport paints while the track waits on storage or not, under a fixed clock when
/// `fixed`.
fn painted(waits_on_storage: bool, fixed: bool) -> Painted {
    let mut painter = Painter::new();
    painter.cx.update(|cx| {
        cx.set_reduce_motion(false);
        let motion = MotionSettings::default();
        motion.set_fixed(fixed, cx);
        cx.set_global(motion);
    });
    painter.paint(|window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        cx.new(|cx| Still { waits_on_storage, theme, strings: english().into_entity(cx) })
    })
}

/// The share of the waiting track that is here.
const HERE: (f64, f64) = (0., 0.08);

/// The bar on a track that waits on storage.
async fn waiting_bar() -> BarWindow {
    let state = BridgePlaybackValueState::Loading {
        track: BridgeLoadingTrack::Prepared { track: fake_current_track(PLAYING_TRACK) },
        waits_on_storage: true,
    };
    BarWindow::open(BarSetup { state, parts_here: Some(&[HERE]), ..Default::default() }).await
}

#[gpui::test]
async fn wait_turns_the_arc(_cx: &mut TestAppContext) {
    assert!(painted(true, false).moves());

    let mut stage = waiting_bar().await;
    stage.window.app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        cx.refresh_windows();
    });
    stage.window.app.settle().unwrap();
    // The window moves the arc it painted, so a frame of the turn draws and renders nothing.
    let turning = WorkBudget::discrete("A frame of the turning arc")
        .allow_draws(0, "the window moves the painted arc");
    let handle = stage.window.window;
    stage.window.app.counted(turning, |app| {
        app.cx.update(|cx| {
            handle.update(cx, |_, window, cx| window.simulate_next_frame(cx)).unwrap();
        });
    });
    stage.finish();

    let mut stage = waiting_bar().await;
    let arcs = stage.accessible("ProgressIndicator");
    assert_eq!(arcs, [("Downloading the track…".to_owned(), None)]);
    let read = stage.window.input.read_in_order();
    let at = |label: &str| {
        read.iter()
            .position(|node| node["aria"]["label"] == label)
            .expect("a screen reader reads the node")
    };
    // A screen reader reads the arc before the button it turns round.
    assert!(at("Downloading the track…") < at("Pause"));

    // The seek bar stays in the bar while the track waits.
    let input = &mut stage.window.input;
    let track = input.visual.debug_bounds("seek-bar-track").expect("the seek bar is in the bar");
    let theme = input
        .visual
        .update(|window, _| GpuiTheme::resolve(Default::default(), window.appearance()));
    let parts = painted_parts(input, theme, track.left(), track.size.width);
    let [(start, share)] = parts[..] else { panic!("one part is drawn, not {parts:?}") };
    assert!(start.abs() < 0.01 && (f64::from(share) - HERE.1).abs() < 0.01, "{parts:?}");
    stage.finish();
}

#[test]
fn a_track_that_does_not_wait_shows_no_arc() {
    assert!(!painted(false, false).moves());
}

#[test]
fn fixed_clock_holds_the_arc() {
    let held = painted(true, true);
    assert!(!held.moves());
    // The arc is painted all the same: one picture more than a transport that waits on nothing.
    let without = painted(false, true);
    assert_eq!(held.sprites.len(), without.sprites.len() + 1);
}
