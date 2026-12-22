use bae_gpui_bae_kit::theme::AccentChoice;
use bae_gpui_bae_kit_views::GpuiAccentPicker;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.accent-picker.resting", |window, cx| {
        let look = BaeShotLook::COMPONENT;
        preview(GpuiAccentPicker::element(
            "accent",
            AccentChoice::Pink,
            look.theme(),
            &look.strings(),
            |_, _, _| {},
            window,
            cx,
        ))
    })];
