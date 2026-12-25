//! The sheet that plays one of a candidate's files before the import.

use std::{rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgePlaybackTimeline, BridgePreviewState, BridgePreviewTarget,
    BridgePreviewTimelinePoint,
};
use bae_gpui_bae_kit_services::{fixed_value, PlaybackSources};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_fake_core::{FakePreviewAudio, OwedAnswers, PullQueue, RecordedCall};
use bae_gpui_import_preview::GpuiPreviewOverlay;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    point, px, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, Modifiers,
    MouseButton, ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::{stage::theme, test_strings::english};
use bae_gpui_app_host::followed_stores::{follow_playback, no_failure, stopped_sources, Followed};

struct PreviewWindow {
    overlay: Entity<GpuiPreviewOverlay>,
    root: FocusHandle,
}

impl Render for PreviewWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = gpui::div().size_full().relative().child(self.overlay.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The overlay over a preview that plays, in a settled window.
struct Preview {
    line: OwedAnswers,
    states: Arc<PullQueue<BridgePreviewState>>,
    count: UnansweredCount,
    settling: Settling,
    counter: ViewWorkCounter,
    window: HarnessWindow,
    /// Keeps the store's reads running.
    _followed: Followed,
}

fn target() -> BridgePreviewTarget {
    BridgePreviewTarget {
        path: b"/music/Here/01 Low Tide Hours.flac".to_vec(),
        name: "01 Low Tide Hours.flac".into(),
        start_sample: 0,
        end_sample: None,
    }
}

impl Preview {
    fn open(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, counter) = cx.update(|cx| {
            cx.set_reduce_motion(true);
            focus::bind_keys(cx);
            (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx))
        });
        let states = PullQueue::new(&line, "subscribe_preview");
        states.owe(Ok(BridgePreviewState::Playing { target: target(), duration_ms: 120_000 }));
        let sources = PlaybackSources {
            preview: PulledValues::map(states.clone(), std::convert::identity),
            timeline: fixed_value(BridgePlaybackTimeline {
                library: None,
                preview: Some(BridgePreviewTimelinePoint {
                    target: target(),
                    position_ms: 30_000,
                    duration_ms: 120_000,
                    moving: false,
                    at_ms: 0,
                    seeks: 0,
                }),
            }),
            ..stopped_sources()
        };
        let followed = cx.update(|cx| follow_playback(sources, &line, &count, no_failure, cx));
        let audio = Arc::new(FakePreviewAudio { line: line.clone(), ..Default::default() });
        let playback = followed.stores.playback.clone();
        let handle = cx.add_window(move |window, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = english().into_entity(cx);
            let overlay = cx.new(|cx| {
                GpuiPreviewOverlay::new(
                    &playback,
                    audio,
                    strings,
                    window_theme,
                    Rc::new(|| 0),
                    Rc::new(|bug| panic!("{bug}")),
                    cx,
                )
            });
            let focus = overlay.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            PreviewWindow { overlay, root: cx.focus_handle() }
        });
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        let preview = Self { line, states, count, settling, counter, window, _followed: followed };
        preview.settle(cx);
        preview
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).expect("the preview settles");
    }

    /// Send the person's input, hold its work to a discrete input's budget, and give the preview
    /// calls it made.
    fn input(
        &mut self,
        cx: &TestAppContext,
        label: &'static str,
        action: impl FnOnce(&mut HarnessWindow),
    ) -> Vec<RecordedCall> {
        self.input_within(cx, WorkBudget::discrete(label), action)
    }

    /// [`Self::input`], with its work held to `budget`.
    fn input_within(
        &mut self,
        cx: &TestAppContext,
        budget: WorkBudget,
        action: impl FnOnce(&mut HarnessWindow),
    ) -> Vec<RecordedCall> {
        let before = self.calls().len();
        self.counter.take();
        action(&mut self.window);
        self.settle(cx);
        budget.check(&self.counter.take()).unwrap();
        self.calls().split_off(before)
    }

    fn calls(&self) -> Vec<RecordedCall> {
        let calls = self.line.calls().into_iter();
        calls.filter(|call| call.name.starts_with("preview_")).collect()
    }

    fn close(mut self, cx: &mut TestAppContext) {
        self.window.visual.update(|window, _| window.remove_window());
        cx.run_until_parked();
        self.line.check_for_failure().unwrap();
    }
}

/// Close the preview by `close`, which stops it once, and the sheet goes once core says it has
/// stopped.
fn check_closing(
    cx: &mut TestAppContext,
    label: &'static str,
    close: impl FnOnce(&mut HarnessWindow),
) {
    let mut preview = Preview::open(cx);
    let calls = preview.input(cx, label, close);
    assert_eq!(calls, [RecordedCall::new("preview_stop", "")]);
    preview.counter.take();
    preview.states.owe(Ok(BridgePreviewState::Idle));
    preview.settle(cx);
    WorkBudget::discrete("The preview stops").check(&preview.counter.take()).unwrap();
    assert!(preview.window.visual.debug_bounds("sheet").is_none());
    assert!(preview.window.visual.debug_bounds("preview-scrim").is_none());
    preview.close(cx);
}

#[gpui::test]
fn close_stops_the_preview_once(cx: &mut TestAppContext) {
    check_closing(cx, "Press Close", |window| window.click("preview-close"));
}

#[gpui::test]
fn escape_stops_the_preview_once(cx: &mut TestAppContext) {
    check_closing(cx, "Press Escape", |window| window.shortcut("escape"));
}

#[gpui::test]
fn a_press_beside_the_sheet_stops_the_preview_once(cx: &mut TestAppContext) {
    check_closing(cx, "Press beside the sheet", |window| {
        window.visual.simulate_click(point(px(20.), px(20.)), Modifiers::none())
    });
}

#[gpui::test]
fn a_press_on_the_sheet_keeps_the_preview(cx: &mut TestAppContext) {
    let mut preview = Preview::open(cx);
    let calls = preview.input(cx, "Press the sheet", |window| {
        let sheet = window.visual.debug_bounds("sheet").expect("the sheet is drawn");
        window.visual.simulate_click(sheet.origin + point(px(4.), px(4.)), Modifiers::none())
    });
    assert_eq!(calls, []);
    preview.close(cx);
}

/// A seek dragged off the sheet and let go beside it is no press beside the sheet.
#[gpui::test]
fn a_seek_let_go_beside_the_sheet_keeps_the_preview(cx: &mut TestAppContext) {
    let mut preview = Preview::open(cx);
    let track = preview.window.visual.debug_bounds("seek-bar-track").expect("the track is drawn");
    let beside = point(px(20.), px(20.));
    let budget = WorkBudget::discrete("Drag the seek beside the sheet")
        .allow_draws(3, "GPUI draws the press, the dragged position and the release");
    let calls = preview.input_within(cx, budget, |window| {
        let visual = &mut window.visual;
        visual.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_move(beside, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_up(beside, MouseButton::Left, Modifiers::none());
    });
    let calls: Vec<_> = calls.into_iter().map(|call| call.name).collect();
    assert_eq!(calls, ["preview_seek_by_ratio"]);
    assert!(preview.window.visual.debug_bounds("sheet").is_some(), "the sheet stays");
    preview.close(cx);
}

#[gpui::test]
fn the_button_pauses_a_playing_preview_and_plays_a_paused_one(cx: &mut TestAppContext) {
    let mut preview = Preview::open(cx);
    let calls = preview.input(cx, "Pause", |window| window.click("play-pause"));
    assert_eq!(calls, [RecordedCall::new("preview_set_paused", "true")]);
    preview.states.owe(Ok(BridgePreviewState::Paused { target: target(), duration_ms: 120_000 }));
    preview.settle(cx);
    let calls = preview.input(cx, "Play", |window| window.click("play-pause"));
    assert_eq!(calls, [RecordedCall::new("preview_set_paused", "false")]);
    preview.close(cx);
}

#[gpui::test]
fn a_press_on_the_seek_bar_seeks_the_preview(cx: &mut TestAppContext) {
    let mut preview = Preview::open(cx);
    let calls = preview.input(cx, "Seek to the middle", |window| window.click("seek-bar-track"));
    assert_eq!(calls, [RecordedCall::new("preview_seek_by_ratio", "0.5")]);
    preview.close(cx);
}

/// The sheet is a dialog with its file's name, then *Close*, *Pause* and the position, and Tab
/// stays among them.
#[gpui::test]
fn the_sheet_has_named_controls_and_keeps_the_keys(cx: &mut TestAppContext) {
    let mut preview = Preview::open(cx);
    preview.window.activate_accessibility();
    preview.settle(cx);
    let named: Vec<(String, String)> = preview
        .window
        .read_in_order()
        .iter()
        .filter_map(|node| {
            let role = node["aria"]["role"].as_str()?;
            let label = node["aria"]["label"].as_str()?;
            matches!(role, "Button" | "Slider").then(|| (role.into(), label.into()))
        })
        .collect();
    let named: Vec<(&str, &str)> =
        named.iter().map(|(role, label)| (role.as_str(), label.as_str())).collect();
    assert_eq!(named, [("Button", "Close"), ("Button", "Pause"), ("Slider", "Position")]);
    // Three controls take the keys in turn, and the fourth Tab comes back to Close.
    for _ in 0..4 {
        preview.window.shortcut("tab");
        preview.settle(cx);
    }
    let calls = preview.input(cx, "Press the focused Close", |window| window.press_space());
    assert_eq!(calls, [RecordedCall::new("preview_stop", "")]);
    preview.close(cx);
}
