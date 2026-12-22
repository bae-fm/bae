use bae_gpui_components::GpuiSearchSection;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.search-section.default", |_, cx| {
        preview(GpuiSearchSection("Albums".into()).element(BaeShotLook::COMPONENT.theme(), cx))
    })];
