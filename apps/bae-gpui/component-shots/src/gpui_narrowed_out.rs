use bae_gpui_release_editing::GpuiNarrowedOut;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.narrowed-out.closed", |_, cx| draw(false, cx)),
    component("gpui.component.narrowed-out.shown", |_, cx| draw(true, cx)),
];

fn draw(expanded: bool, cx: &App) -> AnyElement {
    let line = GpuiNarrowedOut {
        count: 3,
        expanded,
        focus: cx.focus_handle(),
        theme: BaeShotLook::theme(),
    };
    preview(line.element("narrowed-out", &BaeShotLook::strings(), |_, _, _| {}, cx))
}
