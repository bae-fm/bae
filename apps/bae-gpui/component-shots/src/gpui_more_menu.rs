use std::rc::Rc;

use bae_gpui_bae_kit_views::{control::Control, MenuKind, Presentations};
use bae_gpui_components::{GpuiMoreMenu, MoreMenuLook};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, FocusHandle, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_menu::{face, item},
    gpui_presentations::stack,
    scenes::{component, keyboard_focus, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.more-menu.closed", |window, cx| {
        closed(MoreMenuLook::Plain, true, cx.focus_handle(), window, cx)
    }),
    component("gpui.component.more-menu.focused", |window, cx| {
        let focus = keyboard_focus(window, cx);
        closed(MoreMenuLook::Plain, true, focus, window, cx)
    }),
    component("gpui.component.more-menu.open", |window, cx| {
        let stack = stack(window, cx);
        let button = more(MoreMenuLook::Plain, true, &cx.focus_handle(), stack);
        let entries = vec![
            item("Details…"),
            item("Rename…"),
            bae_gpui_bae_kit_views::MenuEntry::Divider,
            item("Remove from this computer…"),
        ];
        let menu = face(entries, Some(1), MenuKind::Menu, cx);
        preview(
            div().w_full().h(px(150.)).flex().justify_end().items_start().child(
                div()
                    .relative()
                    .child(button)
                    .child(div().absolute().top_full().right_0().mt(px(4.)).child(menu)),
            ),
        )
        .into_any_element()
    }),
    component("gpui.component.more-menu.off", |window, cx| {
        closed(MoreMenuLook::Plain, false, cx.focus_handle(), window, cx)
    }),
    component("gpui.component.more-menu.boxed", |window, cx| {
        closed(MoreMenuLook::Boxed, true, cx.focus_handle(), window, cx)
    }),
    component("gpui.component.more-menu.overlay", |window, cx| {
        closed(MoreMenuLook::Overlay, true, cx.focus_handle(), window, cx)
    }),
];

fn more(
    look: MoreMenuLook,
    enabled: bool,
    focus: &FocusHandle,
    stack: gpui::Entity<Presentations>,
) -> GpuiMoreMenu {
    GpuiMoreMenu {
        control: Control::new("more", "More", focus).enabled(enabled),
        look,
        concealed: false,
        entries: Rc::new(|_| Vec::new()),
        stack,
        theme: BaeShotLook::COMPONENT.theme(),
    }
}

fn closed(
    look: MoreMenuLook,
    enabled: bool,
    focus: FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let stack = stack(window, cx);
    preview(div().w_full().flex().justify_end().child(more(look, enabled, &focus, stack)))
        .into_any_element()
}
