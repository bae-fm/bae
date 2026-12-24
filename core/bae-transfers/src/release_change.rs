//! The change on its way for a release: its upload, pin or move to this
//! device.

use crate::{DownloadEntry, DownloadKind, PendingDownloadStep};
use bae_records::UploadStep;

/// The one change on its way for a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseChange {
    /// Files of it wait in this device's upload queue.
    Uploading { step: UploadStep },
    /// The download queue holds it, waiting or downloading.
    Downloading { kind: DownloadKind, step: PendingDownloadStep },
}

impl ReleaseChange {
    /// The change of a release whose upload is at `upload`, `None` when none of
    /// its files waits in the upload queue, and whose download queue entry is
    /// `download`: the upload, else the download while it has not failed.
    pub fn of_release(
        upload: Option<UploadStep>,
        download: Option<&DownloadEntry>,
    ) -> Option<Self> {
        if let Some(step) = upload {
            return Some(Self::Uploading { step });
        }
        let DownloadEntry { kind, step } = download?;
        Some(Self::Downloading { kind: *kind, step: step.pending()? })
    }
}

#[cfg(test)]
#[path = "release_change_tests.rs"]
mod tests;
