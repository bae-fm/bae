use bae_gpui_components::GpuiCloseButton;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.close-button.close", |_, cx| {
        preview(GpuiCloseButton::element(
            "close",
            &cx.focus_handle(),
            BaeShotLook::theme(),
            &BaeShotLook::strings(),
            |_, _| {},
            cx,
        ))
    })];
