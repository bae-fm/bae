use std::{rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{CountdownWords, SidePauseWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
    BridgeCountdown, BridgeSidePausePrompt,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyView, App, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, TextAlign, Window,
};

use crate::{
    control::Control,
    face_shadow,
    focus::ConfirmControl,
    modal_overlay,
    shot_elements::{
        observed, shot_overlay, shot_painted_text, shot_text, Role as ShotRole, Semantics,
    },
    ButtonAction, ButtonKind, CountdownTimeline, GpuiButton, GpuiCheckbox, SheetRequest,
    TickingLabel,
};

const CARD_WIDTH: Pixels = px(500.);

type Answer = Rc<dyn Fn(SidePauseAnswer, &mut Window, &mut App)>;

/// The answer to the pause at the end of a side or disc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidePauseAnswer {
    /// Whether playback keeps pausing between sides or discs.
    pub keep_pausing: bool,
    pub play: bool,
}

/// The card over the window when playback pauses at the end of a side or disc.
/// Each prompt takes its own card, so the box starts checked, as the prompt
/// appears only while the setting is on. A card answers once.
pub struct GpuiSidePause {
    prompt: BridgeSidePausePrompt,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    answer: Answer,
    keep_pausing: bool,
    answered: bool,
    countdown: Option<Entity<CountdownLine>>,
    card_focus: FocusHandle,
    box_focus: FocusHandle,
    close_focus: FocusHandle,
    play_focus: FocusHandle,
}

impl GpuiSidePause {
    pub fn new(
        prompt: BridgeSidePausePrompt,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: SystemTime,
        answer: impl Fn(SidePauseAnswer, &mut Window, &mut App) + 'static,
        report_bug: impl Fn(&str) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let report_bug: Rc<dyn Fn(&str)> = Rc::new(report_bug);
        let countdown = prompt.countdown.clone().map(|countdown| {
            cx.new(|cx| {
                CountdownLine::new(countdown, strings.clone(), theme.clone(), now, report_bug, cx)
            })
        });
        let card_focus = cx.focus_handle();
        Self {
            prompt,
            strings,
            theme,
            answer: Rc::new(answer),
            keep_pausing: true,
            answered: false,
            countdown,
            card_focus,
            box_focus: cx.focus_handle(),
            close_focus: cx.focus_handle(),
            play_focus: cx.focus_handle(),
        }
    }

    /// The card as its window's stack opens it: over the whole window, taking
    /// the keys, and dimmed again under an alert. The card draws its own scrim
    /// and answers Escape itself.
    pub fn sheet(card: &Entity<Self>, cx: &App) -> SheetRequest {
        let focus = card.read(cx).card_focus.clone();
        let theme = card.read(cx).theme.clone();
        let card = card.clone();
        SheetRequest {
            face: Rc::new(move |covered, _, cx| {
                let scrim = theme.read(cx).theme().color(GpuiThemeColor::SCRIM);
                div()
                    .size_full()
                    .relative()
                    .child(card.clone())
                    .when(covered, |face| face.child(div().absolute().inset_0().bg(scrim)))
                    .into_any_element()
            }),
            focus,
            cancel: None,
            scrim: false,
        }
    }

    fn answer(&mut self, play: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.answered {
            return;
        }
        self.answered = true;
        let answer = self.answer.clone();
        answer(SidePauseAnswer { keep_pausing: self.keep_pausing, play }, window, cx);
    }

    /// Checks or clears the box that keeps the pause on.
    pub fn set_keep_pausing(&mut self, keep_pausing: bool, cx: &mut Context<Self>) {
        if self.keep_pausing != keep_pausing {
            self.keep_pausing = keep_pausing;
            cx.notify();
        }
    }

    fn card(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let title = self.prompt.title(strings);
        let message = text!(strings, Core, "core.playback.pause.message").into_owned();
        let box_label = self.prompt.keep_pausing(strings);
        let hint = (!self.keep_pausing).then(|| {
            text!(strings, Localizable, "You can turn this back on in Settings › Playback.")
                .into_owned()
        });
        let close_label = text!(strings, Localizable, "Close").into_owned();
        let play_label = text!(strings, Localizable, "Play").into_owned();
        let entity = cx.entity();
        let toggle = entity.clone();
        let checkbox = GpuiCheckbox {
            control: Control::new("side-pause-keep", box_label, &self.box_focus),
            checked: self.keep_pausing,
            alert: false,
            rtl: direction.is_rtl(),
            theme,
        }
        .on_change(
            move |checked, _, cx| {
                toggle.update(cx, |card, cx| card.set_keep_pausing(*checked, cx));
            },
            cx,
        );
        let close = entity.clone();
        let close = GpuiButton::default().element(
            Control::new("side-pause-close", close_label, &self.close_focus),
            theme,
            ButtonAction::Press,
            move |window, cx| close.update(cx, |card, cx| card.answer(false, window, cx)),
            cx,
        );
        let play = entity.clone();
        let play = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            Control::new("side-pause-play", play_label, &self.play_focus),
            theme,
            ButtonAction::Default,
            move |window, cx| play.update(cx, |card, cx| card.answer(true, window, cx)),
            cx,
        );
        let mut semantics = Semantics::new(ShotRole::Other, "dialog");
        semantics.label = Some(title.clone());
        let card = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("side-pause")
            .debug_selector(|| "side-pause".into())
            .role(Role::Dialog)
            .aria_label(title.clone())
            .track_focus(&self.card_focus)
            .occlude()
            .w(CARD_WIDTH)
            .max_w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::SECTION)
            .rounded(ThemeRadius::PANEL)
            .bg(theme.surfaces().elevated)
            .shadow(face_shadow(theme))
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .on_action(cx.listener(|card, _: &ConfirmControl, window, cx| {
                card.answer(true, window, cx);
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|card, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    card.answer(false, window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(shot_text(title, cx)))
            .child(div().text_color(secondary).child(shot_text(message, cx)))
            .children(self.countdown.clone().map(|countdown| {
                let height = GpuiThemeTextStyle::STRONG.line_height.expect("strong line height");
                AnyView::from(countdown).cached(StyleRefinement::default().w_full().h(height))
            }))
            .child(direction.row(div()).child(checkbox))
            .children(hint.map(|hint| {
                div()
                    .debug_selector(|| "side-pause-hint".into())
                    .text_color(secondary)
                    .child(shot_text(hint, cx))
            }))
            .child(
                direction
                    .row(div())
                    .justify_end()
                    .gap(ThemeSpace::RELATED)
                    .pt(ThemeSpace::RELATED)
                    .child(close)
                    .child(play),
            );
        shot_overlay(observed(card, semantics, cx), cx)
    }
}

impl Render for GpuiSidePause {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let scrim = cx.listener(|card, _: &gpui::ClickEvent, window, cx| {
            card.answer(false, window, cx);
        });
        // The board sets the card at the top of the window, not in its middle.
        modal_overlay(self.card(theme, cx), theme, true)
            .items_start()
            .id("side-pause-scrim")
            .debug_selector(|| "side-pause-scrim".into())
            .on_click(scrim)
    }
}

/// The countdown line, drawn again only as its seconds change.
struct CountdownLine {
    countdown: BridgeCountdown,
    timeline: Entity<CountdownTimeline>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    /// Made again with each language and theme, which change what it can show.
    label: Entity<TickingLabel>,
    report_bug: Rc<dyn Fn(&str)>,
}

impl CountdownLine {
    fn new(
        countdown: BridgeCountdown,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        now: SystemTime,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Self {
        let timeline = cx.new(|cx| CountdownTimeline::new(countdown.clone(), now, cx));
        let label = Self::label(&countdown, &timeline, &strings, &theme, report_bug.clone(), cx);
        cx.observe(&timeline, |line, _, cx| {
            let words = line.words(cx);
            line.label.update(cx, |label, cx| label.show(words, cx));
            cx.notify();
        })
        .detach();
        cx.observe(&strings, |line, _, cx| line.make_label(cx)).detach();
        cx.observe(&theme, |line, _, cx| line.make_label(cx)).detach();
        Self { countdown, timeline, strings, theme, label, report_bug }
    }

    /// The label of the line, as wide as the widest of the seconds it counts
    /// down through.
    fn label(
        countdown: &BridgeCountdown,
        timeline: &Entity<CountdownTimeline>,
        strings: &Entity<Strings>,
        theme: &Entity<GpuiWindowTheme>,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Entity<TickingLabel> {
        let seconds = timeline.read(cx).seconds();
        let strings = strings.read(cx);
        let words: Vec<SharedString> = (0..=seconds)
            .map(|second| countdown.line_with_seconds(second, strings).into())
            .collect();
        let line: SharedString = countdown.line_with_seconds(seconds, strings).into();
        let align = if TextDirection::translated(strings).is_rtl() {
            TextAlign::Right
        } else {
            TextAlign::Left
        };
        let style = GpuiThemeTextStyle::STRONG;
        let color = theme.read(cx).theme().color(GpuiThemeColor::TEXT_PRIMARY);
        cx.new(|cx| {
            let mut label = TickingLabel::new(
                line.clone(),
                style.tabular_font(),
                style.size,
                style.line_height.expect("strong line height"),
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
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let direction = TextDirection::translated(self.strings.read(cx));
        GpuiThemeTextStyle::STRONG
            .styled_div(true)
            .font(GpuiThemeTextStyle::STRONG.tabular_font())
            .w_full()
            .text_color(self.theme.read(cx).theme().color(GpuiThemeColor::TEXT_PRIMARY))
            .child(direction.row(div()).child(shot_painted_text(
                self.label.clone(),
                self.words(cx),
                cx,
            )))
    }
}
