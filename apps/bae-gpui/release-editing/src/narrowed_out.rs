//! The line that closes a list whose agreement set releases aside.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::shown_text,
};
use gpui::{
    div, AnyElement, App, ElementId, FocusHandle, ParentElement, Role, StatefulInteractiveElement,
    Styled, Window,
};

/// Closed, it counts the releases set aside. Open, every one of them is on its album's card
/// above it, and the line puts them away again.
pub struct GpuiNarrowedOut {
    pub count: u32,
    pub expanded: bool,
    pub focus: FocusHandle,
    pub theme: GpuiTheme,
}

impl GpuiNarrowedOut {
    pub fn element(
        self,
        id: impl Into<ElementId>,
        strings: &Strings,
        set_expanded: impl Fn(bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let words = if self.expanded {
            text!(strings, Localizable, "Show fewer")
        } else {
            text!(strings, Localizable, "%lld more releases", i64::from(self.count))
        }
        .into_owned();
        let glyph =
            if self.expanded { "keyboard_arrow_down.svg" } else { direction.forward_symbol() };
        let color = self.theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let line = direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .items_center()
            .gap(ThemeSpace::INLINE)
            .text_color(color)
            .child(symbol(glyph, GpuiThemeIcon::SMALL.symbol_size(), color))
            .child(shown_text(words.clone(), cx));
        let control = Control::new(id, words, &self.focus);
        let view = control.element(line, Role::Button, self.theme).aria_expanded(self.expanded);
        let expanded = self.expanded;
        let button = control.pressed_button(
            view,
            OnReturn::PressItself,
            move |window, cx| set_expanded(!expanded, window, cx),
            cx,
        );
        gpui::IntoElement::into_any_element(direction.row(div()).child(button))
    }
}
