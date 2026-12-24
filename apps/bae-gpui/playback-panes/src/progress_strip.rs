//! The now-playing card's readout of where playback is: a bar and the elapsed
//! time, moving along the playing track's line. It takes no input.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_seek_bar,
    line_clock::{BridgeClockFaces, LineNow, LineTicker},
    playback_line::PlaybackLine,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_services::PlaybackStore;
use bae_gpui_bae_kit_views::{
    playback_fill, shot_elements::shot_painted_text, view_work_counter::ViewWorkCounter,
    GlideFrames, TickingLabel,
};
use bae_gpui_components::{clock_color, clock_label, measure_clock, GpuiProgress, ProgressFill};
use gpui::{
    div, px, AnyView, App, Context, Entity, IntoElement, ParentElement, Pixels, Render,
    StyleRefinement, Styled, TextAlign, ViewElement, Window,
};

pub struct GpuiProgressStrip {
    /// The playing track's line; `None` while there is none.
    line: Option<PlaybackLine>,
    now: LineNow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    frames: GlideFrames,
    elapsed: Entity<TickingLabel>,
    ticker: LineTicker,
}

impl GpuiProgressStrip {
    /// How tall the strip is.
    pub(crate) const HEIGHT: Pixels = px(10.);

    /// The strip as a cached view, so that a draw of the window renders it only
    /// when it changed.
    pub(crate) fn cached(strip: &Entity<Self>) -> ViewElement<AnyView> {
        let style = StyleRefinement::default().w_full().flex_none().h(Self::HEIGHT);
        AnyView::from(strip.clone()).cached(style)
    }

    pub fn new(
        store: &Entity<PlaybackStore>,
        now: LineNow,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let line = store.read(cx).track_line().clone();
        cx.observe(&line, |strip, line, cx| strip.follow(line.read(cx).clone(), cx)).detach();
        cx.observe(&strings, |strip, _, cx| strip.follow_strings(cx)).detach();
        cx.observe(&theme, |strip, _, cx| {
            let color = clock_color(&strip.theme, cx);
            strip.elapsed.update(cx, |label, cx| label.set_color(color, cx));
            cx.notify();
        })
        .detach();
        // The time ends the strip, on the side the text ends at.
        let align = if TextDirection::translated(strings.read(cx)).is_rtl() {
            TextAlign::Left
        } else {
            TextAlign::Right
        };
        let elapsed = clock_label(true, align, &strings, &theme, &report_bug, cx);
        let mut strip = Self {
            line: None,
            now,
            strings,
            theme,
            frames: GlideFrames::default(),
            elapsed,
            ticker: LineTicker::default(),
        };
        strip.follow(line.read(cx).clone(), cx);
        strip
    }

    /// Draw `line` from now on, or nothing.
    fn follow(&mut self, line: Option<PlaybackLine>, cx: &mut Context<Self>) {
        self.line = line;
        self.show_elapsed(cx);
        self.schedule_tick(cx);
        cx.notify();
    }

    /// The language sets how wide the clock can read, and its words.
    fn follow_strings(&mut self, cx: &mut Context<Self>) {
        measure_clock(&self.elapsed, true, &self.strings, cx);
        self.show_elapsed(cx);
        cx.notify();
    }

    /// Sets the label to where the line is now, or empties it.
    fn show_elapsed(&mut self, cx: &mut Context<Self>) {
        let now = (self.now)();
        let clock = self
            .line
            .as_ref()
            .map(|line| bridge_seek_bar(line.position_at(now), line.duration_ms, false).leading);
        let strings = self.strings.clone();
        self.elapsed.update(cx, |label, cx| label.show_clock(clock, &strings, cx));
    }

    fn schedule_tick(&mut self, cx: &mut Context<Self>) {
        let now = (self.now)();
        self.ticker.schedule(
            self.line.as_ref(),
            BridgeClockFaces::Elapsed,
            now,
            cx,
            |strip, cx| {
                strip.show_elapsed(cx);
                strip.schedule_tick(cx);
            },
        );
    }

    fn timeline(&self, _: &App) -> Option<(&PlaybackLine, i64)> {
        Some((self.line.as_ref()?, (self.now)()))
    }
}

impl Render for GpuiProgressStrip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let name = text!(strings, Localizable, "Playback position").into_owned().into();
        let fill = self.timeline(cx).map_or(ProgressFill::Empty, |(line, now)| {
            ProgressFill::Counted(playback_fill(line, now, cx).0 as f32)
        });
        let (frames, view) = (self.frames.clone(), cx.weak_entity());
        let bar = GpuiProgress::bar(
            "playing-track-position",
            name,
            fill,
            self.theme.read(cx).theme(),
            move |bounds, window, cx| {
                frames.paint_playback(bounds.size.width, view, Self::timeline, window, cx);
            },
            cx,
        );
        let elapsed = self.elapsed.read(cx).text().clone();
        let time = TickingLabel::cached(&self.elapsed, window, cx);
        direction
            .row(div())
            .w_full()
            .h(Self::HEIGHT)
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(div().flex_1().min_w_0().child(bar))
            .child(
                GpuiThemeTextStyle::FINE
                    .styled_div(true)
                    .flex_none()
                    .text_color(clock_color(&self.theme, cx))
                    .child(shot_painted_text(time, elapsed, cx)),
            )
    }
}
