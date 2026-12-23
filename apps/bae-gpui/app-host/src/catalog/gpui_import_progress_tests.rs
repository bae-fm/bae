//! A running import's line: its bar glides between the shares the stream pushes, and nothing of
//! another candidate's line renders.

use std::{sync::Arc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiThemeColor, theme::GpuiWindowTheme, BridgeImportPhase, BridgeImportStep,
};
use bae_gpui_bae_kit_store::{LatestFeed, LatestStream};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, MotionSettings};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_fake_core::{FakeBridgeHost, FakeStream};
use bae_gpui_release_editing::import_progress_line;
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS};
use gpui::{
    div, px, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowId,
};

use crate::{notices_rows_steps::theme, test_strings::english, FakeApp};

type Change = (Vec<u8>, Option<u32>);

/// One candidate's line, alone in a window.
struct Line(Entity<GpuiProgressContainer>);

impl Render for Line {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().w(px(400.)).child(self.0.clone()), cx)
    }
}

struct Lines {
    app: FakeApp,
    source: Arc<FakeStream<Change>>,
    first: HarnessWindow,
    other: HarnessWindow,
    other_id: WindowId,
    counter: ViewWorkCounter,
    feed: LatestFeed<u32>,
}

impl Lines {
    async fn open(reduced_motion: bool) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let source = FakeStream::new(&app.host.line, "fixture-import-percents");
        let (stream, feed, counter) = app.cx.update(|cx| {
            cx.set_reduce_motion(reduced_motion);
            cx.set_global(MotionSettings::default().child(Some(false)));
            let (stream, feed) = LatestStream::feed(
                source.clone(),
                std::convert::identity,
                |error, _| panic!("{error}"),
                cx,
            );
            (stream, feed, ViewWorkCounter::install(cx))
        });
        let (first, _) = Self::line(&app, stream.clone(), b"first").await;
        let (other, other_id) = Self::line(&app, stream, b"other").await;
        Self { app, source, first, other, other_id, counter, feed }
    }

    async fn line(
        app: &FakeApp,
        stream: LatestStream<u32>,
        key: &'static [u8],
    ) -> (HarnessWindow, WindowId) {
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), move |_, cx| {
                let strings = cx.new(|_| english());
                let window_theme = GpuiWindowTheme::fixed(theme(), cx);
                let step = BridgeImportStep::Running { phase: BridgeImportPhase::ReadingFiles };
                let view = import_progress_line(
                    strings,
                    window_theme,
                    px(400.),
                    &stream.source(key),
                    &step,
                    cx,
                );
                cx.new(|_| Line(view))
            })
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.set_viewport();
        app.settle().unwrap();
        (input, window.window_id())
    }

    fn push(&self, key: &[u8], percent: u32) {
        self.source.owe(Ok(vec![(key.to_vec(), Some(percent))]));
        self.app.settle().unwrap();
    }

    fn frame(&mut self, elapsed: Duration) {
        self.app.cx.executor().advance_clock(elapsed);
        self.first.visual.update(|window, cx| window.simulate_next_frame(cx));
        self.app.cx.run_until_parked();
    }

    /// The share of its track that the first line's bar fills.
    fn share(&mut self) -> f32 {
        let fill = gpui::solid_background(theme().accent());
        let track = gpui::solid_background(theme().color(GpuiThemeColor::HAIRLINE));
        self.first.visual.update(|window, _| {
            let quads = window.painted_quads();
            let width = |color| {
                quads
                    .iter()
                    .find(|quad| quad.background == color && quad.bounds.size.height.as_f32() == 4.)
                    .map(|quad| quad.bounds.size.width.as_f32())
            };
            match (width(fill), width(track)) {
                (Some(fill), Some(track)) => fill / track,
                (None, Some(_)) => 0.,
                _ => panic!("The line has no track"),
            }
        })
    }

    fn assert_share(&mut self, share: f32) {
        let shown = self.share();
        assert!((shown - share).abs() < 0.01, "{shown} shows, not {share}");
    }

    fn finish(mut self) {
        self.first.visual.update(|window, _| window.remove_window());
        self.other.visual.update(|window, _| window.remove_window());
        drop(self.feed);
        self.app.settle().unwrap();
        self.app.finish();
    }
}

async fn two_pushed_values_give_one_glide(refresh: Duration, draws: usize) {
    let mut lines = Lines::open(false).await;
    lines.push(b"first", 20);
    lines.push(b"other", 50);
    lines.assert_share(0.2);

    lines.push(b"first", 60);
    lines.frame(Duration::from_millis(125));
    lines.assert_share(0.4);
    // The second value arrives mid-glide, which starts again from what shows.
    lines.push(b"first", 80);
    lines.assert_share(0.4);
    lines.counter.take();

    let frames = Duration::from_millis(250).as_nanos().div_ceil(refresh.as_nanos());
    for _ in 0..=frames {
        lines.frame(refresh);
    }
    let work = lines.counter.take();
    assert!(!work.contains_key(&lines.other_id), "{work:#?}");
    WorkBudget::discrete("Glide an import's bar")
        .allow_draws(draws, "A quarter-second glide includes its endpoints")
        .check(&work)
        .unwrap();
    lines.assert_share(0.8);
    lines.frame(refresh);
    assert!(lines.counter.take().is_empty());
    lines.finish();
}

#[gpui::test]
async fn glides_at_60_hz(_cx: &mut TestAppContext) {
    two_pushed_values_give_one_glide(Duration::from_nanos(16_666_667), GLIDE_AT_60_HZ_DRAWS).await;
}

#[gpui::test]
async fn glides_at_120_hz(_cx: &mut TestAppContext) {
    two_pushed_values_give_one_glide(Duration::from_nanos(8_333_334), GLIDE_AT_120_HZ_DRAWS).await;
}

#[gpui::test]
async fn less_motion_shows_each_value_at_once(_cx: &mut TestAppContext) {
    let mut lines = Lines::open(true).await;
    lines.push(b"first", 20);
    lines.push(b"first", 60);
    lines.assert_share(0.6);
    lines.counter.take();
    lines.frame(Duration::from_millis(125));
    assert!(lines.counter.take().is_empty());
    lines.finish();
}
