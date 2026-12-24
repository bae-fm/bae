//! The buttons of the sort row, each of which draws its own face.

use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    shot_elements::{Role as ShotRole, Semantics},
    MenuEntry, MenuKind, MenuOpener, MenuPlacement, MenuRequest, Presentations,
};
use gpui::{
    div, AnyElement, App, Div, Entity, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

/// What a button of the sort row is, apart from its face.
pub(crate) struct SortButton {
    pub(crate) control: Control,
    /// What pointing at the button says.
    pub(crate) help: SharedString,
    pub(crate) theme: GpuiTheme,
}

impl SortButton {
    /// `face` as a button that `press` answers.
    pub(crate) fn press(
        self,
        face: Div,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let view = self
            .control
            .element(face, Role::Button, self.theme)
            .tooltip(help_tip(self.help, self.theme));
        self.control.pressed_button(view, OnReturn::PassOn, press, cx)
    }

    /// `face` as a button that opens a menu of `entries` under itself.
    pub(crate) fn menu(
        self,
        face: Div,
        entries: Vec<MenuEntry>,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let opener = MenuOpener::of(&self.control.id, stack, window, cx);
        let mut semantics = Semantics::new(ShotRole::Popup, "Button");
        semantics.label = Some(self.control.label.to_string());
        let view = self
            .control
            .element(face, Role::Button, self.theme)
            .aria_expanded(opener.is_open(cx))
            .tooltip(help_tip(self.help, self.theme));
        let record = opener.anchor().record();
        let entries: Rc<[MenuEntry]> = entries.into();
        let button = self.control.action(view, OnReturn::PassOn, move |window, cx| {
            opener.open(
                |button, _| MenuRequest {
                    entries: entries.to_vec(),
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
            .child(button.menu(true).observed(semantics, cx))
            .child(record)
            .into_any_element()
    }
}
