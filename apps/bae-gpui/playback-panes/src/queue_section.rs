//! A list's heading in the side pane: a queue lane's title as an eyebrow, then
//! its Clear and shuffle toggle; or a day of History, starting at the rows'
//! covers, the first ending in whose plays History shows.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeIcon, ThemeSpace},
    BridgeQueueLane,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::{shot_button, Role as ShotRole, Semantics},
    GpuiEyebrow, WindowAction,
};
use bae_gpui_components::GpuiInlineMenu;
use gpui::{
    div, px, AnyElement, App, Div, FocusHandle, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::GpuiShuffleButton;

/// What the heading heads, and what it offers at its end.
pub enum QueueSectionKind<'a> {
    /// A queue lane.
    Lane {
        /// Clear, while the lane holds tracks.
        clear: Option<QueueClear<'a>>,
        /// The shuffle toggle, on the lane that has one.
        shuffle: Option<QueueShuffle<'a>>,
    },
    /// A day of History; `menu`, the choice of whose plays, ends the first.
    Day { menu: Option<GpuiInlineMenu> },
}

/// Clear: the lane it empties, which names it for the tooltip and the screen
/// reader, and the emptying.
pub struct QueueClear<'a> {
    pub lane: BridgeQueueLane,
    pub focus: &'a FocusHandle,
    pub clear: WindowAction,
}

/// Sets whether a lane is shuffled.
pub type SetShuffle = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The lane's shuffle: whether it is on, and the mode a press asks for.
pub struct QueueShuffle<'a> {
    pub on: bool,
    pub focus: &'a FocusHandle,
    pub set: SetShuffle,
}

pub struct GpuiQueueSection<'a> {
    /// `None` hides the label, for when only one list is visible.
    pub title: Option<SharedString>,
    pub kind: QueueSectionKind<'a>,
    pub theme: GpuiTheme,
}

impl GpuiQueueSection<'_> {
    pub fn element(self, strings: &Strings, cx: &App) -> Div {
        let Self { title, kind, theme } = self;
        let direction = TextDirection::translated(strings);
        let row = direction
            .row(div())
            .w_full()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .pt(ThemeSpace::GROUP)
            // The padding under the heading and the hairline the board's list
            // leaves above the first row.
            .pb(ThemeSpace::INLINE + ThemeSpace::HAIRLINE);
        let label = div()
            .flex_1()
            .min_w_0()
            .children(title.map(|title| GpuiEyebrow(title).element(theme, cx).truncate()));
        match kind {
            QueueSectionKind::Lane { clear, shuffle } => row
                // The rows' own inset puts Clear and shuffle over the remove
                // buttons.
                .px(ThemeSpace::RELATED)
                .child(label)
                .children(clear.map(|clear| clear_button(clear, theme, strings, cx)))
                .children(shuffle.map(|shuffle| {
                    GpuiShuffleButton {
                        focus: shuffle.focus,
                        on: shuffle.on,
                        icon_size: GpuiThemeIcon::SMALL,
                        theme,
                    }
                    .element(
                        strings,
                        move |on, window, cx| (shuffle.set)(on, window, cx),
                        cx,
                    )
                })),
            QueueSectionKind::Day { menu } => {
                // At the covers' edge of rows that hang their times in the
                // margin, with room at the end over the rows' people.
                direction.pad(row, px(0.), ThemeSpace::EDGE).child(label).children(menu)
            }
        }
    }
}

fn clear_button(
    clear: QueueClear<'_>,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let QueueClear { lane, focus, clear } = clear;
    let (id, name) = match lane {
        BridgeQueueLane::Manual => ("clear-up-next", text!(strings, Localizable, "Clear up next")),
        BridgeQueueLane::Context => {
            ("clear-playing-from", text!(strings, Localizable, "Clear playing from"))
        }
    };
    let control = Control::new(id, name.into_owned(), focus);
    let word = text!(strings, Localizable, "Clear").into_owned();
    let view = GpuiEyebrow(word.into()).element(theme, cx);
    let view =
        control.element(view, Role::Button, theme).tooltip(help_tip(control.label.clone(), theme));
    let mut semantics = Semantics::new(ShotRole::Button, "Button");
    semantics.label = Some(control.label.to_string());
    let press = control.action(view, false, move |window, cx| clear(window, cx));
    shot_button(press, semantics, &control.focus, cx).into_any_element()
}
