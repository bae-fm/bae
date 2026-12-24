//! What of a release waits in this device's upload queue, resolved from its raw
//! counts.

/// A release's files in this device's upload queue: how many wait and how
/// many are being sent now, and its summary of those and of its stored
/// files. How far and how fast the files being sent go is the release's
/// transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseUpload {
    pub progress: bae_records::UploadProgress,
    /// How many of the release's files are uploading, queued and stored,
    /// each left out at zero.
    pub summary: Vec<bae_transfers::TransferCount>,
    /// Whether its files are being sent, wait their turn, or wait for a
    /// missing original.
    pub step: bae_records::UploadStep,
}

impl ReleaseUpload {
    /// The upload `raw` counts, with the summary its row shows.
    pub fn from_raw(raw: bae_records::DbReleaseUpload) -> Self {
        let progress = bae_records::UploadProgress::of_release(&raw);
        let step = bae_records::UploadStep::of_release(&raw);
        use bae_transfers::TransferStage;
        Self {
            summary: bae_transfers::transfer_summary([
                ("core.queue.uploading", progress.uploading, TransferStage::Moving),
                ("core.queue.queued_to_upload", progress.queued, TransferStage::Waiting),
                ("core.queue.stored", raw.stored, TransferStage::Done),
            ]),
            progress,
            step,
        }
    }
}
