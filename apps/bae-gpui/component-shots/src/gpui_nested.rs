use bae_gpui_components::{BoxRow, GpuiBox, GpuiNested, NestedPart};
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.nested.field-and-notice", |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let nested = GpuiNested { parts: vec![NestedPart::Content(preview_slot("Content", cx))] };
        preview(GpuiBox { rows: vec![BoxRow::Nested(nested)], empty: None }.element(
            look.theme(),
            &look.strings(),
            window,
            cx,
        ))
    })];
