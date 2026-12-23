use super::*;

/// A release whose queued files all wait reads Queued; one with a file being
/// sent reads Uploading.
#[test]
fn a_release_upload_is_queued_until_a_file_is_sent() {
    let waiting = UploadProgress::of_release(&crate::DbReleaseUpload {
        waiting: 3,
        sending: 0,
        stored: 2,
        missing: None,
    });
    assert_eq!(waiting, UploadProgress { queued: 3, uploading: 0 });
    assert_eq!(waiting.activity(), UploadActivity::Queued);

    let sending = UploadProgress::of_release(&crate::DbReleaseUpload {
        waiting: 2,
        sending: 1,
        stored: 2,
        missing: None,
    });
    assert_eq!(sending, UploadProgress { queued: 2, uploading: 1 });
    assert_eq!(sending.activity(), UploadActivity::Uploading);
}

fn upload(waiting: u32, sending: u32, missing: Option<&str>) -> crate::DbReleaseUpload {
    crate::DbReleaseUpload { waiting, sending, stored: 2, missing: missing.map(str::to_owned) }
}

#[test]
fn an_upload_with_a_missing_original_waits_for_that_file() {
    assert_eq!(
        UploadStep::of_release(&upload(3, 0, Some("a.flac"))),
        UploadStep::WaitingForFile { file_name: "a.flac".to_string() }
    );
}

#[test]
fn an_upload_with_a_file_being_sent_is_sending() {
    assert_eq!(UploadStep::of_release(&upload(2, 1, None)), UploadStep::Sending);
}

#[test]
fn an_upload_whose_files_all_wait_is_queued() {
    assert_eq!(UploadStep::of_release(&upload(3, 0, None)), UploadStep::Queued);
}
