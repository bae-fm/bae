use std::rc::Rc;

use bae_gpui_bae_kit_views::{control::Control, GpuiPopUpButton, MenuKind, Presentations};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Entity, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_menu::{checked, face, item},
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.pop-up-button.resting", |window, cx| closed(false, true, window, cx)),
    component("gpui.component.pop-up-button.off", |window, cx| closed(false, false, window, cx)),
    component("gpui.component.pop-up-button.native", |window, cx| closed(true, true, window, cx)),
    component("gpui.component.pop-up-button.open", |window, cx| open(false, window, cx)),
    component("gpui.component.pop-up-button.menu-inside", |window, cx| open(true, window, cx)),
];

fn button(native: bool, enabled: bool, stack: Entity<Presentations>, cx: &App) -> GpuiPopUpButton {
    GpuiPopUpButton {
        control: Control::new("share", "Share with", &cx.focus_handle()).enabled(enabled),
        value: "Only me".into(),
        entries: Rc::new(|_| Vec::new()),
        native,
        width: None,
        stack,
        theme: BaeShotLook::COMPONENT.theme(),
    }
}

fn closed(native: bool, enabled: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    preview(div().flex().child(button(native, enabled, stack, cx))).into_any_element()
}

/// The open choices, the chosen line on the button's line.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn open(inside: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let button = button(false, true, stack, cx);
    let entries = vec![item("Off"), checked("Only me"), item("Everyone")];
    let menu = face(entries, Some(1), MenuKind::PopUp, cx);
    let menu = div().absolute().top(px(-30.)).child(menu);
    let menu = if inside { menu.right(px(-6.)) } else { menu.left(px(-31.)) };
    preview(
        div()
            .pt(px(40.))
            .pb(px(50.))
            .pl(px(40.))
            .child(div().relative().flex().child(button).child(menu)),
    )
    .into_any_element()
}
