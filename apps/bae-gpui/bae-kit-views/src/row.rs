use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace,
    },
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Corners, ElementId, FocusHandle, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, TextOverflow,
};

/// The height of a row in a settings box: size-row in the design system.
pub const ROW_HEIGHT: Pixels = px(40.);

use crate::{
    control::{symbol, Control, OnReturn},
    inks::Inks,
    rounded,
    shot_elements::{shot_selected, shown_text},
    status_chip::{self, StatusChip},
    WindowAction,
};

/// What pressing a row does, which also says how it reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowPressKind {
    /// The row opens a page, and a chevron ends it.
    OpensPage,
    /// The row opens a folder, and a chevron ends it.
    OpensFolder,
    /// The label is a button, with the row's controls beside it. A chevron ends a row
    /// whose button opens a page.
    Label { shows_chevron: bool },
    /// The row is itself an action that removes something.
    Removes,
}

pub struct RowPress {
    pub kind: RowPressKind,
    pub id: ElementId,
    pub focus: FocusHandle,
    pub perform: WindowAction,
}

/// A settings row: the row's name with a note under it, then its value and its
/// controls. Inside a settings box the row is one line of the box.
pub struct GpuiRow {
    pub label: SharedString,
    /// Keeps the name to one line, and says where it is cut when it doesn't fit. Without it the
    /// name wraps.
    pub label_cut: Option<TextOverflow>,
    /// What leads the row, such as a person's picture.
    pub lead: Option<AnyElement>,
    /// The info button and its tip beside the name.
    pub info: Option<AnyElement>,
    pub value: Option<RowValue>,
    pub note: Option<RowText>,
    /// A view under the name in the note's place, such as the step a command on the row runs.
    pub note_view: Option<AnyElement>,
    pub chip: Option<SharedString>,
    pub controls: Vec<AnyElement>,
    /// The name heads the row, as a person's does.
    pub strong: bool,
    /// Joins the row to the setting above it.
    pub nested: bool,
    /// The row's explanation sits under it in the box, closer than another setting would.
    pub explained: bool,
    pub enabled: bool,
    pub selected: bool,
    pub press: Option<RowPress>,
    /// The radii of the row's own corners. A settings box sets them where the
    /// row meets the box's rounded corners, since the box cannot clip to them.
    pub corners: Corners<Pixels>,
}

/// A row's value, and how it shares the row with the name. A tone colors the value and puts a dot
/// of the tone before it.
pub enum RowValue {
    /// The value keeps to one line, and the name takes the rest of the row.
    Line(RowText),
    /// For a value with no limit on its length, such as text a device states about itself: the
    /// name keeps its width, and the value wraps in the rest of the row.
    Wrapping(RowText),
}

impl RowValue {
    fn text(&self) -> &RowText {
        match self {
            Self::Line(text) | Self::Wrapping(text) => text,
        }
    }
}

impl<T: Into<SharedString>> From<T> for RowValue {
    fn from(text: T) -> Self {
        Self::Line(RowText::from(text))
    }
}

/// The words of a row's value or note, and the tone that colors them.
pub struct RowText {
    pub text: SharedString,
    pub tone: Option<StatusTone>,
}

impl<T: Into<SharedString>> From<T> for RowText {
    fn from(text: T) -> Self {
        Self { text: text.into(), tone: None }
    }
}

impl GpuiRow {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            label_cut: None,
            lead: None,
            info: None,
            value: None,
            note: None,
            note_view: None,
            chip: None,
            controls: Vec::new(),
            strong: false,
            nested: false,
            explained: false,
            enabled: true,
            selected: false,
            press: None,
            corners: Corners::default(),
        }
    }

    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let inks = if self.selected {
            Inks {
                primary: theme.color(GpuiThemeColor::ON_FILL),
                secondary: theme.color(GpuiThemeColor::ON_FILL_SECONDARY),
            }
        } else {
            Inks {
                primary: theme.color(GpuiThemeColor::TEXT_PRIMARY),
                secondary: theme.color(GpuiThemeColor::TEXT_SECONDARY),
            }
        };
        let removes = self.press.as_ref().is_some_and(|press| press.kind == RowPressKind::Removes);
        // A row that opens or removes is one button, so it dims as a whole.
        // Any other row dims its words, and its controls show their own state.
        let dims_whole = self
            .press
            .as_ref()
            .is_some_and(|press| !matches!(press.kind, RowPressKind::Label { .. }));
        let dims_words = !self.enabled && !dims_whole && !self.nested;
        let words_opacity = if dims_words { ThemeOpacity::OFF } else { 1. };
        let whole_button = self.press.as_ref().is_some_and(|press| {
            !matches!(press.kind, RowPressKind::Label { .. }) || self.controls.is_empty()
        });
        let spoken = self.spoken_name(whole_button, strings);
        let chevron = self.press.as_ref().and_then(|press| match press.kind {
            RowPressKind::OpensPage | RowPressKind::Label { shows_chevron: true } => Some(true),
            RowPressKind::OpensFolder => Some(false),
            RowPressKind::Label { shows_chevron: false } | RowPressKind::Removes => None,
        });

        let name_color = if removes { theme.color(GpuiThemeColor::DANGER) } else { inks.primary };
        let name_style =
            if self.strong { GpuiThemeTextStyle::STRONG } else { GpuiThemeTextStyle::BODY };
        let title = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .child(
                name_style
                    .styled_div(true)
                    .min_w_0()
                    .when_some(self.label_cut, |name, cut| {
                        name.overflow_hidden().whitespace_nowrap().text_overflow(cut)
                    })
                    .text_color(name_color)
                    .child(shown_text(self.label, cx)),
            )
            .children(self.chip.map(|label| {
                StatusChip { label, tone: StatusTone::Neutral, icon: None, solid: false }
                    .element(theme, strings, cx)
            }))
            .children(self.info);
        let value = self.value.filter(|value| !value.text().text.is_empty());
        let wraps_value = matches!(value, Some(RowValue::Wrapping(_)));
        let words = div()
            .map(|words| if wraps_value { words.flex_none() } else { words.flex_1().min_w_0() })
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .opacity(words_opacity)
            .child(title)
            .children(self.note.map(|note| {
                let color =
                    note.tone.map_or(inks.secondary, |tone| status_chip::text_color(tone, theme));
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(color)
                    .child(shown_text(note.text, cx))
            }))
            .children(self.note_view);

        let value = value.map(|value| {
            let (RowValue::Line(value) | RowValue::Wrapping(value)) = value;
            let color =
                value.tone.map_or(inks.secondary, |tone| status_chip::text_color(tone, theme));
            let text = shown_text(value.text, cx);
            direction
                .row(div())
                .map(|line| {
                    if wraps_value {
                        line.flex_1().min_w_0().justify_end()
                    } else {
                        line.flex_none().whitespace_nowrap()
                    }
                })
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .opacity(words_opacity)
                .text_color(color)
                .children(
                    value.tone.map(|_| div().size(px(7.)).rounded_full().flex_none().bg(color)),
                )
                .map(|line| {
                    if wraps_value {
                        let words = div().min_w_0().when(!direction.is_rtl(), Styled::text_right);
                        line.child(words.child(text))
                    } else {
                        line.child(text)
                    }
                })
        });
        let chevron = chevron.map(|page| {
            let color = if page { inks.secondary } else { inks.primary };
            let icon =
                symbol(direction.forward_symbol(), GpuiThemeIcon::SMALL.symbol_size(), color);
            div().flex_none().opacity(words_opacity).child(icon)
        });

        let (words, row_press) = match self.press {
            Some(press) if !whole_button => {
                let control =
                    Control::new(press.id, spoken.clone(), &press.focus).enabled(self.enabled);
                let mut view =
                    control.element(div().flex_1().min_w_0().flex(), Role::Button, theme);
                if self.selected {
                    view = view.aria_selected(true);
                }
                let perform = press.perform;
                let view = view.child(words);
                let button = control.pressed_button(
                    view,
                    OnReturn::PassOn,
                    move |window, cx| perform(window, cx),
                    cx,
                );
                let button = if self.selected {
                    shot_selected(button, cx)
                } else {
                    button.into_any_element()
                };
                (button, None)
            }
            press => (words.into_any_element(), press),
        };

        let line = direction
            .row(div())
            .w_full()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .children(self.lead.map(|lead| div().flex_none().child(lead)))
            .child(words)
            .children(value)
            .when(!self.controls.is_empty(), |line| {
                line.child(
                    direction
                        .row(div())
                        .flex_none()
                        .items_center()
                        .gap(ThemeSpace::RELATED)
                        .children(self.controls),
                )
            })
            .children(chevron);

        let row = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .flex()
            .items_center()
            .px(ThemeSpace::GROUP)
            .pb(match self.explained {
                true => ThemeSpace::RELATED,
                false => ThemeSpace::RELATED + ThemeSpace::LINE,
            })
            .map(|row| rounded(row, self.corners))
            .when(!self.nested, |row| row.pt(ThemeSpace::RELATED + ThemeSpace::LINE))
            .when(!self.nested && !self.explained, |row| row.min_h(ROW_HEIGHT))
            .text_color(inks.primary)
            .when(self.selected, |row| row.bg(theme.accent_colors().selection))
            .when(!self.enabled && self.nested, |row| row.opacity(0.45))
            .child(line);

        match row_press {
            Some(press) => {
                let control = Control::new(press.id, spoken, &press.focus).enabled(self.enabled);
                let selected = self.selected;
                let mut view = control.element(row, Role::Button, theme);
                if selected {
                    view = view.aria_selected(true);
                }
                let view =
                    view.when(!self.enabled && !self.nested, |row| row.opacity(ThemeOpacity::OFF));
                let perform = press.perform;
                let button = control.pressed_button(
                    view,
                    OnReturn::PassOn,
                    move |window, cx| perform(window, cx),
                    cx,
                );
                if selected {
                    shot_selected(button, cx)
                } else {
                    button.into_any_element()
                }
            }
            None => row.into_any_element(),
        }
    }

    /// The words a button's name holds, the value included when the whole row
    /// is the button.
    fn spoken_name(&self, whole_row: bool, strings: &Strings) -> SharedString {
        let value = self.value.as_ref().filter(|_| whole_row).map(|value| &value.text().text);
        let note = self.note.as_ref().map(|note| &note.text);
        spoken_row_name([Some(&self.label), self.chip.as_ref(), note, value], strings)
    }
}

/// A row's name for a screen reader: the words it shows, in the order it shows them, listed as
/// the person's language lists them.
pub fn spoken_row_name<'a>(
    words: impl IntoIterator<Item = Option<&'a SharedString>>,
    strings: &Strings,
) -> SharedString {
    let separator = text!(strings, Core, "core.label.list_separator");
    words
        .into_iter()
        .flatten()
        .filter(|words| !words.is_empty())
        .map(|words| words.as_ref())
        .collect::<Vec<_>>()
        .join(&separator)
        .into()
}
