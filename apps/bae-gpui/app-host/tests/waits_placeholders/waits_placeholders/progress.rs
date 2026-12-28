use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, GpuiWindowTheme},
    BridgeClosingProgress, BridgeClosingStep,
};
use bae_gpui_bae_kit_store::{FastValueArrival, LatestFeed, LatestStream};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, MotionSettings};
use bae_gpui_components::{
    GpuiProgressContainer, GpuiProgressTrack, ProgressFill, ProgressLook, ProgressStep,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeStream};
use bae_gpui_work_budgets::{WorkBudget, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS};
use gpui::{
    div, px, size, AppContext, Bounds, Context, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, Render, ScaledPixels, SpriteAnimationId, StyleRefinement, Styled,
    TestAppContext, Window,
};

use super::{mount, theme};
use crate::painted_scene::{PaintedSprite, Painter};
use crate::test_strings::english;
use crate::FakeApp;

type ClosingChange = (Vec<u8>, Option<BridgeClosingProgress>);

struct StepFixture {
    view: Entity<GpuiProgressContainer>,
    stream: LatestStream<BridgeClosingProgress>,
    _feed: LatestFeed<BridgeClosingProgress>,
}

impl Render for StepFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .w(px(200.))
                .child(self.view.clone())
                .child(div().debug_selector(|| "after-step".into()).size(px(4.))),
            cx,
        )
    }
}

fn publish(source: &FakeStream<ClosingChange>, progress: Option<(BridgeClosingStep, &str)>) {
    source.owe(Ok(vec![(
        Vec::new(),
        progress.map(|(step, key)| BridgeClosingProgress {
            step,
            key: format!("core.library.closing_step.{key}"),
        }),
    )]));
}

/// A window that shows a [`StepFixture`], and what its test reads of it.
struct StepWindow {
    source: Arc<FakeStream<ClosingChange>>,
    handle: gpui::WindowHandle<StepFixture>,
    input: HarnessWindow,
    counter: ViewWorkCounter,
    /// How many times the line drew its idle content.
    idle_draws: Rc<Cell<usize>>,
}

async fn step_fixture(app: &FakeApp, look: ProgressLook, initial: bool) -> StepWindow {
    let source = FakeStream::new(&app.host.line, "fixture-closing-progress");
    let (stream, feed, counter) = app.cx.update(|cx| {
        let (stream, feed) = LatestStream::feed(
            source.clone(),
            std::convert::identity,
            |error, _| panic!("{error}"),
            cx,
        );
        (stream, feed, ViewWorkCounter::install(cx))
    });
    if initial {
        publish(&source, Some((BridgeClosingStep::FinishingWork, "finishing_work")));
        app.settle().unwrap();
    }
    let idle_draws = Rc::new(Cell::new(0));
    let drawn = idle_draws.clone();
    let (handle, input) = mount(app, 360., 120., move |_, cx| {
        let strings = english().into_entity(cx);
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        let view = cx.new(|cx| {
            GpuiProgressContainer::new(
                strings,
                theme,
                look,
                move |_, _| {
                    drawn.set(drawn.get() + 1);
                    div().debug_selector(|| "idle".into()).into_any_element()
                },
                cx,
            )
        });
        GpuiProgressContainer::follow(&view, &stream.only(), ProgressStep::closing, cx);
        cx.new(|_| StepFixture { view, stream, _feed: feed })
    })
    .await;
    StepWindow { source, handle, input, counter, idle_draws }
}

fn track_bounds(input: &mut HarnessWindow) -> Option<Bounds<ScaledPixels>> {
    let color = gpui::solid_background(theme().color(GpuiThemeColor::HAIRLINE));
    input.visual.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.background == color && quad.bounds.size.height.as_f32() == 4.)
            .map(|quad| quad.bounds)
    })
}

fn accent_bounds(input: &mut HarnessWindow) -> Option<Bounds<ScaledPixels>> {
    let color = gpui::solid_background(theme().accent());
    input.visual.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.background == color)
            .map(|quad| quad.bounds)
    })
}

#[gpui::test]
async fn running_step_keeps_its_height(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { source, mut input, counter, .. } =
        step_fixture(&app, ProgressLook::Line, true).await;
    let height = input.visual.debug_bounds("after-step").unwrap().origin.y;
    let track = track_bounds(&mut input).unwrap();
    assert_eq!(height.as_f32(), track.bottom().as_f32(), "the line ends at its bar");
    counter.take();
    publish(&source, Some((BridgeClosingStep::StoppingImports, "stopping_imports")));
    app.settle().unwrap();
    assert_eq!(input.visual.debug_bounds("after-step").unwrap().origin.y, height);
    assert_eq!(track_bounds(&mut input), Some(track));
    WorkBudget::discrete("Show the next closing step").check(&counter.take()).unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn step_without_bar(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { mut input, .. } = step_fixture(&app, ProgressLook::Note, true).await;
    assert!(input.visual.debug_bounds("idle").is_none());
    assert!(track_bounds(&mut input).is_none());
    let texts = input.painted_texts();
    let (_, name) = texts
        .iter()
        .find(|(words, _)| words == "Finishing background work…")
        .unwrap_or_else(|| panic!("the line shows no step's name: {texts:?}"));
    assert_eq!(input.visual.debug_bounds("after-step").unwrap().origin.y, name.bottom());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn step_running_at_first_layout(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { mut input, idle_draws, .. } =
        step_fixture(&app, ProgressLook::Line, true).await;
    assert_eq!(idle_draws.get(), 0, "the first layout has no idle content");
    assert!(input.visual.debug_bounds("idle").is_none());
    assert_eq!(track_bounds(&mut input).unwrap().size.width.as_f32(), 200.);
    input.activate_accessibility();
    app.settle().unwrap();
    let tree = input.tree();
    assert!(tree["nodes"].as_object().unwrap().values().any(|node| {
        node["aria"]["role"] == "ProgressIndicator"
            && node["aria"]["label"] == "Finishing background work…"
    }));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// A redraw of the window around the bar reuses the bar, which a screen reader
/// still finds.
#[gpui::test]
async fn a_screen_reader_finds_the_bar_after_the_window_redraws(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { source: _source, handle, mut input, counter, .. } =
        step_fixture(&app, ProgressLook::Line, true).await;
    input.activate_accessibility();
    app.settle().unwrap();
    let before = input.accessible_node("ProgressIndicator", "Finishing background work…");
    counter.take();

    app.cx.update(|cx| handle.update(cx, |_, _, cx| cx.notify())).unwrap();
    app.settle().unwrap();
    WorkBudget::discrete("Redraw the window around a bar")
        .allow_renders(std::any::type_name::<GpuiProgressTrack>(), 0, "The bar did not change")
        .check(&counter.take())
        .unwrap();
    assert_eq!(input.accessible_node("ProgressIndicator", "Finishing background work…"), before);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn step_starting_and_ending(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { source, mut input, counter, .. } =
        step_fixture(&app, ProgressLook::Line, false).await;
    let idle_position = input.visual.debug_bounds("after-step").unwrap().origin.y;
    assert!(input.visual.debug_bounds("idle").is_some());
    counter.take();
    publish(&source, Some((BridgeClosingStep::FinishingWork, "finishing_work")));
    app.settle().unwrap();
    WorkBudget::discrete("Start a closing step").check(&counter.take()).unwrap();
    assert!(input.visual.debug_bounds("idle").is_none());
    assert!(track_bounds(&mut input).is_some());

    publish(&source, None);
    app.settle().unwrap();
    WorkBudget::discrete("Stop a closing step").check(&counter.take()).unwrap();
    assert!(input.visual.debug_bounds("idle").is_some());
    assert_eq!(input.visual.debug_bounds("after-step").unwrap().origin.y, idle_position);
    assert!(track_bounds(&mut input).is_none());
    app.settle().unwrap();
    assert!(counter.take().is_empty());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

struct TrackFixture {
    track: Entity<GpuiProgressTrack>,
    row: Entity<ListRow>,
}

struct ListRow;

impl Render for ListRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().child("A file waiting to transfer")
    }
}

impl Render for TrackFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            div()
                .w(px(200.))
                .child(self.track.clone().cached(StyleRefinement::default().w(px(200.)).h(px(4.))))
                .child(self.row.clone().cached(StyleRefinement::default())),
            cx,
        )
    }
}

async fn track_fixture(
    app: &FakeApp,
    fixed: bool,
) -> (Entity<GpuiProgressTrack>, HarnessWindow, ViewWorkCounter) {
    let (track, counter) = app.cx.update(|cx| {
        cx.set_reduce_motion(false);
        let motion = MotionSettings::default();
        motion.set_fixed(fixed, cx);
        cx.set_global(motion);
        let track = cx.new(|_| GpuiProgressTrack::new("transfer-track", theme()));
        track.update(cx, |track, cx| {
            track.show(
                "Copying files".into(),
                ProgressFill::Indeterminate,
                FastValueArrival::Current,
                cx,
            )
        });
        (track, ViewWorkCounter::install(cx))
    });
    let leaf = track.clone();
    let (_, input) = mount(app, 200., 44., |_, cx| {
        let row = cx.new(|_| ListRow);
        cx.new(|_| TrackFixture { track: leaf, row })
    })
    .await;
    (track, input, counter)
}

fn frame(app: &FakeApp, input: &mut HarnessWindow, elapsed: Duration) {
    app.cx.executor().advance_clock(elapsed);
    input.visual.update(|window, cx| window.simulate_next_frame(cx));
    app.cx.run_until_parked();
}

fn set(
    track: &Entity<GpuiProgressTrack>,
    app: &FakeApp,
    fill: ProgressFill,
    arrival: FastValueArrival,
) {
    app.cx.update(|cx| {
        track.update(cx, |track, cx| track.show("Copying files".into(), fill, arrival, cx))
    });
    app.cx.run_until_parked();
}

/// The pictures that move in what a window paints of a track that shows `first` and then
/// `then`, at two pixels for each point.
fn moving_pictures(first: ProgressFill, then: ProgressFill) -> Vec<PaintedSprite> {
    let mut painter = Painter::new();
    let track = painter.cx.update(|cx| {
        cx.set_reduce_motion(false);
        let track = cx.new(|_| GpuiProgressTrack::new("transfer-track", theme()));
        track.update(cx, |track, cx| {
            track.show("Copying files".into(), first, FastValueArrival::Current, cx)
        });
        track
    });
    let leaf = track.clone();
    let painted = painter.paint_after(
        size(px(200.), px(44.)),
        |_, cx| {
            let row = cx.new(|_| ListRow);
            cx.new(|_| TrackFixture { track: leaf, row })
        },
        |cx| {
            track.update(cx, |track, cx| {
                track.show("Copying files".into(), then, FastValueArrival::Pushed, cx)
            })
        },
    );
    painted
        .sprites
        .into_iter()
        .filter(|sprite| sprite.animation != SpriteAnimationId::NONE)
        .collect()
}

/// The window moves the pill's picture from a box that starts a pill before the track, where the
/// pill is, and reaches the track's end, so that what is painted over the track covers the pill.
fn assert_pill_crosses(pictures: &[PaintedSprite]) {
    let [pill] = pictures else { panic!("one picture moves, not {pictures:?}") };
    // The track is 200 points and its pill 60, at two pixels for each point.
    assert_eq!(pill.bounds.origin.x.as_f32(), -120.);
    assert_eq!(pill.bounds.size.width.as_f32(), 520.);
    assert_eq!(pill.translation, [0., 0.]);
    assert_eq!(pill.color, Hsla::from(theme().accent()));
}

#[gpui::test]
async fn marches_from_creation(_cx: &mut TestAppContext) {
    let indeterminate = ProgressFill::Indeterminate;
    assert_pill_crosses(&moving_pictures(indeterminate, indeterminate));

    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (_, mut input, counter) = track_fixture(&app, false).await;
    counter.take();
    frame(&app, &mut input, Duration::from_millis(420));
    frame(&app, &mut input, Duration::from_millis(280));
    WorkBudget::discrete("March the pill")
        .allow_draws(0, "The window moves the pill it painted")
        .check(&counter.take())
        .unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn marches_without_a_fraction(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (track, mut input, counter) = track_fixture(&app, false).await;
    set(&track, &app, ProgressFill::Counted(0.4), FastValueArrival::Current);
    let counted = accent_bounds(&mut input).unwrap();
    assert_eq!(counted.size.width.as_f32(), 80.);
    counter.take();
    frame(&app, &mut input, Duration::from_millis(350));
    assert_eq!(accent_bounds(&mut input), Some(counted));
    assert!(counter.take().is_empty());

    set(&track, &app, ProgressFill::Indeterminate, FastValueArrival::Pushed);
    assert!(accent_bounds(&mut input).is_none(), "the counted fill goes");
    assert_pill_crosses(&moving_pictures(ProgressFill::Counted(0.4), ProgressFill::Indeterminate));
    counter.take();
    frame(&app, &mut input, Duration::from_millis(700));
    assert!(counter.take().is_empty());
    set(&track, &app, ProgressFill::Empty, FastValueArrival::Pushed);
    counter.take();
    frame(&app, &mut input, Duration::from_millis(350));
    assert!(accent_bounds(&mut input).is_none());
    assert!(counter.take().is_empty());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn fixed_clock_holds_the_pill(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (_, mut input, counter) = track_fixture(&app, true).await;
    let track = track_bounds(&mut input).unwrap();
    let pill = accent_bounds(&mut input).unwrap();
    assert_eq!((pill.origin.x - track.origin.x).as_f32(), 76.);
    assert_eq!(pill.size.width.as_f32(), 60.);
    counter.take();
    frame(&app, &mut input, Duration::from_millis(700));
    assert_eq!(accent_bounds(&mut input), Some(pill));
    assert!(counter.take().is_empty());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn retargets_from_the_visible_edge(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (track, mut input, counter) = track_fixture(&app, false).await;
    set(&track, &app, ProgressFill::Counted(0.25), FastValueArrival::Current);
    set(&track, &app, ProgressFill::Counted(0.75), FastValueArrival::Pushed);
    frame(&app, &mut input, Duration::from_millis(125));
    let halfway = accent_bounds(&mut input).unwrap();
    assert_eq!(halfway.size.width.as_f32(), 100.);
    counter.take();

    set(&track, &app, ProgressFill::Counted(0.4), FastValueArrival::Pushed);
    assert!(counter.take().is_empty());
    assert_eq!(accent_bounds(&mut input), Some(halfway));
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 90.);
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 80.);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn a_current_value_shows_at_once(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (track, mut input, counter) = track_fixture(&app, false).await;
    set(&track, &app, ProgressFill::Counted(0.25), FastValueArrival::Current);
    set(&track, &app, ProgressFill::Counted(0.75), FastValueArrival::Pushed);
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 100.);
    counter.take();

    set(&track, &app, ProgressFill::Counted(0.35), FastValueArrival::Current);
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 70.);
    WorkBudget::discrete("Show a current value during a glide").check(&counter.take()).unwrap();
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 70.);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn a_bar_glides(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (track, mut input, counter) = track_fixture(&app, false).await;
    counter.take();

    set(&track, &app, ProgressFill::Counted(0.2), FastValueArrival::Pushed);
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 40.);
    WorkBudget::discrete("Show the first share").check(&counter.take()).unwrap();

    set(&track, &app, ProgressFill::Counted(0.5), FastValueArrival::Pushed);
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 70.);
    frame(&app, &mut input, Duration::from_millis(125));
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 100.);
    counter.take();

    set(&track, &app, ProgressFill::Counted(1.), FastValueArrival::Pushed);
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 200.);
    WorkBudget::discrete("Show a finished share").check(&counter.take()).unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn changing_the_step_key_ignores_a_late_value(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let StepWindow { source, handle, mut input, counter, .. } =
        step_fixture(&app, ProgressLook::Line, true).await;
    let progress = BridgeClosingProgress {
        step: BridgeClosingStep::StoppingPlayback,
        key: "core.library.closing_step.stopping_playback".into(),
    };
    source.owe(Ok(vec![(b"next".to_vec(), Some(progress))]));
    app.settle().unwrap();
    app.cx.update(|cx| {
        let (view, stream) =
            handle.read(cx).map(|root| (root.view.clone(), root.stream.clone())).unwrap();
        GpuiProgressContainer::follow(&view, &stream.source(b"next"), ProgressStep::closing, cx);
    });
    app.settle().unwrap();
    let before = track_bounds(&mut input).unwrap();
    counter.take();
    publish(&source, Some((BridgeClosingStep::StoppingImports, "stopping_imports")));
    app.settle().unwrap();
    assert!(counter.take().is_empty());
    assert_eq!(track_bounds(&mut input), Some(before));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

async fn check_motion_budget(refresh: Duration, pill_frames: usize, glide_limit: usize) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (track, mut input, counter) = track_fixture(&app, false).await;
    counter.take();
    for _ in 0..pill_frames {
        frame(&app, &mut input, refresh);
    }
    WorkBudget::discrete("Move an unknown-length pill")
        .allow_draws(0, "The window moves the pill it painted")
        .check(&counter.take())
        .unwrap();

    set(&track, &app, ProgressFill::Counted(0.2), FastValueArrival::Current);
    counter.take();
    set(&track, &app, ProgressFill::Counted(0.8), FastValueArrival::Pushed);
    for _ in 0..glide_limit {
        frame(&app, &mut input, refresh);
    }
    WorkBudget::discrete("Glide to a counted fraction")
        .allow_draws(glide_limit, "The fill moves for 250 milliseconds")
        .allow_renders(std::any::type_name::<ListRow>(), 0, "The track does not update the row")
        .check(&counter.take())
        .unwrap();
    assert_eq!(accent_bounds(&mut input).unwrap().size.width.as_f32(), 160.);
    frame(&app, &mut input, refresh);
    assert!(counter.take().is_empty());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn motion_at_60_hz(_cx: &mut TestAppContext) {
    check_motion_budget(Duration::from_nanos(16_666_667), 84, GLIDE_AT_60_HZ_DRAWS).await;
}

#[gpui::test]
async fn motion_at_120_hz(_cx: &mut TestAppContext) {
    check_motion_budget(Duration::from_nanos(8_333_334), 168, GLIDE_AT_120_HZ_DRAWS).await;
}
