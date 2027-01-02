//! A download, as the Downloads list and the Storage Manager's inspector show
//! one.

use crate::types::{BridgeDownloadKind, BridgeDownloadState, BridgeQueuedRelease};
use bae_records::records::fragments::{AlbumTitle, ReleaseAlbum};
use bae_store::DbError;
use bae_transfers::download_entry::QueuedDownloadEntry;
use bae_transfers::output_rows;

// Each download of coven's: the release, how much of it there is, what the
// download does, the release's album title while the library holds it, and
// where the download stands.
coven::fragment!(
    ShownDownload {
        release_id: String,
        file_count: Option<u64>,
        total_size: Option<u64>,
    }
    record BridgeDownloadOp {
        release_id,
        kind: crate::types::BridgeDownloadKind =
            crate::reads::transfer_rows::download_kind(entry)?,
        file_count: u64 = crate::reads::transfer_rows::files_figure(release_id, file_count)?,
        total_size: u64 = crate::reads::transfer_rows::files_figure(release_id, total_size)?,
        release: Option<crate::types::BridgeQueuedRelease> =
            crate::reads::transfer_rows::release(release_id, held, album)?,
        state: crate::types::BridgeDownloadState =
            crate::reads::transfer_rows::download_state(entry)?,
    },
    r#"
    SELECT listed.release_id, listed.file_count, listed.total_size, entry.*, held.*,
           album.*
    FROM @bae_transfers::download_rows::DownloadQueueRow AS listed
    JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS entry
      ON entry.release_id = listed.release_id
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS held
           ON held.release_id = listed.release_id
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
    let release = output_rows::queued_release(&release_id, held, album)?;
    Ok(release.map(|release| BridgeQueuedRelease { title: release.title }))
}

/// What the download does.
pub(crate) fn download_kind(entry: QueuedDownloadEntry) -> Result<BridgeDownloadKind, DbError> {
    Ok(BridgeDownloadKind::from_core(entry.entry()?.kind))
}

/// How many files the download has, or their total size in bytes.
pub(crate) fn files_figure(release_id: String, figure: Option<u64>) -> Result<u64, DbError> {
    bae_transfers::download_rows::files_figure(&release_id, figure)
}

/// Where the download stands.
pub(crate) fn download_state(entry: QueuedDownloadEntry) -> Result<BridgeDownloadState, DbError> {
    Ok(BridgeDownloadState::from_core(entry.entry()?.step))
}
