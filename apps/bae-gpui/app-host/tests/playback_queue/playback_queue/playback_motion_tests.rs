use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::playback_line::{PlaybackLine, PlaybackSubject};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, PixelWake};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{WorkBudget, PLAYBACK_FILL_DRAWS, REDUCED_PLAYBACK_FILL_DRAWS};
use gpui::{
    canvas, div, fill, px, rgb, size, AnyWindowHandle, App, AppContext, Bounds, Context, Entity,
    IntoElement, ParentElement, Pixels, Render, StyleRefinement, Styled, TestAppContext, Window,
    WindowOptions,
};

/// A view that paints a line's fill along a track, as the seek bar and the strip do.
struct Fill {
    line: PlaybackLine,
    /// When the line's clock read zero.
    clock: Instant,
    width: Pixels,
    wake: PixelWake,
    painted: Rc<Cell<Option<f32>>>,
}

impl Fill {
    /// What the line's clock reads.
    fn now(&self, cx: &App) -> i64 {
        cx.background_executor().now().saturating_duration_since(self.clock).as_millis() as i64
    }
}

impl Render for Fill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let view = cx.entity();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                let fraction = view.update(cx, |fill, cx| {
                    let now = fill.now(cx);
                    let timeline = Some((&fill.line, now));
                    let fraction = fill.wake.paint(timeline, bounds.size.width, window, cx);
                    fill.painted.set(fraction);
                    fraction
                });
                let Some(fraction) = fraction else { return };
                window.paint_quad(fill(
                    Bounds::new(bounds.origin, size(bounds.size.width * fraction, px(2.))),
                    rgb(0xff8e35),
                ));
            },
        )
        .w(self.width)
        .h(px(2.))
    }
}

struct Strip {
    line: Entity<Fill>,
    row: Entity<QueueRow>,
}

struct QueueRow;

impl Render for QueueRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().child("Queued track")
    }
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .child(self.line.clone())
                .child(self.row.clone().cached(StyleRefinement::default().w(px(120.)).h(px(20.)))),
            cx,
        )
    }
}

async fn open_strip(
    cx: &mut TestAppContext,
    reduce_motion: bool,
) -> (Settling, AnyWindowHandle, ViewWorkCounter, Entity<Fill>) {
    let (settling, work, window) = cx.update(|cx| {
        cx.set_reduce_motion(reduce_motion);
        let settling = Settling::install(cx, OwedAnswers::default());
        let work = ViewWorkCounter::install(cx);
        let window = cx.open_window(WindowOptions::default(), |_, cx| {
            let line = cx.new(|cx| Fill {
                line: PlaybackLine {
                    subject: PlaybackSubject::Track("track-1".into()),
                    position_ms: 0,
                    duration_ms: Some(1_000),
                    moving: false,
                    at_ms: 0,
                    seeks: 0,
                },
                clock: cx.background_executor().now(),
                width: px(40.),
                wake: PixelWake::default(),
                painted: Rc::default(),
            });
            let row = cx.new(|_| QueueRow);
            cx.new(|_| Strip { line, row })
        });
        (settling, work, window)
    });
    let window = window.await.unwrap();
    HarnessWindow::new(window.into(), cx).scale(1.);
    settling.wait(cx, |_| 0).unwrap();
    let strip = window.entity(cx).unwrap();
    let line = strip.read_with(cx, |strip, _| strip.line.clone());
    work.take();
    (settling, window.into(), work, line)
}

/// Start the line at its beginning, now.
fn start(cx: &mut TestAppContext, line: &Entity<Fill>) {
    line.update(cx, |line, cx| {
        line.line.moving = true;
        line.clock = cx.background_executor().now();
        cx.notify();
    });
    cx.run_until_parked();
}

/// Give the app `frames` frames of the display, one each `frame_interval`, and run the frame
/// callbacks that the app asked for.
fn show_frames(
    cx: &mut TestAppContext,
    window: AnyWindowHandle,
    frames: u32,
    frame_interval: Duration,
) {
    for _ in 0..frames {
        cx.executor().advance_clock(frame_interval);
        window
            .update(cx, |_, window, cx| {
                let callbacks = window.simulate_next_frame(cx);
                ViewWorkCounter::callbacks(window, cx, callbacks);
            })
            .unwrap();
        cx.run_until_parked();
    }
}

async fn check_motion(cx: &mut TestAppContext, frame_interval: Duration) {
    let (_, window, work, line) = open_strip(cx, false).await;
    start(cx, &line);
    // The track is a second long.
    let frames = Duration::from_millis(1_100).div_duration_f32(frame_interval).ceil() as u32;
    show_frames(cx, window, frames, frame_interval);
    let counts = work.take();
    assert_eq!(
        counts.values().map(|work| work.callbacks).sum::<usize>(),
        0,
        "the app samples the line at its pixels and at no frame between"
    );
    assert_eq!(counts.values().map(|work| work.draws).sum::<usize>(), PLAYBACK_FILL_DRAWS);
    WorkBudget::discrete("Move the playback fill")
        .allow_draws(PLAYBACK_FILL_DRAWS, "The fill redraws when its edge reaches the next pixel")
        .allow_renders(std::any::type_name::<QueueRow>(), 0, "Playback does not change the row")
        .check(&counts)
        .unwrap();
    line.read_with(cx, |fill, _| {
        let painted = fill.painted.get().expect("the fill was painted");
        assert_eq!((painted * 40.).round(), 40., "the last pixel of the track is filled");
    });
    show_frames(cx, window, 3, frame_interval);
    WorkBudget::discrete("Rest at the end of the track")
        .allow_draws(0, "The playback line has ended")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
async fn follows_each_pixel_at_60_hz(cx: &mut TestAppContext) {
    check_motion(cx, Duration::from_nanos(16_666_667)).await;
}

#[gpui::test]
async fn follows_each_pixel_at_120_hz(cx: &mut TestAppContext) {
    check_motion(cx, Duration::from_nanos(8_333_334)).await;
}

/// The draws the app makes while `millis` pass.
fn draws_after(cx: &mut TestAppContext, work: &ViewWorkCounter, millis: u64) -> usize {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.run_until_parked();
    work.take().values().map(|work| work.draws).sum()
}

/// Change the fill's view as its owner would, and count none of the draw that follows.
fn change(
    cx: &mut TestAppContext,
    work: &ViewWorkCounter,
    line: &Entity<Fill>,
    change: impl FnOnce(&mut Fill),
) {
    line.update(cx, |line, cx| {
        change(line);
        cx.notify();
    });
    cx.run_until_parked();
    work.take();
}

// The track of these tests is 1000 milliseconds long and 40 pixels wide, so that the edge rounds
// up to the first pixel at 13 milliseconds and to the second at 38.
#[gpui::test]
async fn wakes_at_the_time_of_the_next_pixel(cx: &mut TestAppContext) {
    let (_, _, work, line) = open_strip(cx, false).await;
    start(cx, &line);
    work.take();
    assert_eq!(draws_after(cx, &work, 12), 0);
    assert_eq!(draws_after(cx, &work, 1), 1);
    assert_eq!(draws_after(cx, &work, 24), 0);
    assert_eq!(draws_after(cx, &work, 1), 1);
}

#[gpui::test]
async fn a_seek_replaces_the_pending_wake(cx: &mut TestAppContext) {
    let (_, _, work, line) = open_strip(cx, false).await;
    start(cx, &line);
    cx.executor().advance_clock(Duration::from_millis(5));
    change(cx, &work, &line, |line| {
        line.line.position_ms = 500;
        line.line.at_ms = 5;
    });
    // The wake from before the seek was due 13 milliseconds into the track.
    assert_eq!(draws_after(cx, &work, 12), 0);
    assert_eq!(draws_after(cx, &work, 1), 1);
}

#[gpui::test]
async fn a_new_width_replaces_the_pending_wake(cx: &mut TestAppContext) {
    let (_, _, work, line) = open_strip(cx, false).await;
    start(cx, &line);
    change(cx, &work, &line, |line| line.width = px(80.));
    assert_eq!(draws_after(cx, &work, 6), 0);
    assert_eq!(draws_after(cx, &work, 1), 1);
    // The pixel of the narrow track, at 13 milliseconds, is none of the wide one's.
    assert_eq!(draws_after(cx, &work, 11), 0);
    assert_eq!(draws_after(cx, &work, 1), 1);
}

#[gpui::test]
async fn a_paused_line_asks_for_nothing(cx: &mut TestAppContext) {
    let (_, _, work, line) = open_strip(cx, false).await;
    start(cx, &line);
    change(cx, &work, &line, |line| line.line.moving = false);
    assert_eq!(draws_after(cx, &work, 2_000), 0);
}

#[gpui::test]
async fn reduced_motion_requests_no_playback_frames(cx: &mut TestAppContext) {
    let (settling, _, work, line) = open_strip(cx, true).await;
    cx.executor().advance_clock(Duration::from_millis(250));
    line.update(cx, |line, cx| {
        line.line.position_ms = 250;
        line.line.moving = true;
        cx.notify();
    });
    settling.wait(cx, |_| 0).unwrap();
    let counts = work.take();
    assert_eq!(counts.values().map(|work| work.callbacks).sum::<usize>(), 0);
    line.read_with(cx, |line, _| assert_eq!(line.painted.get(), Some(0.25)));
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    WorkBudget::discrete("Rest with reduced motion")
        .allow_draws(0, "The fill stands where the line says")
        .check(&work.take())
        .unwrap();
    WorkBudget::discrete("Show playback with reduced motion")
        .allow_draws(REDUCED_PLAYBACK_FILL_DRAWS, "The new playback position draws once")
        .allow_renders(std::any::type_name::<QueueRow>(), 0, "Playback does not change the row")
        .check(&counts)
        .unwrap();
}
