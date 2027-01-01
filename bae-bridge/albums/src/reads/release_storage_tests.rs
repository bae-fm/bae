use super::*;
use bae_bridge_shared::{
    BridgeAwaitedOriginal, BridgeFormerDeviceState, BridgeOriginalProblem, BridgeOtherDevice,
    BridgeUnavailableOriginals,
};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::ReleaseStorageState::*;
use bae_store::{FormerDeviceState, OtherDevice};
use BridgeReleaseDownloadStatus as Status;
use ReleaseStorageAction::*;

const PINNED: bae_records::ReleaseStorageState = InStorage { pinned: true };
const NOT_PINNED: bae_records::ReleaseStorageState = InStorage { pinned: false };

fn entry(kind: DownloadKind, step: DownloadStep) -> DownloadEntry {
    DownloadEntry { kind, step }
}

/// A failure with `detail` as its causes.
fn failure(detail: &str) -> UiError {
    UiError::diagnostic(UiErrorCategory::Internal, detail)
}

/// That failure as the bridge carries it.
fn told(detail: &str) -> BridgeError {
    BridgeError::from_core(failure(detail))
}

/// A pin's step while it waits for an original on `Device B`.
fn waiting_for_an_original() -> DownloadStep {
    DownloadStep::Waiting(bae_transfers::AwaitedOriginal {
        file_name: "track.flac".to_string(),
        problem: coven::OriginalProblem::Changed,
        computer: "Device B".to_string(),
    })
}

/// That wait as the album page's control shows it.
fn shown_wait() -> Status {
    Status::Waiting {
        original: BridgeAwaitedOriginal {
            file_name: "track.flac".to_string(),
            problem: BridgeOriginalProblem::Changed,
            computer: "Device B".to_string(),
        },
    }
}

/// The computer that keeps the library says that a release is on it, with what
/// is wrong with an original.
#[test]
fn the_state_on_the_keeping_computer_says_what_is_wrong() {
    let state = |unavailable| BridgeReleaseStorageState::from_core(OnThisComputer { unavailable });
    assert_eq!(state(None), BridgeReleaseStorageState::OnThisComputer { unavailable: None });
    let missing = bae_records::UnavailableOriginals {
        problem: coven::OriginalProblem::Missing,
        file_name: "track.flac".to_string(),
        files: 2,
    };
    let shown = BridgeUnavailableOriginals {
        problem: BridgeOriginalProblem::Missing,
        file_name: "track.flac".to_string(),
        files: 2,
    };
    assert_eq!(
        state(Some(missing)),
        BridgeReleaseStorageState::OnThisComputer { unavailable: Some(shown) }
    );
}

/// The state of a release whose audio is on another device names that device
/// and says when it was removed or replaced.
macro_rules! the_state_names_the_other_device {
    ($($name:ident: $device:expr => $shown:expr;)*) => {$(
        #[test]
        fn $name() {
            assert_eq!(
                BridgeReleaseStorageState::from_core(OnOtherDevice($device)),
                BridgeReleaseStorageState::OnOtherDevice { device: $shown }
            );
        }
    )*};
}

the_state_names_the_other_device! {
    the_state_names_an_active_device:
        OtherDevice::Active { name: "Device Name".to_string() }
        => BridgeOtherDevice::Active { name: "Device Name".to_string() };
    the_state_names_a_removed_device:
        OtherDevice::Former { name: "Device Name".to_string(), state: FormerDeviceState::Removed }
        => BridgeOtherDevice::Former {
            name: "Device Name".to_string(),
            state: BridgeFormerDeviceState::Removed,
        };
    the_state_names_a_replaced_device:
        OtherDevice::Former { name: "Device Name".to_string(), state: FormerDeviceState::Replaced }
        => BridgeOtherDevice::Former {
            name: "Device Name".to_string(),
            state: BridgeFormerDeviceState::Replaced,
        };
}

/// The band of a release whose audio only another device holds names that
/// device. One whose picture alone is on another device is on one device.
#[test]
fn the_band_names_the_other_device_that_has_the_audio() {
    use bae_records::test_fixtures::{library::RecordsFixture, library_rows, storage_listing};
    use bae_util::content_type::ContentType::{Flac, Jpeg};
    use storage_listing::{ALBUM_A, RELEASE_EARLY, RELEASE_LATE};
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let dir = bae_util::test_files::TestFolder::new();
        let (a, b) = (devices.a(), devices.b());
        RecordsFixture::new()
            .album(ALBUM_A, "Album Title", None, &[])
            .release(ALBUM_A, RELEASE_EARLY)
            .release(ALBUM_A, RELEASE_LATE)
            .write(&bae_records::test_fixtures::test_records(b))
            .await;
        storage_listing::import_file(b, &dir, RELEASE_EARLY, "track.flac", Flac).await;
        storage_listing::import_file(b, &dir, RELEASE_LATE, "front.jpg", Jpeg).await;
        devices.converge_rows(library_rows::every_release).await;
        devices.converge_rows(library_rows::every_release_file).await;
        devices.converge_rows(library_rows::every_coven_file_id).await;
        let state = async |release| {
            find_release_storage_band(a, release).await.unwrap().expect("the release").storage_state
        };

        let device = BridgeOtherDevice::Active { name: "Device B".to_string() };
        assert_eq!(state(RELEASE_EARLY).await, BridgeReleaseStorageState::OnOtherDevice { device });
        assert_eq!(state(RELEASE_LATE).await, BridgeReleaseStorageState::OnOneDevice);
    });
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
    a_pin_that_waits_for_an_original_decides_the_control: NOT_PINNED,
        waiting_for_an_original() => shown_wait();
    a_failed_pin_decides_the_control_unpinned: NOT_PINNED,
        DownloadStep::Failed { error: failure("read failed") }
        => Status::Failed { error: told("read failed") };
    a_failed_pin_decides_the_control_pinned: PINNED,
        DownloadStep::Failed { error: failure("read failed") }
        => Status::Failed { error: told("read failed") };
}

/// A move-to-this-device's entry is not the download control's to show, and the
/// band carries its error only once it has failed.
macro_rules! a_move_to_this_device_entry {
    ($($name:ident: $step:expr => $error:expr;)*) => {$(
        #[test]
        fn $name() {
            let moving = entry(DownloadKind::MoveToThisDevice, $step);
            assert_eq!(
                release_download_status(NOT_PINNED, &[Pin, MoveToThisDevice], Some(&moving)),
                None
            );
            assert_eq!(failed_move_error(Some(&moving)), $error);
        }
    )*};
}

a_move_to_this_device_entry! {
    a_waiting_move_has_no_error: DownloadStep::Queued => None;
    a_running_move_has_no_error: DownloadStep::Running => None;
    a_failed_move_carries_its_error: DownloadStep::Failed { error: failure("disk full") }
        => Some(told("disk full"));
}

#[test]
fn a_failed_pin_is_no_failed_move() {
    let pin = entry(DownloadKind::Pin, DownloadStep::Failed { error: failure("disk full") });
    assert_eq!(failed_move_error(Some(&pin)), None);
}

#[test]
fn no_entry_is_no_failed_move() {
    assert_eq!(failed_move_error(None), None);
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
    the_transfer_lines_show_while_a_pin_waits_for_an_original: false, Some(shown_wait()) => true;
    the_transfer_lines_show_when_a_pin_failed: false, Some(Status::Failed { error: told("no") }) => true;
    the_transfer_lines_hide_with_nothing_to_show: false, None => false;
    the_transfer_lines_hide_for_an_available_pin: false, Some(Status::Available) => false;
    the_transfer_lines_hide_for_a_downloaded_release: false, Some(Status::Downloaded) => false;
}
