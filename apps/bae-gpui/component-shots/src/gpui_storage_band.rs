use std::rc::Rc;

use bae_gpui_album_page::{GpuiStorageBand, StorageBandActions};
use bae_gpui_bae_kit::{
    BridgeDownloadEntryStep, BridgeError, BridgeErrorCategory, BridgeMoveFailure,
    BridgeOtherDevice, BridgeReleaseDownloadStatus, BridgeReleaseStorageBand,
    BridgeReleaseStorageState, BridgeStorageRowStatus, BridgeUploadStep,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fixtures::album::storage::resting;
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};
use crate::storage_preview::chip_parts;

const FAILURE: &str = "The network connection was lost.";

/// The failure that a failed transfer's row carries.
fn failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Internal, FAILURE)
}

pub(super) const SCENES: [Scene<ComponentDraw>; 14] = [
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
        let failed = BridgeReleaseDownloadStatus::Failed { error: failure() };
        draw(downloading(failed, None, false), window, cx)
    }),
    component("gpui.component.storage-band.queued-to-move-to-this-mac", |window, cx| {
        let step = BridgeDownloadEntryStep::Queued;
        let change = Some(BridgeStorageRowStatus::MovingToThisDevice { step });
        draw(moving(change), window, cx)
    }),
    component("gpui.component.storage-band.moving-to-this-mac", |window, cx| {
        let step = BridgeDownloadEntryStep::Running;
        let change = Some(BridgeStorageRowStatus::MovingToThisDevice { step });
        draw(moving(change), window, cx)
    }),
    component("gpui.component.storage-band.could-not-move-to-this-mac", |window, cx| {
        let move_to_this_device_error = Some(failure());
        draw(BridgeReleaseStorageBand { move_to_this_device_error, ..cloud() }, window, cx)
    }),
    component("gpui.component.storage-band.could-not-move-to-the-cloud", |window, cx| {
        draw(move_failed(), window, cx)
    }),
    component("gpui.component.storage-band.not-sent-yet", |window, cx| {
        let device = BridgeOtherDevice::Active { name: "Ben’s MacBook".to_owned() };
        let state = BridgeReleaseStorageState::OnOtherDevice { device };
        draw(BridgeReleaseStorageBand { storage_actions: Vec::new(), ..resting(state) }, window, cx)
    }),
];

/// A local release whose move to the cloud failed, which offers no storage action.
fn move_failed() -> BridgeReleaseStorageBand {
    let move_failure = Some(BridgeMoveFailure {
        changed: "01 Harbor Lights.flac".to_owned(),
        detail: Some("The original changed after the move began.".to_owned()),
    });
    let state = BridgeReleaseStorageState::OnOneDevice;
    BridgeReleaseStorageBand { move_failure, storage_actions: Vec::new(), ..resting(state) }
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

/// The band of a release whose move to this device is the change `change`.
fn moving(change: Option<BridgeStorageRowStatus>) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand { change, transitioning: true, ..cloud() }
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
            retry_pin: Rc::new(|_, _| ()),
            cancel_upload: Rc::new(|_, _| ()),
            export: Rc::new(|_, _| ()),
            save_as: Rc::new(|_, _| ()),
            show_original: Rc::new(|_, _, _| ()),
        };
        GpuiStorageBand::new(RELEASE.to_owned(), storage, parts, stack, actions, cx)
    });
    preview(div().w_full().child(band))
}
