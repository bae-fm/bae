use bae_gpui_bae_kit_views::GpuiStepActions;
use bae_gpui_shots_harness::Scene;
use gpui::Styled;

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.step-actions.two-buttons", |_, cx| {
        preview(
            GpuiStepActions::element([preview_slot("Cancel", cx), preview_slot("Join", cx)])
                .w_full(),
        )
    })];
