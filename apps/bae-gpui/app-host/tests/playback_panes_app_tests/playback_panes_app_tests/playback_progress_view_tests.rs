//! The seek bar over the store's lines and over a preview's.

use std::time::Duration;

use bae_gpui_bae_kit::{
    playback_line::PlaybackLine, BridgePreviewTarget, BridgePreviewTimelinePoint,
};
use bae_gpui_components::GpuiSeekBar;
use bae_gpui_now_playing::GpuiPlaybackProgress;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, TestAppContext};

use crate::view_stage::{ViewStage, TRACK};

type Bar = ViewStage<GpuiPlaybackProgress>;

async fn bar() -> Bar {
    ViewStage::open(px(460.), |_, _| {}, |sources, cx| sources.progress(cx)).await
}

/// A bar over a stopped line at `position_ms` of 3:00.
async fn bar_at(position_ms: i64) -> Bar {
    let stage = bar().await;
    stage.apply(Some(stage.point(position_ms, Some(180_000), false, 0)));
    stage.check(answer("Show the first line"));
    stage
}

/// One visible answer, which draws once.
fn answer(label: &'static str) -> WorkBudget {
    WorkBudget::discrete(label).allow_draws(1, "the answer draws once")
}

/// A click, which draws the press and the release.
fn click(stage: &mut Bar) {
    let middle = stage.along("seek-bar-track", 0.5);
    stage.press(middle);
    stage.release(middle);
    stage.check(WorkBudget::discrete("Click the middle of the seek bar"));
}

#[gpui::test]
async fn second_drop_outlasts_the_first_seek(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    click(&mut stage);
    click(&mut stage);
    assert_eq!(*stage.sources.seeks.borrow(), [0.5, 0.5]);

    stage.apply(Some(stage.point(20_000, Some(180_000), false, 1)));
    stage.check(answer("The first seek's line"));
    assert_eq!(stage.shown().words, ["1:30", "3:00"]);

    stage.apply(Some(stage.point(92_000, Some(180_000), false, 2)));
    stage.check(answer("The second seek's line"));
    assert_eq!(stage.shown().words, ["1:32", "3:00"]);
    stage.finish();
}

#[gpui::test]
async fn line_after_none(_cx: &mut TestAppContext) {
    let mut stage = bar().await;
    assert_eq!(stage.shown().words, ["0:00", "0:00"]);

    stage.apply(Some(stage.point(45_000, Some(180_000), false, 0)));
    stage.check(answer("A line starts"));
    let shown = stage.shown();
    assert_eq!(shown.words, ["0:45", "3:00"]);
    assert_eq!(shown.percent("Position"), "25");
    stage.finish();
}

async fn mounted_bar_and_clock_modes(show_remaining: bool) {
    let mut stage = ViewStage::open(
        px(460.),
        |sources, cx| {
            sources.config.update(cx, |config, _| config.show_remaining_time = show_remaining);
            sources.store.update(cx, |store, cx| {
                store.apply_timeline(
                    bae_gpui_bae_kit::BridgePlaybackTimeline {
                        library: Some(bae_gpui_bae_kit::BridgeTimelinePoint {
                            track_id: TRACK.into(),
                            position_ms: 25_000,
                            duration_ms: Some(100_000),
                            moving: false,
                            at_ms: (sources.now)(),
                            seeks: 0,
                        }),
                        preview: None,
                    },
                    cx,
                )
            });
        },
        |sources, cx| sources.progress(cx),
    )
    .await;
    let first = if show_remaining { "-1:15" } else { "0:25" };
    assert_eq!(stage.shown().words, [first, "1:40"]);

    stage.apply(Some(stage.point(-1_250, Some(100_000), false, 0)));
    stage.check(answer("The pregap"));
    assert_eq!(stage.shown().words, ["-0:02", "1:40"]);

    stage.apply(Some(stage.point(25_000, None, false, 0)));
    stage.check(answer("A length that is not known"));
    let shown = stage.shown();
    assert_eq!(shown.words, ["0:25", ""]);
    stage.finish();
}

mod mounted_bar_and_clock_modes {
    use super::*;

    #[gpui::test]
    async fn elapsed(_cx: &mut TestAppContext) {
        mounted_bar_and_clock_modes(false).await;
    }

    #[gpui::test]
    async fn remaining(_cx: &mut TestAppContext) {
        mounted_bar_and_clock_modes(true).await;
    }
}

#[gpui::test]
async fn moving_line(_cx: &mut TestAppContext) {
    let mut stage = bar().await;
    stage.apply(Some(stage.point(45_000, Some(180_000), true, 0)));
    stage.cx.run_until_parked();
    stage.drawn();
    let width = stage.along("seek-bar-track", 1.).x - stage.along("seek-bar-track", 0.).x;
    let pixel = |position_ms: f32| (f32::from(width) * position_ms / 180_000.).round() as usize;

    // The bar draws once at each pixel that the fill's edge reaches, and asks for no frame.
    stage.run(Duration::from_millis(900));
    assert_eq!(stage.draws_and_callbacks(), (pixel(45_900.) - pixel(45_000.), 0));
    assert_eq!(stage.shown().words, ["0:45", "3:00"]);

    // The clock's next second draws once more.
    stage.run(Duration::from_millis(100));
    assert_eq!(stage.draws_and_callbacks(), (pixel(46_000.) - pixel(45_900.) + 1, 0));
    let shown = stage.shown();
    assert_eq!(shown.words, ["0:46", "3:00"]);
    assert_eq!(shown.percent("Position"), "26");

    stage.apply(Some(stage.point(46_200, Some(180_000), false, 0)));
    stage.check(answer("A stopped line"));
    let shown = stage.shown();
    assert_eq!(shown.words, ["0:46", "3:00"]);
    assert_eq!(shown.percent("Position"), "26");
    stage.run(Duration::from_secs(2));
    assert_eq!(stage.drawn(), 0, "a stopped line asks for no draw");
    stage.finish();
}

/// A draw for a new clock leaves the slider where a screen reader reads it.
#[gpui::test]
async fn screen_reader_keeps_the_slider_when_a_clock_changes(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    stage.window.activate_accessibility();
    stage.settle();
    stage.window.accessible_node("Slider", "Position");

    store_choice(&stage, true);
    stage.settle();

    stage.window.accessible_node("Slider", "Position");
    stage.finish();
}

#[gpui::test]
async fn countdown_ticks(_cx: &mut TestAppContext) {
    let mut stage = bar().await;
    stage.cx.update(|cx| {
        stage.sources.config.update(cx, |config, cx| {
            config.show_remaining_time = true;
            cx.notify();
        })
    });
    stage.apply(Some(stage.point(25_000, Some(100_000), true, 0)));
    assert_eq!(stage.shown().words, ["-1:15", "1:40"]);

    stage.advance(Duration::from_millis(1));
    assert_eq!(stage.shown().words, ["-1:14", "1:40"]);
    stage.advance(Duration::from_millis(999));
    assert_eq!(stage.shown().words, ["-1:14", "1:40"]);
    stage.advance(Duration::from_millis(2));
    assert_eq!(stage.shown().words, ["-1:13", "1:40"]);
    stage.finish();
}

#[gpui::test]
async fn countdown_without_a_length(_cx: &mut TestAppContext) {
    let mut stage = bar().await;
    stage.cx.update(|cx| {
        stage.sources.config.update(cx, |config, cx| {
            config.show_remaining_time = true;
            cx.notify();
        })
    });
    stage.apply(Some(stage.point(25_000, None, true, 0)));
    assert_eq!(stage.shown().words[0], "0:25");

    stage.advance(Duration::from_secs(1));
    assert_eq!(stage.shown().words[0], "0:26");
    stage.finish();
}

/// Store the choice of whether the first clock counts down.
fn store_choice(stage: &Bar, show: bool) {
    stage.cx.update(|cx| {
        stage.sources.config.update(cx, |config, cx| {
            config.show_remaining_time = show;
            cx.notify();
        })
    });
}

/// Store the choice, and hold the work it does to an answer's budget.
fn choose(stage: &Bar, show: bool) {
    store_choice(stage, show);
    stage.check(answer("The stored choice"));
}

#[gpui::test]
async fn preference_refresh(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    assert_eq!(stage.shown().words, ["0:45", "3:00"]);

    choose(&stage, true);
    assert_eq!(stage.shown().words, ["-2:15", "3:00"]);

    stage.apply(None);
    stage.check(answer("Playback ends"));
    assert_eq!(stage.shown().words, ["0:00", "0:00"]);
    choose(&stage, false);
    assert_eq!(stage.shown().words, ["0:00", "0:00"]);

    stage.apply(Some(stage.point(120_000, Some(240_000), false, 0)));
    stage.check(answer("Another line"));
    assert_eq!(stage.shown().words, ["2:00", "4:00"]);
    stage.finish();
}

#[gpui::test]
async fn click_on_the_first_clock_sends_the_other_choice(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    let clock = stage.along("seek-bar-elapsed", 0.5);
    stage.press(clock);
    stage.release(clock);
    stage.check(WorkBudget::discrete("Click the first clock"));
    assert_eq!(*stage.sources.countdown_choices.borrow(), [true]);
    assert_eq!(stage.shown().words, ["0:45", "3:00"], "core's value shows, once it says it");
    stage.finish();
}

fn clip(
    stage: &ViewStage<GpuiSeekBar>,
    position_ms: u64,
    moving: bool,
    seeks: u64,
) -> PlaybackLine {
    BridgePreviewTimelinePoint {
        target: BridgePreviewTarget {
            path: b"/Music/Track.flac".to_vec(),
            name: "Track.flac".into(),
            start_sample: 0,
            end_sample: None,
        },
        position_ms,
        duration_ms: 180_000,
        moving,
        at_ms: stage.now(),
        seeks,
    }
    .into()
}

async fn preview() -> ViewStage<GpuiSeekBar> {
    ViewStage::open(px(460.), |_, _| {}, |sources, cx| sources.preview(cx)).await
}

fn show(stage: &ViewStage<GpuiSeekBar>, line: Option<PlaybackLine>) {
    stage.cx.update(|cx| stage.view.update(cx, |bar, cx| bar.show(line, cx)));
    stage.cx.run_until_parked();
}

#[gpui::test]
async fn preview_clocks(_cx: &mut TestAppContext) {
    let mut stage = preview().await;
    show(&stage, Some(clip(&stage, 45_000, true, 0)));
    assert_eq!(stage.shown().words, ["0:45", "3:00"]);
    stage.run(Duration::from_secs(1));
    assert_eq!(stage.shown().words, ["0:46", "3:00"]);

    show(&stage, Some(clip(&stage, 120_000, false, 0)));
    assert_eq!(stage.shown().words, ["2:00", "3:00"]);
    stage.drawn();
    stage.run(Duration::from_secs(2));
    assert_eq!(stage.drawn(), 0, "a stopped line asks for no draw");

    show(&stage, None);
    let shown = stage.shown();
    assert_eq!(shown.words, ["", ""]);
    assert_eq!(shown.percent("Position"), "0");
    stage.finish();
}

#[gpui::test]
async fn preview_drop_stays(_cx: &mut TestAppContext) {
    let mut stage = preview().await;
    show(&stage, Some(clip(&stage, 45_000, false, 0)));
    stage.check(answer("A preview starts"));
    let middle = stage.along("seek-bar-track", 0.5);
    stage.press(middle);
    stage.release(middle);
    stage.check(WorkBudget::discrete("Click the middle of the preview's bar"));
    assert_eq!(*stage.sources.seeks.borrow(), [0.5]);
    assert_eq!(stage.shown().words, ["1:30", "3:00"]);

    show(&stage, Some(clip(&stage, 47_000, true, 0)));
    stage.drawn();
    stage.run(Duration::from_secs(2));
    assert_eq!(stage.drawn(), 0, "a drop stands");
    let shown = stage.shown();
    assert_eq!(shown.words, ["1:30", "3:00"]);
    assert_eq!(shown.percent("Position"), "50");

    show(&stage, Some(clip(&stage, 91_000, false, 1)));
    let shown = stage.shown();
    assert_eq!(shown.words, ["1:31", "3:00"]);
    assert_eq!(shown.percent("Position"), "51");
    stage.finish();
}

async fn time_follows_drag(show_remaining: bool) {
    let mut stage = bar_at(45_000).await;
    stage.cx.update(|cx| {
        stage.sources.config.update(cx, |config, cx| {
            config.show_remaining_time = show_remaining;
            cx.notify();
        })
    });
    stage.settle();
    stage.drawn();
    let dragged = if show_remaining { "-1:30" } else { "1:30" };

    let middle = stage.along("seek-bar-track", 0.5);
    let before = stage.along("seek-bar-track", 0.25);
    stage.press(before);
    stage.check(WorkBudget::discrete("Press the seek bar"));
    stage.drag_to(middle);
    stage.check(WorkBudget::discrete("Drag to the middle"));
    stage.apply(Some(stage.point(46_000, Some(180_000), true, 0)));
    stage.check(answer("A line arrives mid-drag"));
    assert_eq!(stage.shown().words, [dragged, "3:00"]);
    assert!(stage.sources.seeks.borrow().is_empty());

    stage.release(middle);
    stage.check(WorkBudget::discrete("Drop"));
    assert_eq!(stage.shown().words, [dragged, "3:00"]);
    assert_eq!(*stage.sources.seeks.borrow(), [0.5]);
    stage.finish();
}

mod time_follows_drag {
    use super::*;

    #[gpui::test]
    async fn elapsed(_cx: &mut TestAppContext) {
        time_follows_drag(false).await;
    }

    #[gpui::test]
    async fn remaining(_cx: &mut TestAppContext) {
        time_follows_drag(true).await;
    }
}

#[gpui::test]
async fn drop_stays_until_the_seek_is_taken(_cx: &mut TestAppContext) {
    let mut stage = bar().await;
    stage.apply(Some(stage.point(45_000, Some(180_000), true, 0)));
    stage.cx.run_until_parked();
    let middle = stage.along("seek-bar-track", 0.5);
    stage.press(middle);
    stage.release(middle);
    assert_eq!(*stage.sources.seeks.borrow(), [0.5]);
    assert_eq!(stage.shown().words, ["1:30", "3:00"]);
    stage.drawn();
    stage.run(Duration::from_secs(1));
    assert_eq!(stage.drawn(), 0, "a drop stands");

    stage.apply(Some(stage.point(47_000, Some(180_000), true, 0)));
    let shown = stage.shown();
    assert_eq!(shown.words, ["1:30", "3:00"]);
    assert_eq!(shown.percent("Position"), "50");

    stage.apply(Some(stage.point(91_000, Some(180_000), true, 1)));
    assert_eq!(stage.shown().words, ["1:31", "3:00"]);
    stage.drawn();
    stage.run(Duration::from_secs(1));
    assert!(stage.drawn() > 0, "the taken seek's line moves");
    assert_eq!(stage.shown().words, ["1:32", "3:00"]);
    stage.finish();
}

#[gpui::test]
async fn drop_goes_with_the_line(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    click(&mut stage);

    stage.apply(None);
    stage.check(answer("The line goes"));
    assert_eq!(stage.shown().words, ["0:00", "0:00"]);
    stage.apply(Some(stage.point(20_000, Some(180_000), false, 0)));
    stage.check(answer("A line starts"));
    assert_eq!(stage.shown().words, ["0:20", "3:00"]);
    stage.finish();
}

#[gpui::test]
async fn a_drag_ends_when_the_line_goes(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    let middle = stage.along("seek-bar-track", 0.5);
    stage.press(middle);
    stage.check(WorkBudget::discrete("Press the seek bar"));

    stage.apply(None);
    stage.check(answer("The line goes"));
    stage.release(middle);
    stage.check(WorkBudget::discrete("Release"));
    assert!(stage.sources.seeks.borrow().is_empty());
    assert_eq!(stage.shown().words, ["0:00", "0:00"]);
    stage.finish();
}

/// The parts the track paints under its fill, as shares of its width: where each starts and how
/// long it is.
fn held(stage: &mut Bar) -> Vec<(f32, f32)> {
    let left = stage.along("seek-bar-track", 0.).x;
    let width = stage.along("seek-bar-track", 1.).x - left;
    stage.painted_parts(left, width)
}

async fn playing_bar(spans: &'static [(f64, f64)]) -> Bar {
    let stage = ViewStage::open(
        px(460.),
        |sources, cx| Bar::play_track(sources, cx),
        |sources, cx| sources.progress(cx),
    )
    .await;
    stage.hold_parts(TRACK, Some(spans));
    stage.settle();
    stage.drawn();
    stage
}

fn assert_parts(painted: Vec<(f32, f32)>, spans: &[(f32, f32)]) {
    assert_eq!(painted.len(), spans.len(), "{painted:?}");
    for (part, span) in painted.iter().zip(spans) {
        assert!(
            (part.0 - span.0).abs() < 0.01 && (part.1 - span.1).abs() < 0.01,
            "{painted:?} {spans:?}"
        );
    }
}

#[gpui::test]
async fn held_parts(_cx: &mut TestAppContext) {
    let mut stage = playing_bar(&[(0., 0.4)]).await;
    assert_parts(held(&mut stage), &[(0., 0.4)]);

    stage.hold_parts(TRACK, Some(&[(0., 0.4), (0.6, 0.8)]));
    stage.check(answer("A part appears"));
    assert_parts(held(&mut stage), &[(0., 0.4), (0.6, 0.2)]);

    stage.hold_parts(TRACK, None);
    stage.check(answer("The parts go"));
    assert_parts(held(&mut stage), &[]);
    stage.finish();
}

#[gpui::test]
async fn a_part_of_another_track_changes_no_part(_cx: &mut TestAppContext) {
    let mut stage = playing_bar(&[(0., 0.4)]).await;
    stage.hold_parts("another", Some(&[(0., 0.9)]));
    stage.settle();
    assert_eq!(stage.drawn(), 0);
    assert_parts(held(&mut stage), &[(0., 0.4)]);
    stage.finish();
}

/// A screen reader reads the bar's clocks around its slider, which the keyboard reaches.
#[gpui::test]
async fn screen_reader_reads_and_steps_the_bar(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    stage.window.activate_accessibility();
    stage.settle();
    assert_eq!(
        stage.read_order(),
        [
            ("Label".into(), "0:45".into()),
            ("Slider".into(), "Position".into()),
            ("Label".into(), "3:00".into()),
        ]
    );
    let slider = stage.window.accessible_node("Slider", "Position");
    for action in ["Increment", "Decrement", "SetValue"] {
        let actions = slider["aria"]["on_action"].as_array().unwrap();
        assert!(actions.iter().any(|name| name == action), "{slider}");
    }
    assert_eq!(stage.tab(), "Position");
    stage.finish();
}

/// The arrow keys move a focused seek bar by five percent.
#[gpui::test]
async fn arrow_keys_step_a_focused_bar(_cx: &mut TestAppContext) {
    let mut stage = bar_at(45_000).await;
    click(&mut stage);
    stage.window.shortcut("right");
    stage.check(WorkBudget::discrete("Press Right"));
    assert_eq!(*stage.sources.seeks.borrow(), [0.5, 0.55]);
    stage.window.shortcut("left");
    stage.check(WorkBudget::discrete("Press Left"));
    assert_eq!(*stage.sources.seeks.borrow(), [0.5, 0.55, 0.5]);
    stage.finish();
}
