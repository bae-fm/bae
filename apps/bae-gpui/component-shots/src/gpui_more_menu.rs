use std::rc::Rc;

use bae_gpui_bae_kit_views::{control::Control, MenuKind, Presentations};
use bae_gpui_components::{GpuiMoreMenu, MoreMenuLook};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_menu::{face, item},
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.more-menu.closed", |window, cx| {
        closed(MoreMenuLook::Plain, true, window, cx)
    }),
    component("gpui.component.more-menu.open", |window, cx| {
        let stack = stack(window, cx);
        let button = more(MoreMenuLook::Plain, true, stack, cx);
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
        closed(MoreMenuLook::Plain, false, window, cx)
    }),
    component("gpui.component.more-menu.boxed", |window, cx| {
        closed(MoreMenuLook::Boxed, true, window, cx)
    }),
    component("gpui.component.more-menu.overlay", |window, cx| {
        closed(MoreMenuLook::Overlay, true, window, cx)
    }),
];

fn more(
    look: MoreMenuLook,
    enabled: bool,
    stack: gpui::Entity<Presentations>,
    cx: &App,
) -> GpuiMoreMenu {
    GpuiMoreMenu {
        control: Control::new("more", "More", &cx.focus_handle()).enabled(enabled),
        look,
        concealed: false,
        entries: Rc::new(|_| Vec::new()),
        stack,
        theme: BaeShotLook::COMPONENT.theme(),
    }
}

fn closed(look: MoreMenuLook, enabled: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    preview(div().w_full().flex().justify_end().child(more(look, enabled, stack, cx)))
        .into_any_element()
}
