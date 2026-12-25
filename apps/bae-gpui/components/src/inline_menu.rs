//! A choice that applies to a whole list, shown as its value in the accent
//! with a down arrow.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
    MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest, Presentations,
};
use gpui::{
    div, App, Entity, IntoElement, ParentElement, RenderOnce, Role, StatefulInteractiveElement,
    Styled, Window,
};

#[derive(IntoElement)]
pub struct GpuiInlineMenu {
    /// Its label is the current value.
    pub control: Control,
    /// Sets the value in body text, as the action of an empty list under its line, and not in
    /// the cell text that ends a heading.
    pub action: bool,
    pub entries: MenuLines,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiInlineMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opener = MenuOpener::of(&self.control.id, &self.stack, window, cx);
        let expanded = opener.is_open(cx);
        let accent = self.theme.accent();
        let style = if self.action { GpuiThemeTextStyle::BODY } else { GpuiThemeTextStyle::CELL };
        let view = self
            .stack
            .read(cx)
            .direction(cx)
            .row(style.styled_div(true))
            .items_center()
            .gap(ThemeSpace::INLINE)
            .text_color(accent)
            .child(shown_text(self.control.label.clone(), cx))
            .child(symbol("keyboard_arrow_down.svg", GpuiThemeIcon::BADGE.symbol_size(), accent));
        let view = self.control.element(view, Role::Button, self.theme).aria_expanded(expanded);
        let mut semantics = Semantics::new(ShotRole::Popup, "Button");
        semantics.label = Some(self.control.label.to_string());
        let (entries, record) = (self.entries, opener.anchor().record());
        let button = self.control.action(view, OnReturn::PassOn, move |window, cx| {
            let entries = entries.clone();
            opener.press(
                |button, cx| MenuRequest {
                    entries: entries(cx),
                    kind: MenuKind::Menu,
                    placement: MenuPlacement::Below(button),
                    highlighted: None,
                },
                window,
                cx,
            );
        });
        div()
            .relative()
            .flex()
            .child(shot_button(button.menu(true), semantics, &self.control.focus, cx))
            .child(record)
    }
}
