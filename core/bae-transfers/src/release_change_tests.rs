use super::*;
use crate::DownloadStep;

fn pin(step: DownloadStep) -> DownloadEntry {
    DownloadEntry { kind: DownloadKind::Pin, step }
}

#[test]
fn a_release_with_files_to_upload_is_uploading() {
    assert_eq!(
        ReleaseChange::of_release(Some(UploadStep::Sending), Some(&pin(DownloadStep::Running))),
        Some(ReleaseChange::Uploading { step: UploadStep::Sending })
    );
}

#[test]
fn a_waiting_or_running_download_is_on_its_way() {
    let entry = DownloadEntry { kind: DownloadKind::MoveToThisDevice, step: DownloadStep::Queued };
    assert_eq!(
        ReleaseChange::of_release(None, Some(&entry)),
        Some(ReleaseChange::Downloading {
            kind: DownloadKind::MoveToThisDevice,
            step: PendingDownloadStep::Queued
        })
    );
    assert_eq!(
        ReleaseChange::of_release(None, Some(&pin(DownloadStep::Running))),
        Some(ReleaseChange::Downloading {
            kind: DownloadKind::Pin,
            step: PendingDownloadStep::Running
        })
    );
}

#[test]
fn a_failed_download_and_a_release_at_rest_have_no_change_on_its_way() {
    let failed = pin(DownloadStep::Failed {
        error: bae_diagnostics::UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::Internal,
            "offline",
        ),
    });
    assert_eq!(ReleaseChange::of_release(None, Some(&failed)), None);
    assert_eq!(ReleaseChange::of_release(None, None), None);
}
