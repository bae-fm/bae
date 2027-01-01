//! What the boards' Storage sheets read over the open album: where the release's bytes are
//! and the files it has.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAwaitedOriginal, BridgeFile, BridgeFileKind, BridgeMoveFailure, BridgeOriginalProblem,
    BridgeOtherDevice, BridgeReleaseDownloadStatus, BridgeReleasePlayability,
    BridgeReleaseStorageAction, BridgeReleaseStorageBand, BridgeReleaseStorageState,
    BridgeReleaseUploadTransfer, BridgeStorageRowStatus, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUnavailableOriginals, BridgeUploadBar, BridgeUploadStep,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

use super::{library_showing, page, showing_in};
use crate::{
    cd_flac,
    main_window::{self, RELEASE_ID},
    settings::kept_library::{keep_on, COMPUTER},
};

/// The device that has the files of [`on_another_device`].
const OTHER_DEVICE: &str = "Ana’s Mac";

/// The open album with its release in the cloud.
pub fn cloud() -> FakeBridgeHost {
    let library = library_showing(page());
    stocked(library, resting(BridgeReleaseStorageState::InStorage { pinned: false }), None)
}

/// [`cloud`] with the release pinned on this computer.
pub fn pinned() -> FakeBridgeHost {
    let mut band = resting(BridgeReleaseStorageState::InStorage { pinned: true });
    band.storage_actions[0] = BridgeReleaseStorageAction::Unpin;
    stocked(library_showing(page()), band, None)
}

/// [`cloud`] while the release's files are on their way there, two fifths sent.
pub fn uploading() -> FakeBridgeHost {
    let mut band = resting(BridgeReleaseStorageState::OnOneDevice);
    band.storage_actions = Vec::new();
    band.change = Some(BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Sending });
    band.transitioning = true;
    let total: u64 = files().iter().map(|file| file.file_size).sum();
    let bar = BridgeUploadBar { bytes_done: total * 2 / 5, bytes_total: total, fraction: 0.4 };
    let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 6_400_000 };
    let sent = BridgeTransfersFastValueChange {
        key: RELEASE_ID.as_bytes().to_vec(),
        value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
    };
    stocked(library_showing(page()), band, Some(sent))
}

/// The open album with its release on this computer only, after its move to the cloud failed
/// because its first file changed since import.
pub fn move_failed() -> FakeBridgeHost {
    let mut band = resting(BridgeReleaseStorageState::OnOneDevice);
    band.storage_actions = Vec::new();
    band.move_failure = Some(BridgeMoveFailure {
        changed: files().remove(0).name,
        detail: Some("The original changed after the move began.".into()),
    });
    stocked(library_showing(page()), band, None)
}

/// The open album with its release's files on another device of the person's, so that
/// this computer cannot play it while it plays another track.
pub fn on_another_device() -> FakeBridgeHost {
    let mut page = page();
    keep_elsewhere(&mut page);
    page.choices.releases[0].holds_current_track = false;
    for track in &mut page.track_list.track_groups[0].tracks {
        track.current = None;
    }
    let library = showing_in(main_window::library_without_the_first(), page);
    let device = BridgeOtherDevice::Active { name: OTHER_DEVICE.into() };
    let mut band = resting(BridgeReleaseStorageState::OnOtherDevice { device });
    band.storage_actions = Vec::new();
    stocked(library, band, None)
}

/// The open album in a library that this computer keeps, where the original of the release's first
/// file has `problem`.
pub fn kept_here(problem: Option<BridgeOriginalProblem>) -> FakeBridgeHost {
    let unavailable = problem.map(|problem| BridgeUnavailableOriginals {
        problem,
        file_name: files().remove(0).name,
        files: 1,
    });
    let mut band = resting(BridgeReleaseStorageState::OnThisComputer { unavailable });
    band.storage_actions = Vec::new();
    let mut library = library_showing(page());
    keep_on(None, &mut library);
    stocked(library, band, None)
}

/// The release's band in a library that another computer keeps.
fn band_kept_on() -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        storage_actions: vec![BridgeReleaseStorageAction::Pin],
        ..resting(BridgeReleaseStorageState::InStorage { pinned: false })
    }
}

/// The open album in a library that Ana's Mac keeps.
pub fn kept_on() -> FakeBridgeHost {
    let mut library = library_showing(page());
    keep_on(Some(COMPUTER), &mut library);
    stocked(library, band_kept_on(), None)
}

/// [`kept_on`], where a pin of the release waits for its first original, which is missing there.
pub fn pin_waits_for_original() -> FakeBridgeHost {
    let original = BridgeAwaitedOriginal {
        file_name: files().remove(0).name,
        problem: BridgeOriginalProblem::Missing,
        computer: COMPUTER.into(),
    };
    let mut band = band_kept_on();
    band.change = Some(BridgeStorageRowStatus::WaitingToPin { original: original.clone() });
    band.download_status = Some(BridgeReleaseDownloadStatus::Waiting { original });
    let mut library = library_showing(page());
    keep_on(Some(COMPUTER), &mut library);
    stocked(library, band, None)
}

/// Has the files of `page`'s release be on another device of the person's.
pub(crate) fn keep_elsewhere(page: &mut AlbumDetail) {
    let device = BridgeOtherDevice::Active { name: OTHER_DEVICE.into() };
    page.release.playability = BridgeReleasePlayability::OnOtherDevice { device };
}

/// `library` whose Storage sheet reads `band` over the release's files, with `sent` as how
/// far its upload has got.
fn stocked(
    mut library: FakeLibrary,
    band: BridgeReleaseStorageBand,
    sent: Option<BridgeTransfersFastValueChange>,
) -> FakeBridgeHost {
    library.storage = Some(Arc::new(move |storage| {
        storage.release_band = Some(band.clone());
        storage.release_files = Some(files());
        storage.transfers.upload_releases.extend(sent.clone());
    }));
    FakeBridgeHost::with_library(library)
}

/// A release resting in `state`, offering what the boards' rows offer.
pub fn resting(state: BridgeReleaseStorageState) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        storage_state: state,
        storage_actions: vec![
            BridgeReleaseStorageAction::Pin,
            BridgeReleaseStorageAction::MoveToThisDevice,
        ],
        change: None,
        transitioning: false,
        shows_transfer_lines: false,
        download_status: None,
        move_to_this_device_error: None,
        move_failure: None,
    }
}

/// The Storage boards' files, in the table's first order, by name.
fn files() -> Vec<BridgeFile> {
    let file = |name: &str, size, content_type: &str, kind| BridgeFile {
        id: name.into(),
        original_filename: name.into(),
        name: name.into(),
        folder: None,
        kind,
        file_size: size,
        content_type: content_type.into(),
        is_image: false,
        audio_format: None,
    };
    let track = |name: &str, size| {
        let kind = BridgeFileKind::Audio { format: "FLAC".into() };
        BridgeFile { audio_format: Some(cd_flac()), ..file(name, size, "audio/flac", kind) }
    };
    let cover_kind = BridgeFileKind::Image { format: "JPEG".into() };
    vec![
        track("01 Harbor Lights.flac", 34_100_000),
        track("02 The Long Way Home.flac", 38_900_000),
        track("03 Second Floor.flac", 28_200_000),
        BridgeFile { is_image: true, ..file("cover.jpg", 1_200_000, "image/jpeg", cover_kind) },
        file("Low Tide Hours.cue", 2_000, "application/x-cue", BridgeFileKind::CueSheet),
        file("Low Tide Hours.log", 6_000, "text/plain", BridgeFileKind::RipLog),
    ]
}
