//! What a release's rows in this device's upload queue say of its files.

/// How many of a release's queued files only wait and how many are being
/// sent. A release has an upload only while at least one of its files is
/// queued, so the two never are both zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadProgress {
    pub queued: u32,
    pub uploading: u32,
}

/// Whether any of a release's files are being sent, or only waiting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadActivity {
    Uploading,
    Queued,
}

impl UploadProgress {
    /// A release's files in this device's upload queue as one read found
    /// them: those only waiting, and those this process is sending now. The
    /// read holds at least one queued file
    /// ([`ReleaseStorage::upload`](crate::release_storage::ReleaseStorage::upload)).
    pub fn of_release(raw: &crate::DbReleaseUpload) -> Self {
        Self { queued: raw.waiting, uploading: raw.sending }
    }

    /// Uploading while any of the files is being sent, queued while they all
    /// wait.
    pub fn activity(&self) -> UploadActivity {
        if self.uploading > 0 {
            UploadActivity::Uploading
        } else {
            UploadActivity::Queued
        }
    }
}

/// The step a release's upload is at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadStep {
    /// None of its files is being sent, and the original of this one is
    /// missing: its move waits for the person to restore it.
    WaitingForFile { file_name: String },
    /// Its files are being sent.
    Sending,
    /// Its files wait their turn.
    Queued,
}

impl UploadStep {
    /// The step of the upload one read found as `raw`, which names a missing
    /// original only while none of the files is being sent.
    pub fn of_release(raw: &crate::DbReleaseUpload) -> Self {
        match &raw.missing {
            Some(file_name) => Self::WaitingForFile { file_name: file_name.clone() },
            None => match UploadProgress::of_release(raw).activity() {
                UploadActivity::Uploading => Self::Sending,
                UploadActivity::Queued => Self::Queued,
            },
        }
    }
}

#[cfg(test)]
#[path = "upload_progress_tests.rs"]
mod tests;
