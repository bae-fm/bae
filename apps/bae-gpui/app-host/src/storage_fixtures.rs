//! The storage rows, list requests, selections, refusals, bands and files that the transfer,
//! storage, album page and setup tests share.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAwaitedOriginal, BridgeError, BridgeErrorCategory, BridgeFile, BridgeFileKind,
    BridgeHeldStorageSelection, BridgeOriginalProblem, BridgeReleaseFileColumn,
    BridgeReleaseFileOrder, BridgeReleaseFilesRequest, BridgeReleaseStorageAction,
    BridgeReleaseStorageBand, BridgeReleaseStorageState, BridgeSortDirection, BridgeStorageFailure,
    BridgeStorageFilter, BridgeStorageRow, BridgeStorageRowStatus, BridgeStorageSelection,
    BridgeStorageSoleRelease, BridgeStorageSort, BridgeStorageSortField,
};
use bae_gpui_bae_kit_services::StorageListRequest;
use bae_gpui_fake_core::{fake_storage_row, Ranges};

pub fn request(filter: BridgeStorageFilter) -> StorageListRequest {
    StorageListRequest {
        filter,
        sort: BridgeStorageSort {
            field: BridgeStorageSortField::AlbumTitle,
            direction: BridgeSortDirection::Ascending,
        },
        search: String::new(),
    }
}

pub fn selection(asked: &[&str], held: &[&str]) -> BridgeStorageSelection {
    let held = (!held.is_empty()).then(|| BridgeHeldStorageSelection {
        release_ids: held.iter().map(|id| (*id).into()).collect(),
        release_count: held.len().try_into().unwrap(),
        sole: (held.len() == 1).then(|| BridgeStorageSoleRelease {
            release_id: held[0].into(),
            album_title: "Album".into(),
        }),
        actions: vec![BridgeReleaseStorageAction::Upload],
        cancel_only: false,
    });
    BridgeStorageSelection { asked: asked.iter().map(|id| (*id).into()).collect(), held }
}

pub fn storage_row(id: &str) -> BridgeStorageRow {
    let mut row = fake_storage_row(id, "Album", "Artist", BridgeStorageRowStatus::OnOneDevice);
    row.release.storage_actions = vec![BridgeReleaseStorageAction::Upload];
    row
}

/// The original that a pin waits for, missing on the computer that keeps the library.
pub fn missing_original() -> BridgeAwaitedOriginal {
    BridgeAwaitedOriginal {
        file_name: "01 Harbor Lights.flac".into(),
        problem: BridgeOriginalProblem::Missing,
        computer: "Studio Mac".into(),
    }
}

/// Core's answer to a range over a list of `rows`: the releases from one end to the other, in
/// the list's order.
pub fn ranges_over(rows: Vec<BridgeStorageRow>) -> Ranges {
    Arc::new(move |from, to| {
        let at = |id: &str| {
            let position = rows.iter().position(|row| row.release.id == id);
            position.expect("a range's ends are in the list")
        };
        let (from, to) = (at(from), at(to));
        let range = &rows[from.min(to)..=from.max(to)];
        range.iter().map(|row| row.release.id.clone()).collect()
    })
}

pub fn storage_refusal(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}

/// The files' read of `release`, as its Storage sheet first asks for it.
pub fn first_files_request(release: &str) -> BridgeReleaseFilesRequest {
    let order = BridgeReleaseFileOrder { column: BridgeReleaseFileColumn::Name, descending: false };
    BridgeReleaseFilesRequest { release_id: release.into(), order }
}

/// A band of a release resting in `state`, which offers `actions`.
pub fn release_band(
    state: BridgeReleaseStorageState,
    actions: &[BridgeReleaseStorageAction],
) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        storage_state: state,
        storage_actions: actions.to_vec(),
        change: None,
        transitioning: false,
        shows_transfer_lines: false,
        download_status: None,
        move_to_this_device_error: None,
        move_failure: None,
    }
}

/// A file named `name`, whose id is its name.
pub fn release_file(name: &str) -> BridgeFile {
    BridgeFile {
        id: name.to_owned(),
        original_filename: name.to_owned(),
        name: name.to_owned(),
        folder: None,
        kind: BridgeFileKind::Other,
        file_size: 2_000,
        content_type: "text/plain".to_owned(),
        is_image: false,
        audio_format: None,
    }
}
