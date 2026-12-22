use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::{control::Control, GpuiSwitch};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.switch.on", |_, cx| draw(true, true, cx)),
    component("gpui.component.switch.off", |_, cx| draw(false, true, cx)),
    component("gpui.component.switch.disabled", |_, cx| draw(true, false, cx)),
];

fn draw(on: bool, enabled: bool, cx: &App) -> AnyElement {
    preview(
        GpuiSwitch {
            control: Control::new("restore-on-launch", "Restore on launch", &cx.focus_handle())
                .enabled(enabled),
            on,
            direction: TextDirection::LeftToRight,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .on_change(|_, _, _| {}, cx),
    )
}
