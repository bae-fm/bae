//! The seek bar: the track between its two clocks.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_seek_bar,
    line_clock::{BridgeClockFaces, LineNow, LineTicker},
    playback_line::{PlaybackLine, SeekDrop},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeTrackBuffered,
};
use bae_gpui_bae_kit_store::LatestSource;
use bae_gpui_bae_kit_views::{
    shot_elements::shot_painted_text, view_work_counter::ViewWorkCounter, TickingLabel,
};
use gpui::{
    div, prelude::FluentBuilder, px, App, AppContext, ClickEvent, Context, Div, Entity, Hsla,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, TextAlign, Window,
};

use crate::slim_track::{GpuiSlimTrack, SlimTrackEvent, TrackLevel};

type ShowRemainingTime = Box<dyn Fn(bool, &mut App)>;
type Seek = Box<dyn Fn(f64, &mut App)>;

/// How strongly the clocks show while nothing plays.
const IDLE_ALPHA: f32 = 0.5;

/// What the seek bar is for.
pub enum SeekBarKind {
    /// The playing track: both clocks read 0:00 while nothing plays, and a click on the first one
    /// sends the choice of whether it counts down.
    PlayingTrack { on_show_remaining_time: ShowRemainingTime },
    /// A preview clip: the clocks are empty while none plays, and the first counts up.
    Preview,
}

/// A seek slider between its clocks, moving along a playback line.
pub struct GpuiSeekBar {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    now: LineNow,
    on_seek: Seek,
    on_show_remaining_time: Option<ShowRemainingTime>,
    elapsed: Entity<TickingLabel>,
    duration: Entity<TickingLabel>,
    track: Entity<GpuiSlimTrack>,
    /// `None` while nothing plays.
    line: Option<PlaybackLine>,
    show_remaining_time: bool,
    /// The position under the pointer while the person drags.
    dragged_ms: Option<i64>,
    /// The drop that waits for playback to count its seek.
    drop: Option<SeekDrop>,
    ticker: LineTicker,
}

impl GpuiSeekBar {
    pub fn new(
        kind: SeekBarKind,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: LineNow,
        report_bug: Rc<dyn Fn(&str)>,
        on_seek: impl Fn(f64, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let elapsed = clock_label(true, TextAlign::Right, &strings, &theme, &report_bug, cx);
        let duration = clock_label(false, TextAlign::Left, &strings, &theme, &report_bug, cx);
        let label = SharedString::from(position_label(strings.read(cx)));
        let track = cx.new(|cx| GpuiSlimTrack::new("seek-bar-track", label, theme.clone(), cx));
        cx.subscribe(&track, |bar, _, event, cx| match *event {
            SlimTrackEvent::Dragged(share) => bar.dragged(share, cx),
            SlimTrackEvent::Released(share) => bar.released(share, cx),
        })
        .detach();
        cx.observe(&strings, |bar, _, cx| bar.follow_strings(cx)).detach();
        cx.observe(&theme, |bar, _, cx| {
            let color = clock_color(&bar.theme, cx);
            for label in [&bar.elapsed, &bar.duration] {
                label.update(cx, |label, cx| label.set_color(color, cx));
            }
            cx.notify();
        })
        .detach();
        let on_show_remaining_time = match kind {
            SeekBarKind::PlayingTrack { on_show_remaining_time } => Some(on_show_remaining_time),
            SeekBarKind::Preview => None,
        };
        let mut bar = Self {
            strings,
            theme,
            now,
            on_seek: Box::new(on_seek),
            on_show_remaining_time,
            elapsed,
            duration,
            track,
            line: None,
            show_remaining_time: false,
            dragged_ms: None,
            drop: None,
            ticker: LineTicker::default(),
        };
        bar.follow_line(cx);
        bar
    }

    /// Draw `line` from now on.
    pub fn show(&mut self, line: Option<PlaybackLine>, cx: &mut Context<Self>) {
        if line == self.line {
            return;
        }
        self.line = line;
        if !self
            .drop
            .as_ref()
            .is_some_and(|drop| self.line.as_ref().is_some_and(|line| drop.holds_over(line)))
        {
            self.drop = None;
        }
        if self.line.as_ref().is_none_or(|line| line.duration_ms.is_none()) {
            self.dragged_ms = None;
        }
        self.follow_line(cx);
    }

    /// Whether the first clock counts down the time remaining.
    pub fn set_show_remaining_time(&mut self, show: bool, cx: &mut Context<Self>) {
        if self.show_remaining_time != show {
            self.show_remaining_time = show;
            self.update_clocks(cx);
            self.schedule_tick(cx);
            cx.notify();
        }
    }

    /// Show under the fill the parts of the playing track that `source` says are on this
    /// computer, or none with no source.
    pub fn hold(
        &mut self,
        source: Option<LatestSource<BridgeTrackBuffered>>,
        cx: &mut Context<Self>,
    ) {
        self.track.update(cx, |track, cx| track.hold(source, cx));
    }

    /// Set the fill, the clocks and the clocks' next change from the line and the drop. A track
    /// of unknown length has no share to seek to, so its slider takes no press.
    fn follow_line(&mut self, cx: &mut Context<Self>) {
        let enabled = self.line.as_ref().is_some_and(|line| line.duration_ms.is_some());
        let level = match (&self.drop, &self.line) {
            (Some(drop), _) => TrackLevel::Stands(drop.share),
            (None, Some(line)) => TrackLevel::Follows(line.clone(), self.now.clone()),
            (None, None) => TrackLevel::Stands(0.),
        };
        self.track.update(cx, |track, cx| {
            track.set_enabled(enabled, cx);
            track.set_level(level, cx);
        });
        self.update_clocks(cx);
        self.schedule_tick(cx);
        cx.notify();
    }

    fn counts_down(&self) -> bool {
        self.on_show_remaining_time.is_some() && self.show_remaining_time
    }

    /// Both clocks come from one core projection, so they agree on which clock they show.
    fn update_clocks(&mut self, cx: &mut Context<Self>) {
        let clocks = match &self.line {
            Some(line) => {
                let position = self
                    .dragged_ms
                    .or_else(|| self.drop.as_ref().map(|drop| drop.position_ms))
                    .unwrap_or_else(|| line.position_at((self.now)()));
                Some(bridge_seek_bar(position, line.duration_ms, self.counts_down()))
            }
            None => {
                self.on_show_remaining_time.is_some().then(|| bridge_seek_bar(0, Some(0), false))
            }
        };
        let strings = self.strings.clone();
        for (label, clock) in [
            (&self.elapsed, clocks.map(|clocks| clocks.leading)),
            (&self.duration, clocks.and_then(|clocks| clocks.trailing)),
        ] {
            label.update(cx, |label, cx| label.show_clock(clock, &strings, cx));
        }
    }

    /// The clocks change by themselves only while they show the line's own position.
    fn schedule_tick(&mut self, cx: &mut Context<Self>) {
        let follows = self.drop.is_none() && self.dragged_ms.is_none();
        let faces = if self.counts_down() {
            BridgeClockFaces::Remaining
        } else {
            BridgeClockFaces::Elapsed
        };
        let line = self.line.as_ref().filter(|_| follows);
        self.ticker.schedule(line, faces, (self.now)(), cx, |bar, cx| {
            bar.update_clocks(cx);
            bar.schedule_tick(cx);
        });
    }

    fn dragged(&mut self, share: f64, cx: &mut Context<Self>) {
        self.dragged_ms = self.line.as_ref().and_then(|line| line.position_of(share));
        self.update_clocks(cx);
        self.schedule_tick(cx);
    }

    /// The drop keeps its position and fill on the bar until a line counts a seek past the ones
    /// before it.
    fn released(&mut self, share: f64, cx: &mut Context<Self>) {
        if let Some(line) = &self.line {
            self.drop = SeekDrop::new(share, line, self.drop.as_ref());
        }
        self.dragged_ms = None;
        (self.on_seek)(share, cx);
        self.follow_line(cx);
    }

    fn follow_strings(&mut self, cx: &mut Context<Self>) {
        let label = SharedString::from(position_label(self.strings.read(cx)));
        self.track.update(cx, |track, cx| track.set_label(label, cx));
        for (label, counts_down) in [(&self.elapsed, true), (&self.duration, false)] {
            let widest = self.strings.read(cx).widest_duration_clock(counts_down).into();
            label.update(cx, |label, cx| {
                label.measure(widest, Some(GpuiThemeTextStyle::FINE.tabular_font()), cx)
            });
        }
        self.update_clocks(cx);
        cx.notify();
    }

    /// A click on the first clock sends the choice of whether it counts down.
    fn choose_clock(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(show) = &self.on_show_remaining_time {
            show(!self.show_remaining_time, cx);
        }
    }

    /// A clock as a screen reader reads it, at half strength while nothing plays.
    fn clock(
        &self,
        id: &'static str,
        text: &SharedString,
        label: &Entity<TickingLabel>,
        window: &Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .debug_selector(|| id.into())
            .flex_none()
            .when(self.line.is_none(), |view| view.opacity(IDLE_ALPHA))
            .when(!text.is_empty(), |view| view.role(Role::Label).aria_label(text.clone()))
            .child(TickingLabel::cached(label, window, cx))
    }
}

fn position_label(strings: &Strings) -> String {
    text!(strings, Localizable, "Position").into_owned()
}

fn clock_color(theme: &Entity<GpuiWindowTheme>, cx: &App) -> Hsla {
    theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY).into()
}

/// A clock as wide as the widest it can read in the person's language.
fn clock_label(
    counts_down: bool,
    align: TextAlign,
    strings: &Entity<Strings>,
    theme: &Entity<GpuiWindowTheme>,
    report_bug: &Rc<dyn Fn(&str)>,
    cx: &mut Context<GpuiSeekBar>,
) -> Entity<TickingLabel> {
    let widest = strings.read(cx).widest_duration_clock(counts_down).into();
    let color = clock_color(theme, cx);
    let report_bug = report_bug.clone();
    let style = GpuiThemeTextStyle::FINE;
    cx.new(|_| {
        TickingLabel::new(
            widest,
            style.tabular_font(),
            style.size,
            style.line_height.expect("fine line height"),
            color,
            align,
            move |bug| report_bug(bug),
        )
    })
}

impl Render for GpuiSeekBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let elapsed_text = self.elapsed.read(cx).text().clone();
        let duration_text = self.duration.read(cx).text().clone();
        let elapsed = self
            .clock("seek-bar-elapsed", &elapsed_text, &self.elapsed, window, cx)
            .when(self.on_show_remaining_time.is_some(), |view| {
                view.on_click(cx.listener(Self::choose_clock))
            });
        let duration = self.clock("seek-bar-duration", &duration_text, &self.duration, window, cx);
        // A shot records the words in the text style around them.
        let color = clock_color(&self.theme, cx);
        let words = |view, text, cx: &App| {
            GpuiThemeTextStyle::FINE
                .styled_div(true)
                .flex_none()
                .text_color(color)
                .child(shot_painted_text(view, text, cx))
        };
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(20.))
            .gap(ThemeSpace::GROUP - ThemeSpace::HAIRLINE)
            .child(words(elapsed, elapsed_text, cx))
            .child(div().flex_1().min_w_0().child(GpuiSlimTrack::cached(&self.track)))
            .child(words(duration, duration_text, cx))
    }
}
