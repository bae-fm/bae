use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiStepper;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.stepper.default", |_, cx| draw(true, cx)),
    component("gpui.component.stepper.off", |_, cx| draw(false, cx)),
];

fn draw(enabled: bool, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    let label = text!(strings, Localizable, "Number of %@", "CD");
    preview(
        GpuiStepper {
            control: Control::new("cd-count", label, &cx.focus_handle()).enabled(enabled),
            value: 1,
            theme: look.theme(),
        }
        .on_change(|_, _, _| {}, cx),
    )
}
