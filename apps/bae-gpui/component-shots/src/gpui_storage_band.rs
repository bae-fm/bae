use std::rc::Rc;

use bae_gpui_album_page::{GpuiStorageBand, StorageBandActions};
use bae_gpui_bae_kit::{
    BridgeMessage, BridgeMessageArg, BridgeMoveToThisDeviceStatus, BridgeReleaseDownloadStatus,
    BridgeReleaseStorageAction, BridgeReleaseStorageBand, BridgeReleaseStorageState,
    BridgeReleaseUpload,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::gpui_storage_chip::upload;
use crate::scenes::{component, preview, ComponentDraw};
use crate::storage_preview::chip_parts;

const FAILURE: &str = "The network connection was lost.";

pub(super) const SCENES: [Scene<ComponentDraw>; 13] = [
    component("gpui.component.storage-band.in-cloud", |window, cx| draw(cloud(), window, cx)),
    component("gpui.component.storage-band.local", |window, cx| {
        draw(resting(BridgeReleaseStorageState::OnOneDevice), window, cx)
    }),
    component("gpui.component.storage-band.pinned", |window, cx| {
        draw(resting(BridgeReleaseStorageState::InStorage { pinned: true }), window, cx)
    }),
    component("gpui.component.storage-band.uploading", |window, cx| {
        draw(sending(upload(0, 1, None)), window, cx)
    }),
    component("gpui.component.storage-band.files-waiting", |window, cx| {
        draw(sending(upload(3, 0, None)), window, cx)
    }),
    component("gpui.component.storage-band.original-missing", |window, cx| {
        draw(sending(upload(3, 0, Some("disc 2.flac"))), window, cx)
    }),
    component("gpui.component.storage-band.pin-queued", |window, cx| {
        draw(downloading(BridgeReleaseDownloadStatus::Queued, false), window, cx)
    }),
    component("gpui.component.storage-band.pinning", |window, cx| {
        draw(downloading(BridgeReleaseDownloadStatus::Downloading, true), window, cx)
    }),
    component("gpui.component.storage-band.pin-failed", |window, cx| {
        let failed = BridgeReleaseDownloadStatus::Failed { error: FAILURE.to_owned() };
        draw(downloading(failed, false), window, cx)
    }),
    component("gpui.component.storage-band.queued-to-move-to-this-mac", |window, cx| {
        draw(moving(BridgeMoveToThisDeviceStatus::Queued, true), window, cx)
    }),
    component("gpui.component.storage-band.moving-to-this-mac", |window, cx| {
        draw(moving(BridgeMoveToThisDeviceStatus::Making, true), window, cx)
    }),
    component("gpui.component.storage-band.could-not-move-to-this-mac", |window, cx| {
        let failed = BridgeMoveToThisDeviceStatus::Failed { error: FAILURE.to_owned() };
        draw(moving(failed, false), window, cx)
    }),
    component("gpui.component.storage-band.why", |window, cx| {
        let line = BridgeMessage {
            key: "core.release.on_device".to_owned(),
            args: vec![BridgeMessageArg::new("device", "Studio Mac".to_owned())],
        };
        draw(BridgeReleaseStorageBand { unplayable_line: Some(line), ..cloud() }, window, cx)
    }),
];

/// A release resting in `state`, offering what the board's rows offer.
fn resting(state: BridgeReleaseStorageState) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        storage_state: state,
        storage_actions: vec![
            BridgeReleaseStorageAction::Pin,
            BridgeReleaseStorageAction::MoveToThisDevice,
        ],
        upload: None,
        transitioning: false,
        unplayable_line: None,
        shows_transfer_lines: false,
        download_status: None,
        move_to_this_device: None,
    }
}

fn cloud() -> BridgeReleaseStorageBand {
    resting(BridgeReleaseStorageState::InStorage { pinned: false })
}

/// A local release whose files are on their way to the cloud.
fn sending(upload: BridgeReleaseUpload) -> BridgeReleaseStorageBand {
    let state = BridgeReleaseStorageState::OnOneDevice;
    BridgeReleaseStorageBand { upload: Some(upload), transitioning: true, ..resting(state) }
}

fn downloading(
    status: BridgeReleaseDownloadStatus,
    transitioning: bool,
) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand { download_status: Some(status), transitioning, ..cloud() }
}

fn moving(status: BridgeMoveToThisDeviceStatus, transitioning: bool) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand { move_to_this_device: Some(status), transitioning, ..cloud() }
}

/// The band of `storage`, over a pin and a move each 40 percent done and an upload 40 percent
/// sent.
fn draw(storage: BridgeReleaseStorageBand, window: &mut Window, cx: &mut App) -> AnyElement {
    const RELEASE: &str = "rel-band-1";
    let parts = chip_parts(&[(RELEASE, 0.4)], &[(RELEASE, 0.4)], &[(RELEASE, 0.4)], window, cx);
    let band = window.use_keyed_state("storage-band", cx, |window, cx| {
        let (theme, strings) = (parts.theme.clone(), parts.strings.clone());
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, theme, strings, true, window, cx));
        let actions = StorageBandActions {
            run: Rc::new(|_, _, _| ()),
            cancel_pin: Rc::new(|_, _| ()),
            export: Rc::new(|_, _| ()),
            save_as: Rc::new(|_, _| ()),
        };
        GpuiStorageBand::new(RELEASE.to_owned(), storage, parts, stack, actions, cx)
    });
    preview(div().w_full().child(band))
}
