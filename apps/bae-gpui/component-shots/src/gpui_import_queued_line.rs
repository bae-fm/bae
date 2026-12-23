use bae_gpui_release_editing::GpuiImportQueuedLine;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.import-queued-line.queued", |_, cx| {
        let look = BaeShotLook::COMPONENT;
        preview(GpuiImportQueuedLine { theme: look.theme() }.element(&look.strings(), cx))
    })];
