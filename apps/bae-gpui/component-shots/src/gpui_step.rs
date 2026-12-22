use bae_gpui_bae_kit_views::GpuiStep;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.step.with-a-code", |_, cx| {
        preview(
            GpuiStep {
                title: "Tell Ana this code".into(),
                text: None,
                theme: BaeShotLook::COMPONENT.theme(),
            }
            .element("step-title", [preview_slot("Code", cx)], cx),
        )
    })];
