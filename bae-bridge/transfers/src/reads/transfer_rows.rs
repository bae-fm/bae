//! An entry of the download queue, as the Downloads list and the Storage
//! Manager's inspector show one.

use crate::types::{BridgeDownloadState, BridgeQueuedRelease};
use bae_records::records::fragments::{AlbumTitle, ReleaseAlbum};
use bae_store::DbError;
use bae_transfers::download_entry::StoredDownloadStep;
use bae_transfers::queued_releases::rows;
use bae_transfers::DownloadStep;

// Each entry of the download queue: the release, how much of it there is, what
// the download does, the release's album title while the library holds it, and
// where the entry stands. `queued_place` is its place in the order queued.
coven::fragment!(
    ShownDownload {
        queued_place: sql,
        release_id: String,
        file_count: u64,
        total_size: u64,
        created_at: i64,
        download_kind: bae_transfers::DownloadKind,
        entry_state: String,
        entry_category: Option<String>,
        entry_error: Option<String>,
        awaited_problem: Option<String>,
        awaited_file: Option<String>,
        storage_location: Option<coven::StorageConfig>,
    }
    record BridgeDownloadOp {
        release_id,
        kind: crate::types::BridgeDownloadKind =
            crate::types::BridgeDownloadKind::from_core(download_kind),
        file_count,
        total_size,
        release: Option<crate::types::BridgeQueuedRelease> =
            crate::reads::transfer_rows::release(release_id, held, album)?,
        created_at,
        state: crate::types::BridgeDownloadState =
            crate::reads::transfer_rows::download_state(
                release_id,
                entry_state,
                entry_category,
                entry_error,
                awaited_problem,
                awaited_file,
                storage_location,
            )?,
    },
    r#"
    SELECT entry.position AS queued_place, entry.release_id, entry.file_count, entry.total_size,
           entry.created_at, entry.kind AS download_kind,
           entry.state AS entry_state, entry.category AS entry_category,
           entry.error AS entry_error, entry.original_problem AS awaited_problem,
           entry.original_file AS awaited_file, entry.storage_location, held.*, album.*
    FROM @bae_transfers::queued_releases::rows::DownloadQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS held
           ON held.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = held.album_id
"#
);

/// What the queue's pane shows of the release: nothing once the library no
/// longer holds it.
pub(crate) fn release(
    release_id: String,
    held: Option<ReleaseAlbum>,
    album: Option<AlbumTitle>,
) -> Result<Option<BridgeQueuedRelease>, DbError> {
    let release = rows::queued_release(&release_id, held, album)?;
    Ok(release.map(|release| BridgeQueuedRelease { title: release.title }))
}

pub(crate) fn download_state(
    release_id: String,
    state: String,
    category: Option<String>,
    error: Option<String>,
    original_problem: Option<String>,
    original_file: Option<String>,
    storage_location: Option<coven::StorageConfig>,
) -> Result<BridgeDownloadState, DbError> {
    let stored = StoredDownloadStep {
        state,
        category,
        error,
        original_problem,
        original_file,
        storage_location,
    };
    Ok(BridgeDownloadState::from_core(DownloadStep::stored(&release_id, stored)?))
}
