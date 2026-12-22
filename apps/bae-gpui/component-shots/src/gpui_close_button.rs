use bae_gpui_components::GpuiCloseButton;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.close-button.close", |_, cx| {
        let look = BaeShotLook::COMPONENT;
        preview(GpuiCloseButton::element(
            "close",
            &cx.focus_handle(),
            look.theme(),
            &look.strings(),
            |_, _| {},
            cx,
        ))
    })];
