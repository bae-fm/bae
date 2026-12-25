//! The headings of the Automatic and Search sections, with the status glyph each carries.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius, ThemeSpace},
    BridgeIdentifyState, BridgeShownIdentifyState,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::{labelled_image, shot_selected},
    GpuiEyebrow, GpuiSpinner, StatusChip, StatusGlyph,
};
use bae_gpui_services::candidate_pane_state::FindOnlineSection;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

type OpenSection = dyn Fn(FindOnlineSection, &mut Window, &mut App);

/// The one status glyph a section heading carries, open or collapsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindOnlineSectionGlyph {
    /// Nothing to report: nothing has run yet, or it ran and found matches, which are the
    /// section's own content.
    None,
    /// Waiting on the identification queue for a run.
    Queued,
    /// A lookup is under way.
    Working,
    /// Done, and nothing matched.
    Empty,
    /// A lookup failed.
    Failed,
    /// Nothing to run.
    Nothing,
}

impl FindOnlineSectionGlyph {
    /// What identification has to say about itself; nothing until core's runtime read
    /// answers.
    pub fn of(state: Option<&BridgeShownIdentifyState>, has_groups: bool) -> Self {
        let state = match state {
            None => return Self::None,
            Some(BridgeShownIdentifyState::Queued) => return Self::Queued,
            Some(BridgeShownIdentifyState::State { state }) => state,
        };
        match state {
            BridgeIdentifyState::Idle => Self::None,
            BridgeIdentifyState::Triangulating { .. } => Self::Working,
            BridgeIdentifyState::Found { .. } if has_groups => Self::None,
            BridgeIdentifyState::Found { .. } | BridgeIdentifyState::NotFoundAnywhere { .. } => {
                Self::Empty
            }
            BridgeIdentifyState::ManualOnly { .. } => Self::Nothing,
            BridgeIdentifyState::Error { .. } | BridgeIdentifyState::Failed { .. } => Self::Failed,
        }
    }

    /// Whether the section has nothing to show, which dims it when collapsed.
    fn is_vacant(self) -> bool {
        matches!(self, Self::Empty | Self::Nothing)
    }

    /// The glyph, at least a small glyph's square so that the heading holds still as it
    /// changes.
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let glyph = match self {
            Self::None => None,
            Self::Queued => Some(labelled_image(
                "find-online-queued",
                SharedString::from(text!(strings, Localizable, "Queued").into_owned()),
                symbol(
                    "schedule.svg",
                    GpuiThemeIcon::SMALL.circle_symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_SECONDARY),
                ),
                cx,
            )),
            Self::Working => {
                Some(GpuiSpinner::unnamed(strings, theme).sized(px(11.)).into_any_element())
            }
            Self::Empty => Some(
                StatusChip {
                    label: strings.ungrouped_integer(0).into(),
                    tone: StatusTone::Neutral,
                    icon: None,
                    solid: false,
                }
                .element(theme, strings, cx),
            ),
            Self::Failed => {
                StatusGlyph { tone: StatusTone::Warning, icon: GpuiThemeIcon::SMALL, muted: false }
                    .element(
                        Some(text!(strings, Localizable, "Failed").into_owned().into()),
                        theme,
                        cx,
                    )
            }
            Self::Nothing => Some(labelled_image(
                "find-online-nothing-to-run",
                SharedString::from(text!(strings, Localizable, "Nothing to run").into_owned()),
                div()
                    .w(px(8.))
                    .h(px(1.5))
                    .rounded(ThemeRadius::BAR)
                    .bg(theme.color(GpuiThemeColor::HAIRLINE_STRONG)),
                cx,
            )),
        };
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_w(GpuiThemeIcon::SMALL.size)
            .min_h(GpuiThemeIcon::SMALL.size)
            .children(glyph)
            .into_any_element()
    }
}

/// A section's heading: its open-or-closed chevron, name and status glyph. Pressing a collapsed
/// heading opens that section.
pub struct FindOnlineSectionHeader<'a> {
    pub section: FindOnlineSection,
    pub open: bool,
    pub glyph: FindOnlineSectionGlyph,
    pub focus: &'a FocusHandle,
}

impl FindOnlineSectionHeader<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        open_section: Rc<OpenSection>,
        cx: &App,
    ) -> AnyElement {
        let Self { section, open, glyph, focus } = self;
        let direction = TextDirection::translated(strings);
        let (id, label) = match section {
            FindOnlineSection::Automatic => {
                ("find-online-automatic", text!(strings, Localizable, "Automatic"))
            }
            FindOnlineSection::Search => {
                ("find-online-search", text!(strings, Localizable, "Search"))
            }
        };
        let chevron = if open { "keyboard_arrow_down.svg" } else { direction.forward_symbol() };
        let control = Control::new(id, label.into_owned(), focus);
        let row = direction
            .row(div())
            .w_full()
            .h(px(32.))
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::GROUP)
            .child(div().size(GpuiThemeIcon::BADGE.symbol_size()).flex().items_center().child(
                symbol(
                    chevron,
                    GpuiThemeIcon::BADGE.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_TERTIARY),
                ),
            ))
            .child(GpuiEyebrow(control.label.clone()).element(theme, cx));
        // The count of no matches is part of the heading's button. A status glyph lies over the
        // heading's end as an element of its own, since a button hides what is inside it from
        // a screen reader, which reads the glyph's name.
        let (row, over) = match glyph {
            FindOnlineSectionGlyph::Empty => {
                (row.child(div().flex_1()).child(glyph.element(theme, strings, cx)), None)
            }
            _ => (row, Some(glyph.element(theme, strings, cx))),
        };
        let view = control
            .element(row, Role::Button, theme)
            .aria_selected(open)
            .when(!open, |view| view.hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER))));
        // The open section's heading answers nothing, and stays fully drawn.
        let button = control.pressed_button(
            view,
            OnReturn::PassOn,
            move |window, cx| {
                if !open {
                    open_section(section, window, cx);
                }
            },
            cx,
        );
        let button = if open { shot_selected(button, cx) } else { button };
        div()
            .relative()
            .w_full()
            .when(!open && glyph.is_vacant(), |view| view.opacity(0.55))
            .child(button)
            .children(over.map(|over| {
                direction
                    .row(div())
                    .absolute()
                    .inset_0()
                    .justify_end()
                    .items_center()
                    .px(ThemeSpace::GROUP)
                    .child(over)
            }))
            .into_any_element()
    }
}
