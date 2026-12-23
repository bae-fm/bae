//! Resolved release types (`ReleaseSummary`, `ReleaseUpload`) and the pure
//! projections that produce them from raw DB aggregates.

use super::*;
use crate::DbReleaseSummary;

/// The slim projection a list view (Storage Manager, release pickers) renders one
/// row from. Every field is pre-computed; nothing downstream derives anything.
///
/// Invariant: `album_id` names an album that exists — enforced by the
/// `releases.album_id` FK and by `delete_release`, which removes the album when its
/// last release goes.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseSummary {
    pub id: String,
    pub album_id: String,
    /// What the release is made of, each carrier with its count; empty if
    /// unknown.
    pub media: Vec<bae_types::pressing::MediaCount>,
    /// Where its files are, and whether this device keeps them offline.
    pub storage_state: ReleaseStorageState,
    /// The transitions available right now, decided in SQL from
    /// `storage_state`, whether this device holds the originals an upload reads,
    /// and whether the library syncs; empty without it, and while
    /// the release is `transitioning`. The UI renders these and never
    /// re-derives availability.
    pub storage_actions: Vec<ReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<ReleaseUpload>,
    /// Whether a transition is under way: files waiting to upload, or a
    /// transfer running. It offers only cancelling; another storage action
    /// would race it.
    pub transitioning: bool,
    pub file_count: i64,
    pub total_size: u64,
    /// This release's *own* cover, or `None` when it has no cover row. Keyed on the
    /// release id, so two releases of one album each resolve to their own art rather
    /// than to the album's primary cover.
    pub cover: Option<ImageRef>,
}

impl ReleaseSummary {
    /// Builds a release summary from its raw row.
    pub fn from_raw(raw: DbReleaseSummary, cover: Option<ImageRef>) -> ReleaseSummary {
        let storage_state = storage_state(raw.remote, raw.pinned);
        let upload = raw.upload.map(ReleaseUpload::from_raw);
        ReleaseSummary {
            id: raw.id,
            album_id: raw.album_id,
            media: raw.media,
            storage_state,
            storage_actions: raw.actions.offered.list(),
            upload,
            transitioning: raw.actions.transitioning,
            file_count: raw.file_count,
            total_size: raw.total_size,
            cover,
        }
    }
}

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
