//! A face that shows what is chosen and opens the choices in a menu under it.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeOpacity};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    focus::kept_focus,
    shot_elements::{shot_button, Role as ShotRole, Semantics},
    MenuKind, MenuLines, MenuOpener, MenuPlacement, MenuRequest, PresentationId, Presentations,
};
use gpui::{
    div, prelude::FluentBuilder, App, Div, ElementId, Entity, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement, Styled,
    Window,
};

/// What a caller does with each menu of its pop-up as the menu opens.
pub type PopUpOpened = Rc<dyn Fn(PresentationId, &mut App)>;

#[derive(IntoElement)]
pub struct GpuiMenuPopUp {
    pub id: ElementId,
    /// Names what the pop-up chooses.
    pub label: SharedString,
    /// What is chosen, as a screen reader reads it.
    pub value: SharedString,
    /// The tooltip.
    pub help: SharedString,
    pub face: Div,
    /// The face's fill under the pointer and while the menu is open.
    pub lit: Rgba,
    pub entries: MenuLines,
    /// Given each menu as it opens, for a caller that changes its lines while it is open.
    pub opened: Option<PopUpOpened>,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    /// A pop-up that is off dims and opens no menu.
    pub enabled: bool,
}

impl RenderOnce for GpuiMenuPopUp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = kept_focus(self.id.clone(), window, cx);
        let enabled = self.enabled;
        let control = Control::new(self.id, self.label, &focus).enabled(enabled);
        let opener = MenuOpener::of(&control.id, &self.stack, window, cx);
        let expanded = opener.is_open();
        let lit = self.lit;
        let view = control
            .element(self.face, Role::ComboBox, self.theme)
            .when(enabled, |view| view.hover(move |style| style.bg(lit)))
            .when(expanded, |view| view.bg(lit))
            .when(!enabled, |view| view.opacity(ThemeOpacity::OFF))
            // A help tag that says the value is heard as the value, not again as a description.
            .map(|view| match self.help == self.value {
                true => view.tooltip(help_tip(self.help, self.theme)),
                false => view.help_tag(self.help, self.theme),
            })
            .aria_value(self.value.clone())
            .aria_expanded(expanded);
        let mut semantics = Semantics::new(ShotRole::Popup, "combobox");
        semantics.label = Some(control.label.to_string());
        semantics.enabled = enabled;
        semantics.value = Some(self.value.to_string());
        let (entries, opened, record) = (self.entries, self.opened, opener.anchor().record());
        let button = control.action(view, OnReturn::PassOn, move |window, cx| {
            let lines = entries(cx);
            let menu = opener.press(
                |button, _| MenuRequest {
                    entries: lines,
                    kind: MenuKind::Menu,
                    placement: MenuPlacement::Below(button),
                    highlighted: None,
                },
                window,
                cx,
            );
            if let Some((menu, opened)) = menu.zip(opened.as_ref()) {
                opened(menu, cx);
            }
        });
        div()
            .relative()
            .flex()
            .min_w_0()
            .child(shot_button(button.menu(true), semantics, &control.focus, cx))
            .child(record)
    }
}
