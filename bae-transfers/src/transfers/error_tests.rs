use super::*;
use bae_diagnostics::UiErrorCategory as C;

fn bug() -> coven::task::Bug {
    coven::task::Bug::new("read a cover", "a range past the file's end")
}

/// A panic in coven's file work is a bug, never a reason the person can act
/// on, whichever transfer met it.
#[test]
fn a_bug_in_coven_file_work_shows_as_internal() {
    let cases = [
        TransferError::file_read("read a cover", coven::FileReadError::Bug(bug())),
        TransferError::MoveToThisDevice(Box::new(coven::DeviceOnlyError::Bug(bug()))),
    ];
    for error in cases {
        assert_eq!(error.category(), C::Internal, "{error}");
    }
}

/// A release the library no longer holds is refused under the line of the
/// work that asked for it.
#[test]
fn a_missing_release_shows_under_the_work_that_asked() {
    for (work, expected) in [
        (TransferWork::Export, C::Export),
        (TransferWork::Save, C::Save),
        (TransferWork::Transfer, C::Internal),
    ] {
        assert_eq!(TransferError::release_missing("gone", work).category(), expected);
    }
}
