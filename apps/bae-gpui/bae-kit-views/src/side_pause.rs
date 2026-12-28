use std::{rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::SidePauseWords,
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
    BridgeSidePausePrompt,
};
use gpui::{
    div, prelude::FluentBuilder, px, App, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Pixels, Render, Role,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{
    control::{Control, ControlElement},
    face_shadow, modal_overlay,
    shot_elements::{shown_text, Role as ShotRole, Semantics},
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, CountdownLine, GpuiButton, GpuiCheckbox,
    SheetRequest, WindowFrame,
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
        report_bug: impl Fn(AppBug) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let report_bug: Rc<dyn Fn(AppBug)> = Rc::new(report_bug);
        let countdown = prompt.countdown.clone().map(|countdown| {
            cx.new(|cx| {
                CountdownLine::new(
                    countdown,
                    &GpuiThemeTextStyle::STRONG,
                    GpuiThemeColor::TEXT_PRIMARY,
                    strings.clone(),
                    theme.clone(),
                    now,
                    report_bug,
                    cx,
                )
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
            face: Rc::new(move |covered, window, cx| {
                let scrim = theme.read(cx).theme().color(GpuiThemeColor::SCRIM);
                let frame = WindowFrame::for_window(window);
                div()
                    .size_full()
                    .relative()
                    .child(card.clone())
                    .when(covered, |face| {
                        face.child(frame.round(div()).absolute().inset_0().bg(scrim))
                    })
                    .into_any_element()
            }),
            focus,
            cancel: None,
            scrim: false,
            independent: true,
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
            theme,
        }
        .on_change(
            move |checked, _, cx| {
                toggle.update(cx, |card, cx| card.set_keep_pausing(*checked, cx));
            },
            cx,
        );
        let close = entity.clone();
        let close =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("side-pause-close", close_label, &self.close_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| close.update(cx, |card, cx| card.answer(false, window, cx)),
                    cx,
                );
        let play = entity.clone();
        let play = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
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
            .on_key_down(cx.listener(|card, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    card.answer(false, window, cx);
                    cx.stop_propagation();
                }
            }))
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(shown_text(title, cx)))
            .child(div().text_color(secondary).child(shown_text(message, cx)))
            .children(
                self.countdown.as_ref().map(|countdown| CountdownLine::element(countdown, cx)),
            )
            .child(div().flex().child(checkbox))
            .children(hint.map(|hint| {
                div()
                    .debug_selector(|| "side-pause-hint".into())
                    .text_color(secondary)
                    .child(shown_text(hint, cx))
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(ThemeSpace::RELATED)
                    .pt(ThemeSpace::RELATED)
                    .child(close)
                    .child(play),
            );
        ControlElement::modal(card).observed(semantics, cx)
    }
}

impl Render for GpuiSidePause {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let scrim = cx.listener(|card, _: &gpui::ClickEvent, window, cx| {
            card.answer(false, window, cx);
        });
        // The board sets the card at the top of the window, not in its middle.
        modal_overlay(self.card(theme, cx), theme, true, window)
            .items_start()
            .id("side-pause-scrim")
            .debug_selector(|| "side-pause-scrim".into())
            .on_click(scrim)
    }
}
