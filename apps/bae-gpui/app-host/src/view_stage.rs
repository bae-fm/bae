//! A settled window of one of the now playing bar's views, over a fake playback.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    line_clock::LineNow,
    strings::Strings,
    theme::{AccentChoice, GpuiTheme, GpuiWindowTheme, ThemeOpacity},
    BridgeConfig, BridgeError, BridgePlaybackTimeline, BridgePlaybackValueState, BridgeQueueStatus,
    BridgeRepeatMode, BridgeTimelinePoint, BridgeTrackBuffered, BridgeTrackBufferedChange,
};
use bae_gpui_bae_kit_services::{send_command, CastStore, Playback, PlaybackStore};
use bae_gpui_bae_kit_store::{LatestFeed, LatestStream, UnansweredCount};
use bae_gpui_bae_kit_views::{shot_elements::Role, view_work_counter::ViewWorkCounter};
use bae_gpui_components::{GpuiSeekBar, GpuiSlimTrack, SeekBarKind};
use bae_gpui_fake_core::{
    fake_config, fake_current_track, FakePlayback, FakeStream, OwedAnswers, RecordedCall,
};
use bae_gpui_now_playing::{GpuiPlaybackProgress, GpuiVolumeSlider};
use bae_gpui_shots_harness::bundled_text_system;
use bae_gpui_test_support::{test_strings::english, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, ParentElement,
    Pixels, Point, Render, Styled, TestAppContext, TestDispatcher, Window, WindowOptions,
};
use serde_json::Value;

use crate::{component_window::dark_theme, followed_stores::held_parts};

const FRAME: Duration = Duration::from_nanos(16_666_667);

/// The moment the stage's clock reads as it opens.
const START: i64 = 1_800_000_000_000;

/// The track that the stage's lines and held parts belong to.
pub const TRACK: &str = "track";

/// The stretches `window` paints in the tint that `theme` gives the parts of a track that are
/// here, as shares of the `width` from `left`: where each starts and how long it is.
pub fn painted_parts(
    window: &mut HarnessWindow,
    theme: GpuiTheme,
    left: Pixels,
    width: Pixels,
) -> Vec<(f32, f32)> {
    let tint: gpui::Background = theme.accent().opacity(ThemeOpacity::TINT_STRONG).into();
    let (left, width) = (f32::from(left), f32::from(width));
    let mut parts: Vec<_> = window.visual.update(|window, _| {
        window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background == tint)
            .map(|quad| {
                let start = (quad.bounds.origin.x.as_f32() - left) / width;
                (start, quad.bounds.size.width.as_f32() / width)
            })
            .collect()
    });
    // GPUI paints a rounded quad as strips, each with the whole quad's bounds.
    parts.dedup();
    parts
}

struct Root<View> {
    view: Entity<View>,
    width: Pixels,
}

impl<View: Render> Render for Root<View> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().flex().w(self.width).child(self.view.clone()), cx)
    }
}

/// What the views draw from, and what they ask of core.
pub struct Sources {
    pub store: Entity<PlaybackStore>,
    pub config: Entity<BridgeConfig>,
    pub cast: CastStore,
    pub playback: Arc<FakePlayback>,
    pub buffered: Arc<FakeStream<BridgeTrackBufferedChange>>,
    pub now: LineNow,
    /// Each share the seek bar asked to seek to.
    pub seeks: Rc<RefCell<Vec<f64>>>,
    /// Each choice a click on the first clock sent.
    pub countdown_choices: Rc<RefCell<Vec<bool>>>,
    /// Each failure of a volume write that the slider handed on.
    pub volume_failures: Rc<RefCell<Vec<BridgeError>>>,
    _feed: LatestFeed<BridgeTrackBuffered>,
}

impl Sources {
    fn new(line: &OwedAnswers, cx: &mut gpui::App) -> Self {
        let buffered = FakeStream::new(line, "feed_track_buffered");
        let (track_buffered, feed) = LatestStream::track_buffered(
            buffered.clone(),
            |error, _| panic!("the buffered feed failed ({error})"),
            cx,
        );
        let store = cx.new(|cx| {
            PlaybackStore::new(
                track_buffered,
                UnansweredCount::default(),
                |error| panic!("the upcoming list could not close its read ({error})"),
                cx,
            )
        });
        let executor = cx.background_executor().clone();
        let opened: Instant = executor.now();
        Self {
            store,
            config: cx.new(|_| fake_config("library")),
            cast: CastStore::new(cx),
            playback: Arc::new(FakePlayback {
                line: line.clone(),
                write: Some(Ok(())),
                play: None,
                settings: None,
            }),
            buffered,
            now: Rc::new(move || {
                START + executor.now().saturating_duration_since(opened).as_millis() as i64
            }),
            seeks: Rc::default(),
            countdown_choices: Rc::default(),
            volume_failures: Rc::default(),
            _feed: feed,
        }
    }

    pub fn progress(&self, cx: &mut Context<GpuiPlaybackProgress>) -> GpuiPlaybackProgress {
        let (strings, theme) = look(cx);
        let seeks = self.seeks.clone();
        let choices = self.countdown_choices.clone();
        GpuiPlaybackProgress::new(
            &self.store,
            &self.config,
            strings,
            theme,
            self.now.clone(),
            Rc::new(|bug| panic!("{bug}")),
            move |share, _| seeks.borrow_mut().push(share),
            move |show, _| choices.borrow_mut().push(show),
            cx,
        )
    }

    pub fn preview(&self, cx: &mut Context<GpuiSeekBar>) -> GpuiSeekBar {
        let (strings, theme) = look(cx);
        let seeks = self.seeks.clone();
        GpuiSeekBar::new(
            SeekBarKind::Preview,
            strings,
            theme,
            self.now.clone(),
            Rc::new(|bug| panic!("{bug}")),
            move |share, _| seeks.borrow_mut().push(share),
            cx,
        )
    }

    /// A bare track that follows the held parts of the stage's track.
    pub fn held_track(&self, cx: &mut Context<GpuiSlimTrack>) -> GpuiSlimTrack {
        let (_, theme) = look(cx);
        let mut track = GpuiSlimTrack::new("seek-bar-track", "Position".into(), theme, cx);
        let source = self.store.read(cx).track_buffered(Some(TRACK));
        track.hold(source, cx);
        track
    }

    pub fn volume(
        &self,
        cx: &mut Context<GpuiVolumeSlider<FakePlayback>>,
    ) -> GpuiVolumeSlider<FakePlayback> {
        let (strings, theme) = look(cx);
        let failures = self.volume_failures.clone();
        let mutes = self.playback.clone();
        GpuiVolumeSlider::new(
            &self.store,
            self.cast.clone(),
            self.playback.clone(),
            UnansweredCount::default(),
            move |error, _| failures.borrow_mut().push(error),
            move |muted, cx| {
                let write = mutes.clone().set_muted(muted);
                send_command(&UnansweredCount::default(), write, cx, |answer, _| {
                    answer.expect("the mute is stored");
                });
            },
            strings,
            theme,
            cx,
        )
    }
}

fn look<View>(cx: &mut Context<View>) -> (Entity<Strings>, Entity<GpuiWindowTheme>) {
    let theme = dark_theme(AccentChoice::Mint);
    (english().into_entity(cx), GpuiWindowTheme::fixed(theme, cx))
}

/// What the window shows.
#[derive(Debug, Default)]
pub struct Shown {
    /// The words it paints, in paint order.
    pub words: Vec<String>,
    /// Each slider's and button's name, and a slider's percent.
    pub controls: Vec<(String, Option<String>)>,
}

impl Shown {
    /// What `window` shows now.
    pub fn painted(window: &mut HarnessWindow) -> Self {
        let mut shown = Self::default();
        for (semantics, _) in window.painted_semantics() {
            match semantics.role {
                Role::Text => shown.words.extend(semantics.label),
                _ => shown.controls.extend(semantics.label.map(|label| (label, semantics.value))),
            }
        }
        shown
    }

    pub fn percent(&self, name: &str) -> &str {
        self.controls
            .iter()
            .find(|(label, _)| label == name)
            .and_then(|(_, value)| value.as_deref())
            .unwrap_or_else(|| panic!("no slider is named {name}: {self:?}"))
    }

    pub fn has(&self, name: &str) -> bool {
        self.controls.iter().any(|(label, _)| label == name)
    }
}

/// An 800 by 600 window of one view, settled.
pub struct ViewStage<View: Render> {
    pub cx: TestAppContext,
    pub window: HarnessWindow,
    pub view: Entity<View>,
    pub sources: Sources,
    pub line: OwedAnswers,
    settling: Settling,
    work: ViewWorkCounter,
}

impl<View: Render> ViewStage<View> {
    /// Open the view that `build` makes, `width` wide, once `set_up` filled its sources.
    pub async fn open(
        width: Pixels,
        set_up: impl FnOnce(&mut Sources, &mut gpui::App),
        build: impl FnOnce(&Sources, &mut Context<View>) -> View,
    ) -> Self {
        let fonts = bundled_text_system().expect("the test uses the shipped fonts");
        let cx = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, fonts);
        let line = OwedAnswers::default();
        let (settling, work, sources, view, opening) = cx.update(|cx| {
            let settling = Settling::install(cx, line.clone());
            let work = ViewWorkCounter::install(cx);
            let mut sources = Sources::new(&line, cx);
            set_up(&mut sources, cx);
            let view = cx.new(|cx| build(&sources, cx));
            let shown = view.clone();
            let opening = cx.open_window(WindowOptions::default(), move |_, cx| {
                cx.new(|_| Root { view: shown, width })
            });
            (settling, work, sources, view, opening)
        });
        cx.run_until_parked();
        let mut window = HarnessWindow::new(opening.await.unwrap().into(), &cx);
        window.visual.update(|window, _| window.activate_window());
        window.set_viewport();
        let stage = Self { cx, window, view, sources, line, settling, work };
        stage.settle();
        stage.work.take();
        stage
    }

    pub fn settle(&self) {
        self.settling.wait(&self.cx, |_| 0).unwrap();
    }

    pub fn settle_at(&self, frame: Duration) {
        self.settling.wait_with_frame_interval(&self.cx, frame, |_| 0).unwrap();
    }

    /// Hold the work done since the last check to `budget`.
    pub fn check(&self, budget: WorkBudget) {
        self.settle();
        budget.check(&self.work.take()).unwrap();
    }

    /// The draws since the last check, once the window settles at `frame`.
    pub fn draws_at(&self, frame: Duration) -> usize {
        self.settle_at(frame);
        self.work.take().values().map(|window| window.draws).sum()
    }

    /// Let `time` pass, as the line's clock and the clocks' timer both read it.
    pub fn advance(&self, time: Duration) {
        self.cx.executor().advance_clock(time);
        self.cx.run_until_parked();
    }

    /// Let `time` pass a frame of a 60 Hz display at a time, running the frame callbacks that the
    /// window asked for. A moving line wakes its views from timers that settling does not wait
    /// for, so a test of one lets the time pass this way.
    pub fn run(&mut self, time: Duration) {
        self.run_at(FRAME, time);
    }

    /// [`Self::run`] on a display that draws a frame each `frame`.
    pub fn run_at(&mut self, frame: Duration, time: Duration) {
        let mut left = time;
        while !left.is_zero() {
            let step = left.min(frame);
            left -= step;
            self.advance(step);
            self.window.visual.update(|window, cx| {
                let callbacks = window.simulate_next_frame(cx);
                ViewWorkCounter::callbacks(window, cx, callbacks);
            });
            self.cx.run_until_parked();
        }
    }

    /// The draws since the last check, without waiting for the window to settle.
    pub fn drawn(&self) -> usize {
        self.work.take().values().map(|window| window.draws).sum()
    }

    /// The draws and the frame callbacks since the last check, without waiting for the window to
    /// settle.
    pub fn draws_and_callbacks(&self) -> (usize, usize) {
        let work = self.work.take();
        work.values().fold((0, 0), |(draws, callbacks), window| {
            (draws + window.draws, callbacks + window.callbacks)
        })
    }

    pub fn now(&self) -> i64 {
        (self.sources.now)()
    }

    /// A line of the track, which was at `position_ms` as the stage's clock reads now.
    pub fn point(
        &self,
        position_ms: i64,
        duration_ms: Option<u64>,
        moving: bool,
        seeks: u64,
    ) -> BridgeTimelinePoint {
        BridgeTimelinePoint {
            track_id: TRACK.into(),
            position_ms,
            duration_ms,
            moving,
            at_ms: self.now(),
            seeks,
        }
    }

    pub fn apply(&self, library: Option<BridgeTimelinePoint>) {
        self.cx.update(|cx| {
            self.sources.store.update(cx, |store, cx| {
                store.apply_timeline(BridgePlaybackTimeline { library, preview: None }, cx)
            })
        });
    }

    /// Core's next buffered value of `track`, or that it has none.
    pub fn hold_parts(&self, track: &str, spans: Option<&[(f64, f64)]>) {
        self.sources.buffered.owe(Ok(held_parts(track, spans)));
    }

    /// Core's volume, mute and queue status.
    pub fn set_volume(sources: &Sources, volume: f32, muted: bool, cx: &mut gpui::App) {
        sources.store.update(cx, |store, cx| {
            store.apply_level(volume, muted, cx);
            store.apply_queue_status(
                BridgeQueueStatus {
                    context: None,
                    shuffled: false,
                    repeat_mode: BridgeRepeatMode::Off,
                    has_next: false,
                    has_previous: false,
                    is_empty: true,
                },
                cx,
            );
        });
    }

    /// Core's playback value says the track plays.
    pub fn play_track(sources: &Sources, cx: &mut gpui::App) {
        sources.store.update(cx, |store, cx| {
            store.apply(BridgePlaybackValueState::Playing { track: fake_current_track(TRACK) }, cx)
        });
    }

    /// What the window shows. Reading it draws once, which no later check counts.
    pub fn shown(&mut self) -> Shown {
        self.cx.run_until_parked();
        let shown = Shown::painted(&mut self.window);
        self.work.take();
        shown
    }

    /// The point `share` of the way along the control named by `selector`.
    pub fn along(&mut self, selector: &'static str, share: f32) -> Point<Pixels> {
        let bounds = self
            .window
            .visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("the window has no {selector}"));
        point(bounds.origin.x + bounds.size.width * share, bounds.center().y)
    }

    pub fn press(&mut self, at: Point<Pixels>) {
        self.window.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    }

    /// Move the pointer with no button held.
    pub fn hover(&mut self, at: Point<Pixels>) {
        self.window.visual.simulate_mouse_move(at, None, Modifiers::none());
    }

    pub fn drag_to(&mut self, at: Point<Pixels>) {
        self.window.visual.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    }

    pub fn release(&mut self, at: Point<Pixels>) {
        self.window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    }

    /// [`painted_parts`] of this window, in the stage's tint.
    pub fn painted_parts(&mut self, left: Pixels, width: Pixels) -> Vec<(f32, f32)> {
        let theme = dark_theme(AccentChoice::Mint);
        painted_parts(&mut self.window, theme, left, width)
    }

    /// The changes the views sent to playback, in order.
    pub fn writes(&self) -> Vec<RecordedCall> {
        let change = |call: &RecordedCall| {
            call.name.starts_with("set_") || call.name == "cancel_volume_drag"
        };
        self.line.calls().into_iter().filter(change).collect()
    }

    /// The role and name of each named node of the accessibility tree, in the order a screen
    /// reader reads them.
    pub fn read_order(&mut self) -> Vec<(String, String)> {
        let named = |node: Value| {
            let label = node["aria"]["label"].as_str()?;
            let role = node["aria"]["role"].as_str().expect("a node has a role");
            Some((role.into(), label.into()))
        };
        self.window.read_in_order().into_iter().filter_map(named).collect()
    }

    /// Move the keyboard to the next tab stop, and give the name of what takes it.
    pub fn tab(&mut self) -> String {
        self.window.visual.update(|window, cx| window.focus_next(cx));
        self.settle();
        let aria = self.window.focused_aria();
        let label = aria["label"].as_str();
        label.unwrap_or_else(|| panic!("the focused node has no name: {aria}")).into()
    }

    pub fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}
