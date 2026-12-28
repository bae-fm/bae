use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.box.rows", |window, cx| {
        let rows = ["This device", "Phone", "Laptop"]
            .map(|label| BoxRow::Control(preview_slot(label, cx)));
        preview(GpuiBox { rows: rows.into(), empty: None }.element(
            BaeShotLook::theme(),
            &BaeShotLook::strings(),
            window,
            cx,
        ))
    }),
    component("gpui.component.box.empty", |window, cx| {
        preview(GpuiBox { rows: vec![], empty: Some("No devices yet".into()) }.element(
            BaeShotLook::theme(),
            &BaeShotLook::strings(),
            window,
            cx,
        ))
    }),
];
