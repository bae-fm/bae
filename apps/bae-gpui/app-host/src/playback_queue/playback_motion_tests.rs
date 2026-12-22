use std::time::{Duration, Instant};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::playback_line::{PlaybackLine, PlaybackSubject};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GlideFrames};
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::{WorkBudget, PLAYBACK_FILL_DRAWS};
use gpui::{
    canvas, div, fill, px, rgb, size, App, AppContext, Bounds, Context, Entity, IntoElement,
    ParentElement, Render, StyleRefinement, Styled, TestAppContext, Window, WindowOptions,
};

struct Fill {
    line: PlaybackLine,
    clock: Instant,
    frames: GlideFrames,
}

impl Fill {
    fn position(&self, cx: &App) -> Option<(f64, bool)> {
        let elapsed = cx.background_executor().now().saturating_duration_since(self.clock);
        Some(self.line.fill_sample(elapsed.as_millis() as i64))
    }
}

impl Render for Fill {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let frames = self.frames.clone();
        let view = cx.weak_entity();
        let (fraction, moving) = self.position(cx).unwrap();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                window.paint_quad(fill(
                    Bounds::new(bounds.origin, size(bounds.size.width * fraction as f32, px(2.))),
                    rgb(0xff8e35),
                ));
                frames.paint_playback(
                    bounds.size.width,
                    fraction,
                    moving,
                    view,
                    Fill::position,
                    window,
                    cx,
                );
            },
        )
        .w(px(40.))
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
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        div().child("Queued track")
    }
}

impl Render for Strip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .child(self.line.clone())
                .child(self.row.clone().cached(StyleRefinement::default().w(px(120.)).h(px(20.)))),
            cx,
        )
    }
}

async fn check_motion(cx: &mut TestAppContext, frame_interval: Duration) {
    let (settling, work, window) = cx.update(|cx| {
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
                frames: GlideFrames::default(),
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
    line.update(cx, |line, cx| {
        line.line.moving = true;
        line.clock = cx.background_executor().now();
        cx.notify();
    });
    settling.wait_with_frame_interval(cx, frame_interval, |_| 0).unwrap();
    let counts = work.take();
    WorkBudget::discrete("Move the playback fill")
        .allow_draws(PLAYBACK_FILL_DRAWS, "The fill redraws when its edge reaches the next pixel")
        .allow_renders(std::any::type_name::<QueueRow>(), 0, "Playback does not change the row")
        .check(&counts)
        .unwrap();
    assert!(counts.values().any(|work| work.draws > 1));
    line.read_with(cx, |line, cx| assert_eq!(line.position(cx), Some((1., false))));
    cx.executor().advance_clock(frame_interval);
    settling.wait(cx, |_| 0).unwrap();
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
