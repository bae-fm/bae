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
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, FocusHandle, IntoElement,
    ParentElement, Pixels, Rgba, Role, SharedString, StatefulInteractiveElement, Styled,
};

/// The height of a row in a settings box: size-row in the design system.
pub const ROW_HEIGHT: Pixels = px(40.);

use crate::{
    control::{symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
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
    /// The label is a button, with the row's controls beside it.
    Label,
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
    /// What leads the row, such as a person's picture.
    pub lead: Option<AnyElement>,
    /// The info button and its tip beside the name.
    pub info: Option<AnyElement>,
    pub value: Option<SharedString>,
    /// Colors the value and puts a dot of the tone before it.
    pub value_tone: Option<StatusTone>,
    pub note: Option<SharedString>,
    pub note_tone: Option<StatusTone>,
    pub chip: Option<SharedString>,
    pub controls: Vec<AnyElement>,
    /// The name heads the row, as a person's does.
    pub strong: bool,
    /// Joins the row to the setting above it.
    pub nested: bool,
    pub enabled: bool,
    pub selected: bool,
    pub press: Option<RowPress>,
}

/// The colors the row's words take.
#[derive(Clone, Copy)]
struct Inks {
    primary: Rgba,
    secondary: Rgba,
}

impl GpuiRow {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            lead: None,
            info: None,
            value: None,
            value_tone: None,
            note: None,
            note_tone: None,
            chip: None,
            controls: Vec::new(),
            strong: false,
            nested: false,
            enabled: true,
            selected: false,
            press: None,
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
        let dims_whole = self.press.as_ref().is_some_and(|press| press.kind != RowPressKind::Label);
        let dims_words = !self.enabled && !dims_whole && !self.nested;
        let words_opacity = if dims_words { ThemeOpacity::OFF } else { 1. };
        let whole_button = self
            .press
            .as_ref()
            .is_some_and(|press| press.kind != RowPressKind::Label || self.controls.is_empty());
        let spoken = self.spoken_name(whole_button, strings);
        let chevron = self.press.as_ref().and_then(|press| match press.kind {
            RowPressKind::OpensPage => Some(true),
            RowPressKind::OpensFolder => Some(false),
            RowPressKind::Label | RowPressKind::Removes => None,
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
                    .text_color(name_color)
                    .child(shot_text(self.label, cx)),
            )
            .children(self.chip.map(|label| {
                StatusChip { label, tone: StatusTone::Neutral, icon: None }
                    .element(theme, strings, cx)
            }))
            .children(self.info);
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .opacity(words_opacity)
            .child(title)
            .children(self.note.map(|note| {
                let color = self
                    .note_tone
                    .map_or(inks.secondary, |tone| status_chip::text_color(tone, theme));
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(color)
                    .child(shot_text(note, cx))
            }));

        let value = self.value.filter(|value| !value.is_empty()).map(|value| {
            let color =
                self.value_tone.map_or(inks.secondary, |tone| status_chip::text_color(tone, theme));
            direction
                .row(div())
                .flex_none()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .whitespace_nowrap()
                .opacity(words_opacity)
                .text_color(color)
                .children(
                    self.value_tone
                        .map(|_| div().size(px(7.)).rounded_full().flex_none().bg(color)),
                )
                .child(shot_text(value, cx))
        });
        let chevron = chevron.map(|page| {
            let icon = symbol(
                direction.forward_symbol(),
                GpuiThemeIcon::SMALL.symbol_size(),
                inks.secondary,
            );
            div()
                .flex_none()
                .flex()
                .justify_center()
                .opacity(words_opacity)
                // A page's chevron takes a narrower column than its glyph.
                .when(page, |chevron| chevron.w(px(7.)))
                .child(icon)
        });

        let (words, row_press) = match self.press {
            Some(press) if !whole_button => {
                let control =
                    Control::new(press.id, spoken.clone(), &press.focus).enabled(self.enabled);
                let view = control.element(div().flex_1().min_w_0().flex(), Role::Button, theme);
                (button(control, view.child(words), press.perform, cx), None)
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
            .pb(ThemeSpace::RELATED + ThemeSpace::LINE)
            .when(!self.nested, |row| {
                row.min_h(ROW_HEIGHT).pt(ThemeSpace::RELATED + ThemeSpace::LINE)
            })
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
                button(control, view, press.perform, cx)
            }
            None => row.into_any_element(),
        }
    }

    /// The words a button's name holds, the value included when the whole row
    /// is the button.
    fn spoken_name(&self, whole_row: bool, strings: &Strings) -> SharedString {
        let separator = text!(strings, Core, "core.label.list_separator");
        let value = self.value.as_ref().filter(|_| whole_row);
        [Some(&self.label), self.chip.as_ref(), self.note.as_ref(), value]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .map(|part| part.as_ref())
            .collect::<Vec<_>>()
            .join(&separator)
            .into()
    }
}

fn button(
    control: Control,
    view: gpui::Stateful<Div>,
    perform: WindowAction,
    cx: &App,
) -> AnyElement {
    let mut semantics = Semantics::new(ShotRole::Button, "Button");
    semantics.label = Some(control.label.to_string());
    semantics.enabled = control.enabled;
    shot_button(
        control.action(view, false, move |window, cx| perform(window, cx)),
        semantics,
        &control.focus,
        cx,
    )
}
