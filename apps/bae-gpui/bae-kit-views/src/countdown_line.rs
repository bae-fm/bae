//! A line that counts down to a moment, as wide as the widest of the seconds it counts down
//! through, so that a second lays nothing else out.

use std::{rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::CountdownWords,
    strings::Strings,
    text_direction::TextDirection,
    theme::{AppearanceColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeCountdown,
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, StyleRefinement, Styled, TextAlign, Window,
};

use crate::{
    shot_elements::shown_painted_text, view_work_counter::ViewWorkCounter, CountdownTimeline,
    TickingLabel,
};

/// The countdown line, drawn again only as its seconds, language or theme change.
pub struct CountdownLine {
    countdown: BridgeCountdown,
    timeline: Entity<CountdownTimeline>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    style: &'static GpuiThemeTextStyle,
    ink: AppearanceColor,
    /// Made again with each language and theme, which change what it can show.
    label: Entity<TickingLabel>,
    report_bug: Rc<dyn Fn(&str)>,
}

impl CountdownLine {
    pub fn new(
        countdown: BridgeCountdown,
        style: &'static GpuiThemeTextStyle,
        ink: AppearanceColor,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: SystemTime,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let timeline = cx.new(|cx| CountdownTimeline::new(countdown.clone(), now, cx));
        let label = Self::label(
            &countdown,
            &timeline,
            &strings,
            &theme,
            style,
            ink,
            report_bug.clone(),
            cx,
        );
        cx.observe(&timeline, |line, _, cx| {
            let words = line.words(cx);
            line.label.update(cx, |label, cx| label.show(words, cx));
            cx.notify();
        })
        .detach();
        cx.observe(&strings, |line, _, cx| line.make_label(cx)).detach();
        cx.observe(&theme, |line, _, cx| line.make_label(cx)).detach();
        Self { countdown, timeline, strings, theme, style, ink, label, report_bug }
    }

    /// The line as its parent embeds it, one line high and drawn again only for itself.
    pub fn element(line: &Entity<Self>, cx: &App) -> AnyElement {
        let height =
            line.read(cx).style.line_height.expect("a countdown's style has a line height");
        AnyView::from(line.clone())
            .cached(StyleRefinement::default().w_full().h(height))
            .into_any_element()
    }

    /// The label of the line.
    fn label(
        countdown: &BridgeCountdown,
        timeline: &Entity<CountdownTimeline>,
        strings: &Entity<Strings>,
        theme: &Entity<GpuiWindowTheme>,
        style: &'static GpuiThemeTextStyle,
        ink: AppearanceColor,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Entity<TickingLabel> {
        let timeline = timeline.read(cx);
        let strings = strings.read(cx);
        let words = countdown.lines_to_measure(timeline.seconds(), strings);
        let words: Vec<SharedString> = words.into_iter().map(SharedString::from).collect();
        let line: SharedString = timeline.line(strings).into();
        let align = if TextDirection::translated(strings).is_rtl() {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let color = theme.read(cx).theme().color(ink);
        cx.new(|cx| {
            let mut label = TickingLabel::new(
                line.clone(),
                style.tabular_font(),
                style.size,
                style.line_height.expect("a countdown's style has a line height"),
                color.into(),
                align,
                move |bug| report_bug(bug),
            )
            .sized_by(words);
            label.show(line, cx);
            label
        })
    }

    fn make_label(&mut self, cx: &mut Context<Self>) {
        self.label = Self::label(
            &self.countdown,
            &self.timeline,
            &self.strings,
            &self.theme,
            self.style,
            self.ink,
            self.report_bug.clone(),
            cx,
        );
        cx.notify();
    }

    fn words(&self, cx: &App) -> SharedString {
        self.timeline.read(cx).line(self.strings.read(cx)).into()
    }
}

impl Render for CountdownLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let direction = TextDirection::translated(self.strings.read(cx));
        self.style
            .styled_div(true)
            .font(self.style.tabular_font())
            .w_full()
            .text_color(self.theme.read(cx).theme().color(self.ink))
            .child(direction.row(div()).child(shown_painted_text(
                self.label.clone(),
                self.words(cx),
                cx,
            )))
    }
}
