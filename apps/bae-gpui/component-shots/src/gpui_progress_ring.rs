use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::GpuiProgressRing;
use gpui::AppContext;

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.progress-ring.progress", |window, cx| {
        let ring = window.use_keyed_state("progress-ring", cx, |_, cx| {
            let theme = GpuiWindowTheme::fixed(BaeShotLook::COMPONENT.theme(), cx);
            cx.new(|cx| {
                let mut ring = GpuiProgressRing::new(theme, cx);
                ring.show(Some(0.4), FastValueArrival::Current, cx);
                ring
            })
        });
        preview(ring.read(cx).clone())
    })];
