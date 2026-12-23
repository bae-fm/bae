use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeDownloadEntryStep, BridgeReleaseUpload, BridgeStorageRowStatus,
    BridgeUploadActivity, BridgeUploadProgress,
};
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_cells::{GpuiStorageChip, StorageChipRelease};
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};
use crate::storage_preview::chip_parts;

/// One chip of a preview: its release, the upload it waits in, its status, and whether it names
/// its change in full.
struct Chip {
    release: &'static str,
    upload: Option<BridgeReleaseUpload>,
    status: BridgeStorageRowStatus,
    long: bool,
}

fn chip(release: &'static str, status: BridgeStorageRowStatus) -> Chip {
    Chip { release, upload: None, status, long: false }
}

fn long(chip: Chip) -> Chip {
    Chip { long: true, ..chip }
}

/// A chip of a release at rest or failed.
fn at_rest(status: BridgeStorageRowStatus) -> Chip {
    chip("rel-store-1", status)
}

fn uploading(release: &'static str, queued: u32, sending: u32, missing: Option<&str>) -> Chip {
    Chip {
        upload: Some(upload(queued, sending, missing)),
        ..chip(release, BridgeStorageRowStatus::Uploading)
    }
}

/// An upload of `queued` files waiting and `sending` files being sent, held by `missing`.
pub(super) fn upload(queued: u32, sending: u32, missing: Option<&str>) -> BridgeReleaseUpload {
    let activity =
        if sending > 0 { BridgeUploadActivity::Uploading } else { BridgeUploadActivity::Queued };
    BridgeReleaseUpload {
        progress: BridgeUploadProgress { queued, uploading: sending, activity },
        summary: Vec::new(),
        missing: missing.map(str::to_owned),
    }
}

fn pinning(release: &'static str, step: BridgeDownloadEntryStep) -> Chip {
    chip(release, BridgeStorageRowStatus::Pinning { step })
}

fn moving(release: &'static str, step: BridgeDownloadEntryStep) -> Chip {
    chip(release, BridgeStorageRowStatus::MovingToThisDevice { step })
}

const FAILURE: &str = "The network connection was lost.";

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.storage-chip.at-rest", |window, cx| {
        draw(
            vec![
                at_rest(BridgeStorageRowStatus::OnOneDevice),
                at_rest(BridgeStorageRowStatus::Pinned),
                at_rest(BridgeStorageRowStatus::InStorage),
            ],
            window,
            cx,
        )
    }),
    component("gpui.component.storage-chip.moving", |window, cx| {
        draw(
            vec![
                uploading("rel-chip-upload", 0, 1, None),
                pinning("rel-chip-pin", BridgeDownloadEntryStep::Running),
            ],
            window,
            cx,
        )
    }),
    component("gpui.component.storage-chip.download-failed", |window, cx| {
        let status = BridgeStorageRowStatus::DownloadFailed { error: FAILURE.to_owned() };
        draw(vec![at_rest(status)], window, cx)
    }),
    component("gpui.component.storage-chip.move-failed", |window, cx| {
        let file_name = "01 Harbor Lights.flac".to_owned();
        draw(vec![at_rest(BridgeStorageRowStatus::MoveFailed { file_name })], window, cx)
    }),
    component("gpui.component.storage-chip.could-not-move-to-this-mac", |window, cx| {
        let status = BridgeStorageRowStatus::MoveToThisDeviceFailed { error: FAILURE.to_owned() };
        draw(vec![at_rest(status)], window, cx)
    }),
    component("gpui.component.storage-chip.queued", |window, cx| {
        draw(vec![uploading("rel-store-1", 3, 0, None)], window, cx)
    }),
    component("gpui.component.storage-chip.long", |window, cx| {
        draw(
            vec![
                long(uploading("rel-store-1", 3, 0, None)),
                long(pinning("rel-store-1", BridgeDownloadEntryStep::Queued)),
                long(moving("rel-store-1", BridgeDownloadEntryStep::Queued)),
                long(moving("rel-chip-move", BridgeDownloadEntryStep::Running)),
            ],
            window,
            cx,
        )
    }),
    component("gpui.component.storage-chip.queued-to-move-to-this-mac", |window, cx| {
        draw(vec![moving("rel-store-1", BridgeDownloadEntryStep::Queued)], window, cx)
    }),
    component("gpui.component.storage-chip.upload-blocked", |window, cx| {
        draw(vec![uploading("rel-store-1", 3, 0, Some("disc 2.flac"))], window, cx)
    }),
];

/// `chips` in a row, over an upload 60 percent sent, a pin 30 percent downloaded and a move to
/// this computer 45 percent done.
fn draw(chips: Vec<Chip>, window: &mut Window, cx: &mut App) -> AnyElement {
    let parts = chip_parts(
        &[("rel-chip-upload", 0.6)],
        &[("rel-chip-pin", 0.3)],
        &[("rel-chip-move", 0.45)],
        window,
        cx,
    );
    let chips: Vec<_> = chips
        .into_iter()
        .enumerate()
        .map(|(index, chip)| {
            let view = window.use_keyed_state(("chip", index), cx, |_, cx| {
                GpuiStorageChip::new(parts.clone(), cx)
            });
            view.update(cx, |view, cx| {
                let release = StorageChipRelease {
                    release_id: chip.release,
                    upload: chip.upload.as_ref(),
                    status: &chip.status,
                    long: chip.long,
                };
                view.bind(release, cx);
            });
            view
        })
        .collect();
    preview(div().flex().items_start().gap(ThemeSpace::COMPACT).children(chips))
}
