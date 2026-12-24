use std::rc::Rc;

use bae_gpui_album_page::{GpuiStorageBand, StorageBandActions};
use bae_gpui_bae_kit::{
    BridgeDownloadEntryStep, BridgeMessage, BridgeMessageArg, BridgeMoveToThisDeviceStatus,
    BridgeReleaseDownloadStatus, BridgeReleaseStorageAction, BridgeReleaseStorageBand,
    BridgeReleaseStorageState, BridgeStorageRowStatus, BridgeUploadStep,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, AppContext, ParentElement, Styled, Window};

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
        draw(sending(BridgeUploadStep::Sending), window, cx)
    }),
    component("gpui.component.storage-band.files-waiting", |window, cx| {
        draw(sending(BridgeUploadStep::Queued), window, cx)
    }),
    component("gpui.component.storage-band.original-missing", |window, cx| {
        let step = BridgeUploadStep::WaitingForFile { file_name: "disc 2.flac".to_owned() };
        draw(sending(step), window, cx)
    }),
    component("gpui.component.storage-band.pin-queued", |window, cx| {
        let step = BridgeDownloadEntryStep::Queued;
        let change = Some(BridgeStorageRowStatus::Pinning { step });
        draw(downloading(BridgeReleaseDownloadStatus::Queued, change, false), window, cx)
    }),
    component("gpui.component.storage-band.pinning", |window, cx| {
        let step = BridgeDownloadEntryStep::Running;
        let change = Some(BridgeStorageRowStatus::Pinning { step });
        draw(downloading(BridgeReleaseDownloadStatus::Downloading, change, true), window, cx)
    }),
    component("gpui.component.storage-band.pin-failed", |window, cx| {
        let failed = BridgeReleaseDownloadStatus::Failed { error: FAILURE.to_owned() };
        draw(downloading(failed, None, false), window, cx)
    }),
    component("gpui.component.storage-band.queued-to-move-to-this-mac", |window, cx| {
        let step = BridgeDownloadEntryStep::Queued;
        let change = Some(BridgeStorageRowStatus::MovingToThisDevice { step });
        draw(moving(BridgeMoveToThisDeviceStatus::Queued, change, true), window, cx)
    }),
    component("gpui.component.storage-band.moving-to-this-mac", |window, cx| {
        let step = BridgeDownloadEntryStep::Running;
        let change = Some(BridgeStorageRowStatus::MovingToThisDevice { step });
        draw(moving(BridgeMoveToThisDeviceStatus::Making, change, true), window, cx)
    }),
    component("gpui.component.storage-band.could-not-move-to-this-mac", |window, cx| {
        let failed = BridgeMoveToThisDeviceStatus::Failed { error: FAILURE.to_owned() };
        draw(moving(failed, None, false), window, cx)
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
        change: None,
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

/// A local release whose files are on their way to the cloud, their upload at `step`.
fn sending(step: BridgeUploadStep) -> BridgeReleaseStorageBand {
    let change = Some(BridgeStorageRowStatus::Uploading { step });
    let state = BridgeReleaseStorageState::OnOneDevice;
    BridgeReleaseStorageBand { change, transitioning: true, ..resting(state) }
}

fn downloading(
    status: BridgeReleaseDownloadStatus,
    change: Option<BridgeStorageRowStatus>,
    transitioning: bool,
) -> BridgeReleaseStorageBand {
    let download_status = Some(status);
    BridgeReleaseStorageBand { download_status, change, transitioning, ..cloud() }
}

fn moving(
    status: BridgeMoveToThisDeviceStatus,
    change: Option<BridgeStorageRowStatus>,
    transitioning: bool,
) -> BridgeReleaseStorageBand {
    let move_to_this_device = Some(status);
    BridgeReleaseStorageBand { move_to_this_device, change, transitioning, ..cloud() }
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
