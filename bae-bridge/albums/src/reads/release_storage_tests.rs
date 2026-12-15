use super::*;
use bae_records::ReleaseStorageState::*;
use BridgeReleaseDownloadStatus as Status;
use ReleaseStorageAction::*;

const PINNED: bae_records::ReleaseStorageState = InStorage { pinned: true };
const NOT_PINNED: bae_records::ReleaseStorageState = InStorage { pinned: false };

fn entry(kind: DownloadKind, step: DownloadStep) -> DownloadEntry {
    DownloadEntry { kind, step }
}

/// A pin's entry in the queue decides the control, whatever the release's
/// pin state reads.
macro_rules! a_pin_entry_decides_the_control {
    ($($name:ident: $state:expr, $step:expr => $expected:expr;)*) => {$(
        #[test]
        fn $name() {
            let phase = entry(DownloadKind::Pin, $step);
            assert_eq!(
                release_download_status($state, &[Unpin, MoveToThisDevice], Some(&phase)),
                Some($expected)
            );
        }
    )*};
}

a_pin_entry_decides_the_control! {
    a_waiting_pin_decides_the_control_unpinned: NOT_PINNED, DownloadStep::Queued => Status::Queued;
    a_waiting_pin_decides_the_control_pinned: PINNED, DownloadStep::Queued => Status::Queued;
    a_running_pin_decides_the_control_unpinned: NOT_PINNED, DownloadStep::Running => Status::Downloading;
    a_running_pin_decides_the_control_pinned: PINNED, DownloadStep::Running => Status::Downloading;
    a_failed_pin_decides_the_control_unpinned: NOT_PINNED,
        DownloadStep::Failed { error: "read failed".to_string() }
        => Status::Failed { error: "read failed".to_string() };
    a_failed_pin_decides_the_control_pinned: PINNED,
        DownloadStep::Failed { error: "read failed".to_string() }
        => Status::Failed { error: "read failed".to_string() };
}

/// A move-to-this-device's entry is not the download control's to show; its own
/// status says where the release stands in being moved to this device.
macro_rules! a_move_to_this_device_entry_is_its_own_status {
    ($($name:ident: $step:expr => $status:expr;)*) => {$(
        #[test]
        fn $name() {
            let moving = entry(DownloadKind::MoveToThisDevice, $step);
            assert_eq!(
                release_download_status(NOT_PINNED, &[Pin, MoveToThisDevice], Some(&moving)),
                None
            );
            assert_eq!(release_move_to_this_device_status(Some(&moving)), Some($status));
        }
    )*};
}

a_move_to_this_device_entry_is_its_own_status! {
    a_waiting_move_is_its_own_status: DownloadStep::Queued => BridgeMoveToThisDeviceStatus::Queued;
    a_running_move_is_its_own_status: DownloadStep::Running => BridgeMoveToThisDeviceStatus::Making;
    a_failed_move_is_its_own_status: DownloadStep::Failed { error: "disk full".to_string() }
        => BridgeMoveToThisDeviceStatus::Failed { error: "disk full".to_string() };
}

#[test]
fn a_pin_entry_is_no_move_to_this_device_status() {
    let pin = entry(DownloadKind::Pin, DownloadStep::Running);
    assert_eq!(release_move_to_this_device_status(Some(&pin)), None);
}

#[test]
fn no_entry_is_no_move_to_this_device_status() {
    assert_eq!(release_move_to_this_device_status(None), None);
}

/// Pinned with nothing in flight is the settled offline state.
#[test]
fn pinned_with_an_empty_queue_is_downloaded() {
    assert_eq!(
        release_download_status(PINNED, &[Unpin, MoveToThisDevice], None),
        Some(Status::Downloaded),
    );
}

/// Available is exactly "core offers Pin" — never re-derived from the state.
#[test]
fn unpinned_with_pin_offered_is_available() {
    assert_eq!(
        release_download_status(NOT_PINNED, &[Pin, MoveToThisDevice], None),
        Some(Status::Available),
    );
}

/// No Pin on offer means there is nothing to show: no storage, or the
/// release's audio is on one device.
#[test]
fn no_pin_on_offer_means_no_control() {
    assert_eq!(release_download_status(NOT_PINNED, &[], None), None);
    assert_eq!(release_download_status(OnOneDevice, &[Upload], None), None);
}

/// A phone's transfer lines show while files upload or a pin waits, runs
/// or has failed, and not otherwise.
macro_rules! transfer_lines {
    ($($name:ident: $uploading:expr, $status:expr => $shows:expr;)*) => {$(
        #[test]
        fn $name() {
            let status: Option<Status> = $status;
            assert_eq!(transfer_lines_show($uploading, status.as_ref()), $shows);
        }
    )*};
}

transfer_lines! {
    the_transfer_lines_show_while_files_upload: true, None => true;
    the_transfer_lines_show_while_a_pin_waits: false, Some(Status::Queued) => true;
    the_transfer_lines_show_while_a_pin_runs: false, Some(Status::Downloading) => true;
    the_transfer_lines_show_when_a_pin_failed: false, Some(Status::Failed { error: "no".to_string() }) => true;
    the_transfer_lines_hide_with_nothing_to_show: false, None => false;
    the_transfer_lines_hide_for_an_available_pin: false, Some(Status::Available) => false;
    the_transfer_lines_hide_for_a_downloaded_release: false, Some(Status::Downloaded) => false;
}
