//! The storage rows, list requests, selections and refusals that the transfer, storage and setup
//! tests share.

use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeHeldStorageSelection, BridgeReleaseStorageAction,
    BridgeSortDirection, BridgeStorageFailure, BridgeStorageFilter, BridgeStorageRow,
    BridgeStorageRowStatus, BridgeStorageSelection, BridgeStorageSoleRelease, BridgeStorageSort,
    BridgeStorageSortField,
};
use bae_gpui_bae_kit_services::StorageListRequest;
use bae_gpui_fake_core::fake_storage_row;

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

pub fn storage_refusal(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}
