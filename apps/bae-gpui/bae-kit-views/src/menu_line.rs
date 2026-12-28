//! One line of a menu's face.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    accesskit::Toggled, div, prelude::FluentBuilder, px, AnyElement, App, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, SharedString, Stateful, StatefulInteractiveElement,
    Styled,
};

use crate::{
    control::{help_tip, symbol, ControlElement},
    shot_elements::{labelled_image, shown_text, Role as ShotRole, Semantics},
    stars::menu_line_stars,
    ButtonSize, GpuiSpinner, MenuAccessory, MenuDetail, MenuEntry, MenuKind,
};

const MARK_WIDTH: Pixels = px(11.);
/// The widest a note's or a detail's words make the face.
const WORDS_WIDTH: Pixels = px(360.);
const HEADING_HEIGHT: Pixels = px(22.);
const DETAIL_LINES: usize = 4;

/// From a face's left edge to its lines' words.
pub(crate) fn words_inset() -> Pixels {
    ThemeSpace::COMPACT + ThemeSpace::RELATED + MARK_WIDTH + ThemeSpace::COMPACT
}

/// The height of a one-line entry, which a pop-up uses to put its chosen line
/// over its button.
pub(crate) fn line_height(entry: &MenuEntry) -> Pixels {
    match entry {
        MenuEntry::Divider => divider_margin() * 2. + ThemeSpace::HAIRLINE,
        MenuEntry::Heading(_) => HEADING_HEIGHT,
        MenuEntry::Item(_) | MenuEntry::Submenu(_) | MenuEntry::Note(_) | MenuEntry::Waiting => {
            ButtonSize::Regular.height()
        }
    }
}

fn divider_margin() -> Pixels {
    ThemeSpace::INLINE + ThemeSpace::HAIRLINE
}

pub(crate) struct LineLook<'a> {
    pub(crate) theme: GpuiTheme,
    pub(crate) kind: MenuKind,
    pub(crate) direction: TextDirection,
    pub(crate) strings: &'a Strings,
}

/// A line as its face stacks it. A line that can be chosen or is turned off is
/// a control the face attaches its pointer handling to.
pub(crate) enum MenuLine {
    Control { view: Stateful<gpui::Div>, enabled: bool, submenu: bool, semantics: Semantics },
    Text(AnyElement),
}

impl MenuLine {
    /// Wrap the line's control for accessibility and shots.
    pub(crate) fn finish(
        view: Stateful<gpui::Div>,
        enabled: bool,
        submenu: bool,
        semantics: Semantics,
        cx: &App,
    ) -> AnyElement {
        ControlElement::state(view, enabled).menu(submenu).observed(semantics, cx)
    }
}

pub(crate) fn menu_line(
    index: usize,
    entry: &MenuEntry,
    highlighted: bool,
    open: bool,
    look: &LineLook<'_>,
    cx: &App,
) -> MenuLine {
    let theme = look.theme;
    let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
    match entry {
        MenuEntry::Divider => MenuLine::Text(
            div()
                .flex_none()
                .h(ThemeSpace::HAIRLINE)
                .my(divider_margin())
                .mx(ThemeSpace::COMPACT + ThemeSpace::HAIRLINE)
                .bg(theme.color(GpuiThemeColor::HAIRLINE))
                .into_any_element(),
        ),
        MenuEntry::Heading(title) => MenuLine::Text(
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .flex()
                .flex_none()
                .h(HEADING_HEIGHT)
                .items_center()
                .px(ThemeSpace::RELATED)
                .text_color(secondary)
                .child(shown_text(title.clone(), cx))
                .into_any_element(),
        ),
        MenuEntry::Note(words) => MenuLine::Text(
            div()
                .flex_none()
                .max_w(WORDS_WIDTH - ThemeSpace::COMPACT * 2.)
                .whitespace_normal()
                .px(ThemeSpace::FIELD_INSET)
                .py(ThemeSpace::RELATED)
                .text_color(secondary)
                .child(shown_text(words.clone(), cx))
                .into_any_element(),
        ),
        MenuEntry::Waiting => MenuLine::Text(
            div()
                .flex_none()
                .h(ButtonSize::Regular.height())
                .flex()
                .items_center()
                .justify_center()
                .child(GpuiSpinner::unnamed(look.strings, theme))
                .into_any_element(),
        ),
        MenuEntry::Item(item) => {
            let on = highlighted && item.enabled;
            let (role, native) = if item.link {
                (Role::MenuItem, "menuitem")
            } else {
                (Role::MenuItemRadio, "menuitemradio")
            };
            let detail = item.detail.as_ref();
            let reading = detail == Some(&MenuDetail::Reading);
            let color = if on {
                theme.color(GpuiThemeColor::ON_FILL)
            } else if !item.enabled && !reading {
                theme.color(GpuiThemeColor::TEXT_TERTIARY)
            } else if item.link {
                secondary
            } else {
                theme.color(GpuiThemeColor::TEXT_PRIMARY)
            };
            let detail_color = if on {
                theme.color(GpuiThemeColor::ON_FILL)
            } else if !item.enabled && !reading {
                theme.color(GpuiThemeColor::TEXT_TERTIARY)
            } else {
                secondary
            };
            let words = match detail {
                None if item.link => GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .child(shown_text(item.title.clone(), cx)),
                None => div().child(match item.stars {
                    Some(rating) => labelled_image(
                        "rating",
                        item.title.clone(),
                        menu_line_stars(rating, on, theme),
                        cx,
                    ),
                    None => shown_text(item.title.clone(), cx),
                }),
                Some(detail) => {
                    let under = match detail {
                        MenuDetail::Text(words) => div()
                            .max_w(WORDS_WIDTH - words_inset() - ThemeSpace::EDGE)
                            .whitespace_normal()
                            .line_clamp(DETAIL_LINES)
                            .child(shown_text(words.clone(), cx)),
                        MenuDetail::Reading => div()
                            .py(ThemeSpace::INLINE)
                            .child(GpuiSpinner::unnamed(look.strings, theme)),
                    };
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .flex()
                        .flex_col()
                        .gap(ThemeSpace::LINE)
                        .child(
                            div()
                                .font_weight(GpuiThemeTextStyle::ROW_TITLE.weight)
                                .child(shown_text(item.title.clone(), cx)),
                        )
                        .child(under.text_color(detail_color))
                }
            };
            let keys = item.shortcut.as_ref().map(|keys| {
                // Keys are quieter than the words, and share the words' colour
                // on the highlight and on a line that is off.
                let color = if on || !item.enabled { color } else { secondary };
                trail(look.direction).text_color(color).child(shown_text(keys.clone(), cx))
            });
            let view = row(index, on, look)
                .text_color(color)
                .when(detail.is_some(), |view| view.items_start().py(ThemeSpace::COMPACT))
                .child(mark(item.checked, color))
                .child(words)
                .children(keys)
                .role(role)
                .aria_label(item.title.clone())
                .when(!item.link, |view| {
                    view.aria_toggled(if item.checked { Toggled::True } else { Toggled::False })
                })
                .when_some(detail_words(detail), |view, words| view.aria_description(words))
                .when_some(item.shortcut.clone(), |view, keys| view.aria_keyshortcuts(keys))
                .when(on, |view| view.aria_active_descendant().aria_selected(true));
            MenuLine::Control {
                view,
                enabled: item.enabled,
                submenu: false,
                semantics: semantics(native, item.enabled),
            }
        }
        MenuEntry::Submenu(submenu) => {
            let color = theme.color(if highlighted {
                GpuiThemeColor::ON_FILL
            } else {
                GpuiThemeColor::TEXT_PRIMARY
            });
            let quiet = if highlighted { color } else { secondary };
            let (accessory, description, help) = match &submenu.accessory {
                Some(MenuAccessory::Problem(help)) => {
                    let tint =
                        if highlighted { color } else { theme.color(GpuiThemeColor::DANGER) };
                    let side = GpuiThemeIcon::SMALL.circle_symbol_size();
                    let glyph = symbol("error.svg", side, tint);
                    (Some(glyph.into_any_element()), help.clone(), help.clone())
                }
                Some(MenuAccessory::Scanning { words, help, mark }) => {
                    let drawn = if highlighted { &mark.highlighted } else { &mark.resting };
                    let ring = div().flex_none().size(mark.side).child(drawn.clone());
                    let description = match help {
                        Some(help) => format!("{words}\n{help}").into(),
                        None => words.clone(),
                    };
                    (Some(ring.into_any_element()), Some(description), help.clone())
                }
                Some(MenuAccessory::Network(help)) => {
                    let glyph = symbol("lan.svg", GpuiThemeIcon::SMALL.symbol_size(), quiet);
                    (Some(glyph.into_any_element()), help.clone(), help.clone())
                }
                None => (None, None, None),
            };
            let chevron = look.direction.forward_symbol();
            let trail = trail(look.direction)
                .flex()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .children(accessory)
                .child(symbol(chevron, GpuiThemeIcon::BADGE.symbol_size(), color));
            let view = row(index, highlighted, look)
                .text_color(color)
                .child(mark(false, color))
                .child(div().child(shown_text(submenu.title.clone(), cx)))
                .child(trail)
                .role(Role::MenuItem)
                .aria_label(submenu.title.clone())
                .aria_expanded(open)
                .when(highlighted, |view| view.aria_active_descendant().aria_selected(true))
                .when_some(description, |view, description| view.aria_description(description))
                .when_some(help, |view, help| view.tooltip(help_tip(help, theme)));
            MenuLine::Control {
                view,
                enabled: true,
                submenu: true,
                semantics: semantics("menuitem", true),
            }
        }
    }
}

/// The words of an item's second line, which its name leaves out. A line still being read has
/// none.
fn detail_words(detail: Option<&MenuDetail>) -> Option<SharedString> {
    match detail? {
        MenuDetail::Text(words) => Some(words.clone()),
        MenuDetail::Reading => None,
    }
}

fn row(index: usize, on: bool, look: &LineLook<'_>) -> Stateful<gpui::Div> {
    let end = if look.kind == MenuKind::PopUp { ThemeSpace::EDGE } else { ThemeSpace::RELATED };
    look.direction
        .pad(div().flex(), ThemeSpace::RELATED, end)
        .id(("menu-line", index))
        .debug_selector(move || format!("menu-line-{index}"))
        .flex_none()
        .min_h(ButtonSize::Regular.height())
        .items_center()
        .gap(ThemeSpace::COMPACT)
        .py(ThemeSpace::LINE + ThemeSpace::HAIRLINE)
        .rounded(ThemeRadius::ARTWORK)
        .when(on, |view| view.bg(look.theme.accent_colors().selection))
}

/// What ends a line, clear of its words.
fn trail(direction: TextDirection) -> gpui::Div {
    direction.margin_leading_auto(direction.pad(div(), ThemeSpace::EDGE, px(0.)))
}

fn mark(checked: bool, color: gpui::Rgba) -> gpui::Div {
    div().w(MARK_WIDTH).flex_none().flex().justify_center().when(checked, |mark| {
        mark.child(symbol("check.svg", GpuiThemeIcon::CHIP.symbol_size(), color))
    })
}

/// A line as the boards record one: its words are the text inside it.
fn semantics(native: &'static str, enabled: bool) -> Semantics {
    let mut semantics = Semantics::new(ShotRole::Other, native);
    semantics.enabled = enabled;
    semantics
}
