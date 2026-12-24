use bae_gpui_bae_kit::{
    BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage,
    BridgeStorageKind::{self, BeforeReset, Cache, Library, Pinned},
    BridgeStoragePart, StorageUsage,
};
use bae_gpui_components::GpuiStorageUsage;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

const PINNED: (BridgeStorageKind, u64) = (Pinned, 6_100_000_000);
const CACHE: (BridgeStorageKind, u64) = (Cache, 1_800_000_000);
const LIBRARY: (BridgeStorageKind, u64) = (Library, 420_000_000);
const BEFORE_RESET: (BridgeStorageKind, u64) = (BeforeReset, 960_000_000);

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.storage-usage.usual", |window, cx| {
        draw(&[PINNED, CACHE, LIBRARY], window, cx)
    }),
    component("gpui.component.storage-usage.from-before-a-reset", |window, cx| {
        draw(&[PINNED, CACHE, LIBRARY, BEFORE_RESET], window, cx)
    }),
    component("gpui.component.storage-usage.nothing-pinned", |window, cx| {
        draw(&[CACHE, LIBRARY], window, cx)
    }),
];

fn draw(
    parts: &[(BridgeStorageKind, u64)],
    window: &gpui::Window,
    cx: &gpui::App,
) -> gpui::AnyElement {
    let storage = BridgeDeviceStorage {
        total: parts.iter().map(|(_, bytes)| bytes).sum(),
        parts: parts.iter().map(|&(kind, bytes)| BridgeStoragePart { kind, bytes }).collect(),
        cache: CACHE.1,
        can_clear_cache: true,
        cache_limit: BridgeCacheLimit {
            choice: BridgeCacheLimitChoice::Gb20,
            bytes: 20_000_000_000,
        },
        cache_limits: Vec::new(),
        before_reset: None,
    };
    let look = BaeShotLook::COMPONENT;
    let usage = GpuiStorageUsage(StorageUsage::new(&storage));
    preview(div().w_full().child(usage.element(look.theme(), &look.strings(), window, cx)))
}
