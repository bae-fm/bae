use bae_gpui_album_page::GpuiStorageState;
use bae_gpui_bae_kit::{BridgeOtherDevice, BridgeReleaseStorageState, LibraryHome};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.storage-state.local", |window, cx| {
        draw(BridgeReleaseStorageState::OnOneDevice, window, cx)
    }),
    component("gpui.component.storage-state.pinned", |window, cx| {
        draw(BridgeReleaseStorageState::InStorage { pinned: true }, window, cx)
    }),
    component("gpui.component.storage-state.in-cloud", |window, cx| {
        draw(BridgeReleaseStorageState::InStorage { pinned: false }, window, cx)
    }),
    component("gpui.component.storage-state.not-sent-yet", |window, cx| {
        let device = BridgeOtherDevice::Active { name: "Ben’s MacBook".to_owned() };
        draw(BridgeReleaseStorageState::OnOtherDevice { device }, window, cx)
    }),
];

fn draw(state: BridgeReleaseStorageState, _: &mut Window, cx: &mut App) -> AnyElement {
    preview(GpuiStorageState(state).element(
        &LibraryHome::Cloud,
        BaeShotLook::theme(),
        &BaeShotLook::strings(),
        cx,
    ))
}
