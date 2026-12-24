use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSize, ThemeSpace,
    },
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement, Styled, TextOverflow, Window,
};

use crate::{
    control::{help_tip, symbol, Control, OnReturn},
    inks::Inks,
    shot_elements::shot_text,
    ButtonAction, ButtonKind, ButtonTone, GpuiButton, GpuiItem, GpuiMenuItem, MenuEntry, MenuKind,
    MenuOpener, MenuPlacement, MenuRequest, Presentations, StatusGlyph, WindowAction,
};

/// The height a centred notice fills where its place gives it none.
const CENTERED_HEIGHT: gpui::Pixels = px(300.);
/// opacity-notice-secondary in the design system.
const SECONDARY_ON_FILL: f32 = 0.72;

/// How a notice sits in its place, with what only that place takes.
pub enum NoticeLook {
    /// Padded and filled with its tone's notice color.
    Filled(NoticeRow),
    /// No fill, in the screen's own text.
    Quiet(NoticeRow),
    /// A view that failed whole: in the middle of its space, with the buttons
    /// in a row under the words.
    Centered(NoticeCentered),
    /// The centred layout on the picture viewer's dark stage.
    CenteredOnStage(NoticeCentered),
}

/// What a filled or quiet notice has beside its words.
#[derive(Default)]
pub struct NoticeRow {
    pub buttons: NoticeButtons,
    pub dismiss: Option<NoticeDismiss>,
}

/// What a centred notice has beside its words.
#[derive(Default)]
pub struct NoticeCentered {
    /// The button that leaves the screen the notice fills, first in the row.
    pub leave: Option<NoticeAction>,
}

/// Where the buttons of a filled or quiet notice go.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum NoticeButtons {
    /// On the title's line at the end, the words wrapping beside them.
    #[default]
    Inline,
    /// On a line of their own under the words.
    Below,
}

/// What a notice says.
pub enum NoticeHeading {
    /// A core line. A centred notice leaves out its closing period.
    Line(SharedString),
    /// The caller's title, with what to do under it and the things the advice
    /// is about, such as file names, one a line.
    Titled { title: SharedString, advice: Option<SharedString>, listed: Vec<SharedString> },
}

pub struct NoticeAction {
    control: Control,
    way: NoticeWay,
}

/// What pressing a notice's button does.
enum NoticeWay {
    Press(WindowAction),
    /// Opens the targets to pick from under the button.
    Choose {
        choices: Vec<GpuiMenuItem>,
        stack: Entity<Presentations>,
    },
}

impl NoticeAction {
    pub fn new(control: Control, press: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self { control, way: NoticeWay::Press(Rc::new(press)) }
    }

    /// A button that opens a choice of targets, such as each album that holds
    /// a release, in a menu of the window's `stack`.
    pub fn choices(
        control: Control,
        choices: Vec<GpuiMenuItem>,
        stack: &Entity<Presentations>,
    ) -> Self {
        Self { control, way: NoticeWay::Choose { choices, stack: stack.clone() } }
    }

    /// The button, off where it isn't `enabled`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.control = self.control.enabled(enabled);
        self
    }

    /// Retry for a failure, or nothing when core says the same call again
    /// cannot get past it.
    pub fn retry(
        error: &DisplayError,
        id: impl Into<ElementId>,
        focus: &FocusHandle,
        strings: &Strings,
        press: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Option<Self> {
        error.offers_retry.then(|| {
            let label = text!(strings, Localizable, "Retry").into_owned();
            Self::new(Control::new(id, label, focus), press)
        })
    }
}

/// How a person opens the causes behind a notice.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoticeOpening {
    /// A Details button among the notice's buttons.
    Button,
    /// A click on the notice, whose title is then the button. For a list of
    /// problems, where each row is the whole way in.
    Row,
}

pub struct NoticeDetails {
    pub opening: NoticeOpening,
    pub focus: FocusHandle,
    /// Whether Tab reaches the way in; not while what it opened covers it.
    pub tab_stop: bool,
    pub open: WindowAction,
}

/// Takes a notice away without fixing what it reports.
pub struct NoticeDismiss {
    pub focus: FocusHandle,
    pub press: WindowAction,
}

/// A message about part of a screen, with its tone's glyph and its buttons.
/// The notice shows no error itself: its caller opens the causes.
pub struct GpuiNotice {
    pub id: ElementId,
    pub heading: NoticeHeading,
    pub tone: StatusTone,
    pub look: NoticeLook,
    pub secondary: Option<NoticeAction>,
    pub action: Option<NoticeAction>,
    pub details: Option<NoticeDetails>,
    pub bundled_fonts: bool,
}

impl GpuiNotice {
    pub fn new(
        id: impl Into<ElementId>,
        heading: NoticeHeading,
        tone: StatusTone,
        look: NoticeLook,
    ) -> Self {
        Self {
            id: id.into(),
            heading,
            tone,
            look,
            secondary: None,
            action: None,
            details: None,
            bundled_fonts: true,
        }
    }

    pub fn element(mut self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        match &mut self.look {
            NoticeLook::Filled(row) | NoticeLook::Quiet(row) => {
                let (buttons, dismiss) = (row.buttons, row.dismiss.take());
                self.row(buttons, dismiss, theme, strings, cx)
            }
            NoticeLook::Centered(centered) | NoticeLook::CenteredOnStage(centered) => {
                let leave = centered.leave.take();
                self.centered(leave, theme, strings, cx)
            }
        }
    }

    fn inks(&self, theme: GpuiTheme) -> Inks {
        match self.look {
            NoticeLook::Filled(_) => {
                let primary = if StatusGlyph::symbol_path(self.tone).is_some() {
                    theme.color(GpuiThemeColor::ON_NOTICE)
                } else {
                    theme.color(GpuiThemeColor::TEXT_PRIMARY)
                };
                Inks {
                    primary,
                    secondary: theme.color(GpuiThemeColor::TEXT_PRIMARY).opacity(SECONDARY_ON_FILL),
                }
            }
            NoticeLook::Quiet(_) | NoticeLook::Centered(_) => Inks {
                primary: theme.color(GpuiThemeColor::TEXT_PRIMARY),
                secondary: theme.color(GpuiThemeColor::TEXT_SECONDARY),
            },
            NoticeLook::CenteredOnStage(_) => {
                let secondary = theme.color(GpuiThemeColor::ON_FILL_SECONDARY);
                Inks { primary: secondary, secondary }
            }
        }
    }

    fn fill(&self, theme: GpuiTheme) -> Rgba {
        let tinted = |color: Rgba| color.opacity(ThemeOpacity::TINT);
        match self.tone {
            // An info notice draws the accent's tint in light and the neutral
            // fill in dark, as every toned notice in dark.
            StatusTone::Info if theme.is_dark() => {
                tinted(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            }
            StatusTone::Info | StatusTone::Accent => tinted(theme.accent()),
            StatusTone::Neutral => tinted(theme.color(GpuiThemeColor::TEXT_SECONDARY)),
            StatusTone::Success => theme.color(GpuiThemeColor::SUCCESS_NOTICE),
            StatusTone::Warning => theme.color(GpuiThemeColor::WARNING_NOTICE),
            StatusTone::Danger => theme.color(GpuiThemeColor::DANGER_NOTICE),
        }
    }

    fn text_style(&self, style: GpuiThemeTextStyle) -> Div {
        style.styled_div(self.bundled_fonts)
    }

    fn row(
        mut self,
        buttons: NoticeButtons,
        dismiss: Option<NoticeDismiss>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let inks = self.inks(theme);
        let fill = matches!(self.look, NoticeLook::Filled(_)).then(|| self.fill(theme));
        let row_opening = self
            .details
            .as_ref()
            .filter(|details| details.opening == NoticeOpening::Row)
            .map(|details| details.open.clone());
        let id = self.id.clone();
        let glyph = StatusGlyph {
            tone: self.tone,
            icon: notice_glyph_icon(&GpuiThemeTextStyle::BODY),
            muted: false,
            label: None,
        }
        .element(theme, cx);

        let words = self.words(theme, inks, cx);
        let below = buttons == NoticeButtons::Below;
        let choices = self.choice_buttons(below, theme, strings, cx);
        let (under, beside) = if below { (choices, None) } else { (None, choices) };
        let dismiss = dismiss.map(|dismiss| {
            let id = ElementId::from((self.id.clone(), "dismiss"));
            dismiss_button(id, dismiss, theme, strings, cx)
        });
        let under_gap = if matches!(self.look, NoticeLook::Quiet(_)) {
            ThemeSpace::INLINE
        } else {
            ThemeSpace::RELATED
        };
        let title_line = direction
            .row(div())
            .items_start()
            .gap(ThemeSpace::GROUP)
            .child(div().flex_1().min_w_0().flex().flex_col().child(words))
            .when(beside.is_some() || dismiss.is_some(), |line| {
                line.child(
                    direction
                        .row(div())
                        .flex_none()
                        .gap(ThemeSpace::GROUP)
                        // A button is taller than the title's line and reaches
                        // past it into the notice's padding.
                        .children(
                            beside.map(|buttons| div().my(-ThemeSpace::INLINE).child(buttons)),
                        )
                        .children(dismiss),
                )
            });
        // The buttons below come after the whole title line in the tree, so a
        // screen reader and Tab reach Dismiss before them.
        let body = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(title_line)
            .children(under.map(|under| direction.row(div()).pt(under_gap).child(under)));
        let content = match glyph {
            Some(glyph) => GpuiItem { lead: Some(glyph), ..GpuiItem::new(body.into_any_element()) }
                .element(theme, direction)
                .into_any_element(),
            None => body.into_any_element(),
        };
        let view = self
            .text_style(GpuiThemeTextStyle::BODY)
            .w_full()
            .text_color(inks.primary)
            .map(|view| match fill {
                Some(fill) => view.p(ThemeSpace::GROUP).rounded(ThemeRadius::CONTROL).bg(fill),
                None => view.py(ThemeSpace::RELATED + ThemeSpace::LINE),
            })
            .child(content);
        match row_opening {
            Some(open) => view
                .id(id)
                .cursor_pointer()
                .on_click(move |_, window, cx| open(window, cx))
                .into_any_element(),
            None => view.into_any_element(),
        }
    }

    /// The words. When a click on the notice opens its causes, they are the
    /// button that opens them.
    fn words(&self, theme: GpuiTheme, inks: Inks, cx: &App) -> AnyElement {
        let opens_from_row =
            self.details.as_ref().is_some_and(|details| details.opening == NoticeOpening::Row);
        let (name, words) = match &self.heading {
            NoticeHeading::Line(line) => {
                let words = div().child(shot_text(line.clone(), cx)).into_any_element();
                (line.clone(), words)
            }
            NoticeHeading::Titled { title, advice, listed } => {
                // A notice that opens from its row shows the title alone.
                let advice = advice.clone().filter(|_| !opens_from_row);
                let style = if advice.is_some() {
                    GpuiThemeTextStyle::STRONG
                } else {
                    GpuiThemeTextStyle::BODY
                };
                let words = div()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::INLINE)
                    .child(self.text_style(style).child(shot_text(title.clone(), cx)))
                    .children(advice.map(|advice| {
                        div().text_color(inks.secondary).child(shot_text(advice, cx))
                    }))
                    .children(listed.iter().map(|line| {
                        self.text_style(GpuiThemeTextStyle::MONO)
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_overflow(TextOverflow::TruncateMiddle("…".into()))
                            .child(shot_text(line.clone(), cx))
                    }))
                    .into_any_element();
                (title.clone(), words)
            }
        };
        match self.details.as_ref().filter(|_| opens_from_row) {
            Some(details) => {
                let control =
                    Control::new(ElementId::from((self.id.clone(), "open")), name, &details.focus)
                        .tab_stop(details.tab_stop);
                let view = control.element(div().child(words), Role::Button, theme);
                let open = details.open.clone();
                control.pressed_button(
                    view,
                    OnReturn::PassOn,
                    move |window, cx| open(window, cx),
                    cx,
                )
            }
            None => words,
        }
    }

    /// Details, when it is a button, then the secondary button, then the
    /// action.
    fn choice_buttons(
        &mut self,
        below: bool,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Option<Div> {
        let details = self.details_button(theme, strings, cx).map(|button| {
            // Under the words Details pulls out by its padding, so its text
            // lines up with the words above.
            if below {
                div().ml(-ThemeSpace::GROUP).child(button).into_any_element()
            } else {
                button
            }
        });
        let secondary = self.secondary.take().map(|action| self.action_button(action, theme, cx));
        let action = self.action.take().map(|action| self.action_button(action, theme, cx));
        if details.is_none() && secondary.is_none() && action.is_none() {
            return None;
        }
        Some(
            TextDirection::translated(strings)
                .row(div())
                .flex_none()
                .gap(ThemeSpace::RELATED)
                .children(details)
                .children(secondary)
                .children(action),
        )
    }

    fn details_button(&self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Option<AnyElement> {
        let details =
            self.details.as_ref().filter(|details| details.opening == NoticeOpening::Button)?;
        let label = text!(strings, Localizable, "Details").into_owned();
        let control =
            Control::new(ElementId::from((self.id.clone(), "details")), label, &details.focus)
                .tab_stop(details.tab_stop);
        let open = details.open.clone();
        Some(
            GpuiButton {
                kind: ButtonKind::Borderless,
                tone: if self.on_stage() { ButtonTone::Muted } else { ButtonTone::Inherited },
                stage: self.on_stage(),
                ..Default::default()
            }
            .element(
                control,
                theme,
                ButtonAction::Press,
                move |window, cx| open(window, cx),
                cx,
            ),
        )
    }

    fn on_stage(&self) -> bool {
        matches!(self.look, NoticeLook::CenteredOnStage(_))
    }

    fn action_button(&self, action: NoticeAction, theme: GpuiTheme, cx: &App) -> AnyElement {
        let centered =
            matches!(self.look, NoticeLook::Centered(_) | NoticeLook::CenteredOnStage(_));
        let button = GpuiButton {
            tone: if centered { ButtonTone::Muted } else { ButtonTone::Inherited },
            stage: self.on_stage(),
            tinted: matches!(self.look, NoticeLook::Filled(_)),
            ..Default::default()
        };
        let control = action.control;
        match action.way {
            NoticeWay::Press(press) => button.element(
                control,
                theme,
                ButtonAction::Press,
                move |window, cx| press(window, cx),
                cx,
            ),
            NoticeWay::Choose { choices, stack } => {
                ChoiceButton { button, control, choices, stack, theme }.into_any_element()
            }
        }
    }

    /// The glyph and the title in one row, the advice under them, then the
    /// buttons in a row.
    fn centered(
        mut self,
        leave: Option<NoticeAction>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let inks = self.inks(theme);
        let on_stage = self.on_stage();
        let (title, advice): (SharedString, Option<SharedString>) = match &self.heading {
            NoticeHeading::Line(line) => {
                (line.strip_suffix('.').map_or_else(|| line.clone(), SharedString::new), None)
            }
            NoticeHeading::Titled { title, advice, .. } => (title.clone(), advice.clone()),
        };
        // Under advice the title is the line to read; a title alone stays
        // grey, like the glyph and the buttons beside it.
        let title_color = if advice.is_some() { inks.primary } else { inks.secondary };
        let heading = GpuiThemeTextStyle::HEADING;
        let glyph = if on_stage {
            StatusGlyph::symbol_path(self.tone).map(|path| {
                symbol(path, notice_glyph_icon(&heading).circle_symbol_size(), inks.secondary)
                    .into_any_element()
            })
        } else {
            StatusGlyph {
                tone: self.tone,
                icon: notice_glyph_icon(&heading),
                muted: true,
                label: None,
            }
            .element(theme, cx)
        };
        let title_row = direction
            .row(div())
            .items_start()
            .justify_center()
            .gap(ThemeSpace::COMPACT)
            .children(glyph.map(|glyph| {
                // The glyph takes no more height than the title's first line.
                div()
                    .h(heading.line_height.expect("heading line height"))
                    .flex()
                    .items_center()
                    .child(glyph)
            }))
            .child(
                self.text_style(heading)
                    .min_w_0()
                    .text_color(title_color)
                    .child(shot_text(title, cx)),
            );
        let leave = leave.map(|action| self.action_button(action, theme, cx));
        let details = self.details_button(theme, strings, cx);
        let secondary = self.secondary.take().map(|action| self.action_button(action, theme, cx));
        let action = self.action.take().map(|action| self.action_button(action, theme, cx));
        let buttons = direction
            .row(div())
            .justify_center()
            .gap(ThemeSpace::GROUP)
            .children(leave)
            .children(details)
            .children(secondary)
            .children(action);
        self.text_style(GpuiThemeTextStyle::BODY)
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(ThemeSpace::GROUP)
            .text_center()
            .text_color(inks.primary)
            .map(|view| {
                if on_stage {
                    view.h_full()
                } else {
                    view.h_full().min_h(CENTERED_HEIGHT).p(ThemeSpace::SECTION)
                }
            })
            .child(title_row)
            .children(
                advice.map(|advice| div().text_color(inks.secondary).child(shot_text(advice, cx))),
            )
            .child(buttons)
            .into_any_element()
    }
}

/// A notice's button that opens its choices.
#[derive(IntoElement)]
struct ChoiceButton {
    button: GpuiButton,
    control: Control,
    choices: Vec<GpuiMenuItem>,
    stack: Entity<Presentations>,
    theme: GpuiTheme,
}

impl RenderOnce for ChoiceButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opener = MenuOpener::of(&self.control.id, &self.stack, window, cx);
        let expanded = opener.is_open(cx);
        let record = opener.anchor().record();
        let choices = self.choices;
        let button = self.button.element(
            self.control,
            self.theme,
            ButtonAction::Menu { expanded },
            move |window, cx| {
                let entries = choices.iter().cloned().map(MenuEntry::Item).collect();
                opener.open(
                    |anchor, _| MenuRequest {
                        entries,
                        kind: MenuKind::Menu,
                        placement: MenuPlacement::Below(anchor),
                        highlighted: None,
                    },
                    window,
                    cx,
                );
            },
            cx,
        );
        div().relative().flex().child(button).child(record)
    }
}

/// The glyph is 1.19 times the text beside it.
pub fn notice_glyph_icon(text: &GpuiThemeTextStyle) -> GpuiThemeIcon {
    GpuiThemeIcon { size: text.size * 1.19, weight: text.weight }
}

fn dismiss_button(
    id: ElementId,
    dismiss: NoticeDismiss,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let label = text!(strings, Localizable, "Dismiss").into_owned();
    let control = Control::new(id, label, &dismiss.focus);
    let view = control
        .element(
            div()
                .size(ThemeSize::HIT_TARGET)
                .flex()
                .items_center()
                .justify_center()
                // The box reaches past the row's inset and the title's line,
                // so the glyph sits at the inset and the row stays one line.
                .mx(-ThemeSpace::RELATED)
                .my(-ThemeSpace::COMPACT)
                .child(symbol(
                    "close.svg",
                    GpuiThemeIcon::MEDIUM.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_TERTIARY),
                )),
            Role::Button,
            theme,
        )
        .tooltip(help_tip(control.label.clone(), theme));
    let press = dismiss.press;
    control.pressed_button(view, OnReturn::PassOn, move |window, cx| press(window, cx), cx)
}

#[cfg(test)]
mod notices_rows_steps {
    use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
    use gpui::WindowAppearance;

    use super::*;

    fn inks(look: NoticeLook) -> (Inks, GpuiTheme) {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Dark);
        let heading = NoticeHeading::Line("A notice".into());
        (GpuiNotice::new("notice", heading, StatusTone::Danger, look).inks(theme), theme)
    }

    #[test]
    fn filled_takes_the_tint() {
        let (inks, theme) = inks(NoticeLook::Filled(Default::default()));
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        assert_eq!(inks.secondary, primary.opacity(0.72));
    }

    #[test]
    fn quiet_keeps_secondary() {
        let (inks, theme) = inks(NoticeLook::Quiet(Default::default()));
        assert_eq!(inks.secondary, theme.color(GpuiThemeColor::TEXT_SECONDARY));
    }
}
