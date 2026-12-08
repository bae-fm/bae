use super::*;
use bae_diagnostics::UiErrorCategory as C;

fn bug() -> coven::task::Bug {
    coven::task::Bug::new("read a cover", "a range past the file's end")
}

/// A panic in coven's read of a file is a bug, never a reason the person
/// can act on.
#[test]
fn a_bug_in_a_file_read_shows_as_internal() {
    let error = TransferError::file_read("read a cover", coven::FileReadError::Bug(bug()));
    assert_eq!(error.category(), C::Internal, "{error}");
}

/// A panic in coven's move of a release to this device is a bug too.
#[test]
fn a_bug_in_a_move_to_this_device_shows_as_internal() {
    let error = TransferError::MoveToThisDevice(Box::new(coven::DeviceOnlyError::Bug(bug())));
    assert_eq!(error.category(), C::Internal, "{error}");
}

/// A release the library no longer holds is refused under the line of the
/// work that asked for it: an export's.
#[test]
fn a_missing_release_of_an_export_shows_as_an_export() {
    let error = TransferError::release_missing("gone", TransferWork::Export);
    assert_eq!(error.category(), C::Export);
}

/// A save's missing release shows under the save's line.
#[test]
fn a_missing_release_of_a_save_shows_as_a_save() {
    let error = TransferError::release_missing("gone", TransferWork::Save);
    assert_eq!(error.category(), C::Save);
}

/// A transfer has no line of its own, so its missing release shows the
/// internal one.
#[test]
fn a_missing_release_of_a_transfer_shows_as_internal() {
    let error = TransferError::release_missing("gone", TransferWork::Transfer);
    assert_eq!(error.category(), C::Internal);
}
