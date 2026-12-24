use bae_gpui_album_page::GpuiStorageState;
use bae_gpui_bae_kit::BridgeReleaseStorageState;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.storage-state.local", |window, cx| {
        draw(BridgeReleaseStorageState::OnOneDevice, window, cx)
    }),
    component("gpui.component.storage-state.pinned", |window, cx| {
        draw(BridgeReleaseStorageState::InStorage { pinned: true }, window, cx)
    }),
    component("gpui.component.storage-state.in-cloud", |window, cx| {
        draw(BridgeReleaseStorageState::InStorage { pinned: false }, window, cx)
    }),
];

fn draw(state: BridgeReleaseStorageState, _: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(GpuiStorageState(state).element(look.theme(), &look.strings(), cx))
}
