use bae_gpui_bae_kit::{BridgeStorageKind, StorageSegment};
use bae_gpui_components::GpuiUsageKey;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.usage-key.pinned", |window, cx| {
        draw(BridgeStorageKind::Pinned, "Pinned", "6.1 GB", window, cx)
    }),
    component("gpui.component.usage-key.cache", |window, cx| {
        draw(BridgeStorageKind::Cache, "Cache", "1.8 GB", window, cx)
    }),
    component("gpui.component.usage-key.library", |window, cx| {
        draw(BridgeStorageKind::Library, "Library", "420 MB", window, cx)
    }),
    component("gpui.component.usage-key.from-before-the-reset", |window, cx| {
        draw(BridgeStorageKind::BeforeReset, "From before the reset", "960 MB", window, cx)
    }),
];

fn draw(
    kind: BridgeStorageKind,
    title: &'static str,
    size: &'static str,
    window: &gpui::Window,
    cx: &gpui::App,
) -> gpui::AnyElement {
    let color = StorageSegment { kind, bytes: 0, share: 0. }.accent().colors().selection;
    let key = GpuiUsageKey { color, title: title.into(), size: size.into() };
    preview(key.element(BaeShotLook::COMPONENT.theme(), window, cx))
}
