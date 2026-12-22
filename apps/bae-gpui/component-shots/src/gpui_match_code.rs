use bae_gpui_components::GpuiMatchCode;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::AnyElement;

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.match-code.waiting", |_, _| draw(true, false)),
    component("gpui.component.match-code.alone", |_, _| draw(false, false)),
    component("gpui.component.match-code.dialog", |_, _| draw(true, true)),
];

fn draw(waiting: bool, dialog: bool) -> AnyElement {
    preview(
        GpuiMatchCode {
            code: "412 778".into(),
            dialog,
            waiting: waiting.then(|| "Waiting for your other device…".into()),
        }
        .element(BaeShotLook::COMPONENT.theme()),
    )
}
