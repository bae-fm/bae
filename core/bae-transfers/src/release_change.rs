//! The change on its way for a release: its upload, pin or move to this
//! device.

use crate::{AwaitedOriginal, DownloadEntry, DownloadStep, PendingDownloadStep};
use bae_records::UploadStep;
use coven::DownloadKind;

/// The one change on its way for a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseChange {
    /// Files of it wait in this device's upload queue.
    Uploading { step: UploadStep },
    /// The download queue holds it, queued or downloading.
    Downloading { kind: DownloadKind, step: PendingDownloadStep },
    /// The download queue holds a pin of it that waits for an original.
    WaitingToPin { original: AwaitedOriginal },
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
        let step = match step {
            DownloadStep::Queued => PendingDownloadStep::Queued,
            DownloadStep::Running => PendingDownloadStep::Running,
            DownloadStep::Waiting(original) => {
                return Some(Self::WaitingToPin { original: original.clone() });
            }
            DownloadStep::Failed { .. } => return None,
        };
        Some(Self::Downloading { kind: *kind, step })
    }
}

#[cfg(test)]
#[path = "release_change_tests.rs"]
mod tests;
