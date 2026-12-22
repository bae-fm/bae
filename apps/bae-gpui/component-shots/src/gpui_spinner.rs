use bae_gpui_bae_kit_views::GpuiSpinner;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.spinner.alone", |_, _| {
        preview(GpuiSpinner::named_only("Loading", BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.spinner.with-words", |_, _| {
        preview(GpuiSpinner::new("Looking for receivers…", BaeShotLook::COMPONENT.theme()))
    }),
];
