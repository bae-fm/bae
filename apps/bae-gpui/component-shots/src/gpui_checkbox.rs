use bae_gpui_bae_kit_views::{control::Control, GpuiCheckbox};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.checkbox.off", |_, cx| draw(false, false, cx)),
    component("gpui.component.checkbox.on", |_, cx| draw(true, false, cx)),
    component("gpui.component.checkbox.alert", |_, cx| draw(false, true, cx)),
];

fn draw(checked: bool, alert: bool, cx: &App) -> AnyElement {
    preview(
        GpuiCheckbox {
            control: Control::new("group-by-artist", "Group by artist", &cx.focus_handle()),
            checked,
            alert,
            rtl: false,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .on_change(|_, _, _| {}, cx),
    )
}
