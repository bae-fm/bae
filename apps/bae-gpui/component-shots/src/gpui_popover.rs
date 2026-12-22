use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Div, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.popover.default", |_, cx| {
        under(popover(false, from_right(false, px(40.)), cx))
    }),
    component("gpui.component.popover.above", |_, cx| {
        room()
            .child(div().absolute().bottom(px(10.)).right_0().child(popover(
                false,
                from_right(true, px(40.)),
                cx,
            )))
            .into_any_element()
    }),
    component("gpui.component.popover.flush", |_, cx| {
        under(popover(true, from_right(false, px(40.)), cx))
    }),
    component("gpui.component.popover.centred-under-its-control", |_, cx| {
        // The control is 120 by 22 in the middle of the row's top.
        room()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(30.))
            .child(popover(false, PopoverArrow::Middle, cx))
            .into_any_element()
    }),
    component("gpui.component.popover.arrow-in-the-middle", |_, cx| {
        under(popover(false, from_right(false, px(140.)), cx))
    }),
];

fn from_right(above_control: bool, distance: gpui::Pixels) -> PopoverArrow {
    PopoverArrow::FromRight { above_control, distance }
}

fn popover(flush: bool, arrow: PopoverArrow, cx: &App) -> GpuiPopover {
    GpuiPopover {
        theme: BaeShotLook::COMPONENT.theme(),
        width: px(280.),
        flush,
        arrow,
        content: preview_slot("Popover content", cx),
    }
}

fn room() -> Div {
    div().relative().w_full().h(px(160.)).bg(BaeShotLook::COMPONENT.theme().surfaces().elevated)
}

fn under(popover: GpuiPopover) -> AnyElement {
    room().child(div().absolute().top(px(10.)).right_0().child(popover)).into_any_element()
}
