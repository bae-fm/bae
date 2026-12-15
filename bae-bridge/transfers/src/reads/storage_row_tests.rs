//! What a Storage Manager row's storage state shows, from the place the
//! listing sorts it by and the download queue's entry for it.

use super::status_of;
use crate::types::{BridgeDownloadEntryStep, BridgeStorageRowStatus};
use bae_transfers::{DownloadEntry, DownloadKind, DownloadStep};
use bae_views::fragments::StoragePlace;

fn entry(kind: DownloadKind, step: DownloadStep) -> Option<DownloadEntry> {
    Some(DownloadEntry { kind, step })
}

fn queued(kind: DownloadKind) -> Option<DownloadEntry> {
    entry(kind, DownloadStep::Queued)
}

fn failed(kind: DownloadKind, error: &str) -> Option<DownloadEntry> {
    entry(kind, DownloadStep::Failed { error: error.to_string() })
}

/// The queues' places show a pin or a move-to-this-device by its entry, and a
/// release at rest shows where its files are.
#[test]
fn a_running_entry_shows_by_what_it_does() {
    assert_eq!(
        status_of(StoragePlace::Pinning, entry(DownloadKind::Pin, DownloadStep::Running), None),
        Ok(BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Running })
    );
    assert_eq!(
        status_of(
            StoragePlace::Pinning,
            entry(DownloadKind::MoveToThisDevice, DownloadStep::Running),
            None
        ),
        Ok(BridgeStorageRowStatus::MovingToThisDevice { step: BridgeDownloadEntryStep::Running })
    );
    assert_eq!(
        status_of(StoragePlace::Uploading, None, None),
        Ok(BridgeStorageRowStatus::Uploading)
    );
    assert_eq!(
        status_of(StoragePlace::OnOneDevice, None, None),
        Ok(BridgeStorageRowStatus::OnOneDevice)
    );
    assert_eq!(
        status_of(StoragePlace::InStorage, None, None),
        Ok(BridgeStorageRowStatus::InStorage)
    );
}

/// An entry waiting in the queue shows by what it does; a failed one shows
/// its error, by what it does.
#[test]
fn a_waiting_download_shows_by_what_it_does_and_a_failed_one_its_error() {
    let waiting = BridgeDownloadEntryStep::Queued;
    assert_eq!(
        status_of(StoragePlace::Pinning, queued(DownloadKind::Pin), None),
        Ok(BridgeStorageRowStatus::Pinning { step: waiting.clone() })
    );
    assert_eq!(
        status_of(StoragePlace::Pinning, queued(DownloadKind::MoveToThisDevice), None),
        Ok(BridgeStorageRowStatus::MovingToThisDevice { step: waiting })
    );
    assert_eq!(
        status_of(StoragePlace::Failed, failed(DownloadKind::Pin, "offline"), None),
        Ok(BridgeStorageRowStatus::DownloadFailed { error: "offline".to_string() })
    );
    assert_eq!(
        status_of(StoragePlace::Failed, failed(DownloadKind::MoveToThisDevice, "disk full"), None),
        Ok(BridgeStorageRowStatus::MoveToThisDeviceFailed { error: "disk full".to_string() })
    );
}

/// A place that names the download queue without its entry is a row the
/// listing and the queue disagree on, not one to show.
#[test]
fn a_download_place_without_its_entry_is_refused() {
    assert!(status_of(StoragePlace::Pinning, None, None).is_err());
    assert!(status_of(StoragePlace::Failed, None, None).is_err());
    assert!(status_of(StoragePlace::Failed, queued(DownloadKind::Pin), None).is_err());
    assert!(status_of(StoragePlace::Pinning, failed(DownloadKind::Pin, "x"), None).is_err());
    assert_eq!(StoragePlace::of_storage_order(6), None, "no place has the order 6");
}

/// A failed move shows the file whose original changed; when a download
/// failed too, the row shows the failed download.
#[test]
fn a_failed_move_names_the_file_that_changed() {
    assert_eq!(
        status_of(StoragePlace::Failed, None, Some("a.flac".to_string())),
        Ok(BridgeStorageRowStatus::MoveFailed { file_name: "a.flac".to_string() })
    );
    assert_eq!(
        status_of(
            StoragePlace::Failed,
            failed(DownloadKind::Pin, "offline"),
            Some("a.flac".to_string())
        ),
        Ok(BridgeStorageRowStatus::DownloadFailed { error: "offline".to_string() })
    );
}
