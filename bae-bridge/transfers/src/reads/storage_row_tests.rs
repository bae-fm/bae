//! What a Storage Manager row's storage state shows, from the place the
//! listing sorts it by and the download queue's entry for it.

use super::status_of;
use crate::types::{BridgeDownloadEntryStep, BridgeStorageRowStatus, BridgeUploadStep};
use bae_bridge_shared::{
    BridgeAwaitedOriginal, BridgeError, BridgeOriginalProblem, BridgeOtherDevice,
};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::UploadStep;
use bae_transfers::{AwaitedOriginal, DownloadEntry, DownloadKind, DownloadStep};
use bae_views::fragments::StoragePlace;

fn entry(kind: DownloadKind, step: DownloadStep) -> Option<DownloadEntry> {
    Some(DownloadEntry { kind, step })
}

fn queued(kind: DownloadKind) -> Option<DownloadEntry> {
    entry(kind, DownloadStep::Queued)
}

/// A failure with `detail` as its causes.
fn failure(detail: &str) -> UiError {
    UiError::diagnostic(UiErrorCategory::Internal, detail)
}

fn failed(kind: DownloadKind, error: &str) -> Option<DownloadEntry> {
    entry(kind, DownloadStep::Failed { error: failure(error) })
}

/// The download queue's place shows a pin or a move-to-this-device by its
/// entry, and a release at rest shows where its files are.
#[test]
fn a_running_entry_shows_by_what_it_does() {
    assert_eq!(
        status_of(
            StoragePlace::Pinning,
            None,
            entry(DownloadKind::Pin, DownloadStep::Running),
            None,
            None
        ),
        Ok(BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Running })
    );
    assert_eq!(
        status_of(
            StoragePlace::Pinning,
            None,
            entry(DownloadKind::MoveToThisDevice, DownloadStep::Running),
            None,
            None
        ),
        Ok(BridgeStorageRowStatus::MovingToThisDevice { step: BridgeDownloadEntryStep::Running })
    );
    assert_eq!(
        status_of(StoragePlace::OnOneDevice, None, None, None, None),
        Ok(BridgeStorageRowStatus::OnOneDevice)
    );
    assert_eq!(
        status_of(StoragePlace::InStorage, None, None, None, None),
        Ok(BridgeStorageRowStatus::InStorage)
    );
}

/// A release whose audio another device alone has shows that device at rest, and
/// a change under way in its place.
#[test]
fn a_release_on_another_device_names_it_at_rest() {
    let elsewhere = || Some(BridgeOtherDevice::Active { name: "Device B".to_string() });
    assert_eq!(
        status_of(StoragePlace::OnOneDevice, elsewhere(), None, None, None),
        Ok(BridgeStorageRowStatus::OnOtherDevice { device: elsewhere().unwrap() })
    );
    assert_eq!(
        status_of(
            StoragePlace::Uploading,
            elsewhere(),
            None,
            Some(UploadStep::WaitingForFile { file_name: "a.flac".to_string() }),
            None
        ),
        Ok(BridgeStorageRowStatus::Uploading {
            step: BridgeUploadStep::WaitingForFile { file_name: "a.flac".to_string() }
        })
    );
}

/// An entry waiting in the queue shows by what it does; a failed one shows
/// its error, by what it does.
#[test]
fn a_waiting_download_shows_by_what_it_does_and_a_failed_one_its_error() {
    let waiting = BridgeDownloadEntryStep::Queued;
    assert_eq!(
        status_of(StoragePlace::Pinning, None, queued(DownloadKind::Pin), None, None),
        Ok(BridgeStorageRowStatus::Pinning { step: waiting.clone() })
    );
    assert_eq!(
        status_of(StoragePlace::Pinning, None, queued(DownloadKind::MoveToThisDevice), None, None),
        Ok(BridgeStorageRowStatus::MovingToThisDevice { step: waiting })
    );
    assert_eq!(
        status_of(StoragePlace::Failed, None, failed(DownloadKind::Pin, "offline"), None, None),
        Ok(BridgeStorageRowStatus::DownloadFailed {
            error: BridgeError::from_core(failure("offline"))
        })
    );
    assert_eq!(
        status_of(
            StoragePlace::Failed,
            None,
            failed(DownloadKind::MoveToThisDevice, "disk full"),
            None,
            None
        ),
        Ok(BridgeStorageRowStatus::MoveToThisDeviceFailed {
            error: BridgeError::from_core(failure("disk full"))
        })
    );
}

#[test]
fn an_uploading_release_shows_the_step_of_its_upload() {
    let waiting = UploadStep::WaitingForFile { file_name: "a.flac".to_string() };
    assert_eq!(
        status_of(StoragePlace::Uploading, None, None, Some(waiting), None),
        Ok(BridgeStorageRowStatus::Uploading {
            step: BridgeUploadStep::WaitingForFile { file_name: "a.flac".to_string() }
        })
    );
}

/// A place that names a queue without the release in it is a row the listing
/// and the queue disagree on, not one to show.
#[test]
fn a_queue_place_without_the_release_in_the_queue_is_refused() {
    assert!(status_of(StoragePlace::Uploading, None, None, None, None).is_err());
    assert!(status_of(StoragePlace::Pinning, None, None, None, None).is_err());
    assert!(status_of(StoragePlace::Failed, None, None, None, None).is_err());
    assert!(status_of(StoragePlace::Failed, None, queued(DownloadKind::Pin), None, None).is_err());
    assert!(
        status_of(StoragePlace::Pinning, None, failed(DownloadKind::Pin, "x"), None, None).is_err()
    );
    assert_eq!(StoragePlace::of_storage_order(6), None, "no place has the order 6");
}

/// A failed move shows the file whose original changed; when a download
/// failed too, the row shows the failed download.
#[test]
fn a_failed_move_names_the_file_that_changed() {
    assert_eq!(
        status_of(StoragePlace::Failed, None, None, None, Some("a.flac".to_string())),
        Ok(BridgeStorageRowStatus::MoveFailed { file_name: "a.flac".to_string() })
    );
    assert_eq!(
        status_of(
            StoragePlace::Failed,
            None,
            failed(DownloadKind::Pin, "offline"),
            None,
            Some("a.flac".to_string())
        ),
        Ok(BridgeStorageRowStatus::DownloadFailed {
            error: BridgeError::from_core(failure("offline"))
        })
    );
}

/// A pin that waits for an original says what is wrong with it and where.
#[test]
fn a_pin_that_waits_for_an_original_says_why() {
    let original = AwaitedOriginal {
        file_name: "a.flac".to_string(),
        problem: coven::OriginalProblem::Missing,
        computer: "Device B".to_string(),
    };
    let waiting = entry(DownloadKind::Pin, DownloadStep::Waiting(original));
    assert_eq!(
        status_of(StoragePlace::Pinning, None, waiting, None, None),
        Ok(BridgeStorageRowStatus::WaitingToPin {
            original: BridgeAwaitedOriginal {
                file_name: "a.flac".to_string(),
                problem: BridgeOriginalProblem::Missing,
                computer: "Device B".to_string(),
            }
        })
    );
}
