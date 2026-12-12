//! An entry of the download queue and of the export and save queue, as the
//! Downloads list and the Storage Manager's inspector show one.

use crate::types::{
    BridgeDownloadKind, BridgeDownloadState, BridgeOutputKind, BridgeOutputState,
    BridgeQueuedRelease,
};
use bae_records::records::fragments::{AlbumTitle, ReleaseAlbum};
use bae_store::DbError;
use bae_transfers::queued_releases::rows;
use bae_transfers::DownloadKind;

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
        download_folder: Option<Vec<u8>>,
        entry_state: String,
        entry_error: Option<String>,
    }
    record BridgeDownloadOp {
        release_id,
        kind: crate::types::BridgeDownloadKind =
            crate::reads::transfer_rows::download_kind(release_id, download_kind, download_folder)?,
        file_count,
        total_size,
        release: Option<crate::types::BridgeQueuedRelease> =
            crate::reads::transfer_rows::release(release_id, held, album)?,
        created_at,
        state: crate::types::BridgeDownloadState =
            crate::reads::transfer_rows::download_state(release_id, entry_state, entry_error)?,
    },
    r#"
    SELECT entry.position AS queued_place, entry.release_id, entry.file_count, entry.total_size,
           entry.created_at, entry.kind AS download_kind, entry.target_dir AS download_folder,
           entry.state AS entry_state, entry.error AS entry_error, held.*, album.*
    FROM @bae_transfers::queued_releases::rows::DownloadQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS held
           ON held.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = held.album_id
"#
);

// Each entry of the export and save queue: the release, where it writes and
// what, the release's album title while the library holds it, and where the
// entry stands.
coven::fragment!(
    ShownOutput {
        release_id: String,
        file_count: u64,
        total_size: u64,
        created_at: i64,
        output_folder: Vec<u8>,
        output_kind: String,
        preset: Option<String>,
        filename_pattern: Option<String>,
        folder_pattern: Option<String>,
        extras: Option<String>,
        entry_state: String,
        entry_error: Option<String>,
    }
    record BridgeOutputOp {
        release_id,
        target_dir: String =
            crate::reads::transfer_rows::output_folder(release_id, output_folder)?,
        file_count,
        total_size,
        release: Option<crate::types::BridgeQueuedRelease> =
            crate::reads::transfer_rows::release(release_id, held, album)?,
        created_at,
        state: crate::types::BridgeOutputState =
            crate::reads::transfer_rows::output_state(release_id, entry_state, entry_error)?,
        kind: crate::types::BridgeOutputKind = crate::reads::transfer_rows::output_kind(
            release_id,
            output_folder,
            output_kind,
            preset,
            filename_pattern,
            folder_pattern,
            extras,
        )?,
    },
    r#"
    SELECT entry.release_id, entry.file_count, entry.total_size, entry.created_at,
           entry.target_dir AS output_folder, entry.kind AS output_kind, entry.preset,
           entry.filename_pattern, entry.folder_pattern, entry.extras,
           entry.state AS entry_state, entry.error AS entry_error, held.*, album.*
    FROM @bae_transfers::queued_releases::rows::OutputQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS held
           ON held.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = held.album_id
"#
);

/// What the download does. A stored kind and folder that no writer stores
/// together fail the read.
pub(crate) fn download_kind(
    release_id: String,
    kind: DownloadKind,
    folder: Option<Vec<u8>>,
) -> Result<BridgeDownloadKind, DbError> {
    rows::download_payload(&release_id, kind, folder)?;
    Ok(BridgeDownloadKind::from_core(kind))
}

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
    error: Option<String>,
) -> Result<BridgeDownloadState, DbError> {
    Ok(BridgeDownloadState::from_core(rows::entry_phase(&release_id, &state, error)?))
}

pub(crate) fn output_state(
    release_id: String,
    state: String,
    error: Option<String>,
) -> Result<BridgeOutputState, DbError> {
    Ok(BridgeOutputState::from_core(rows::entry_phase(&release_id, &state, error)?))
}

/// The chosen folder as text.
pub(crate) fn output_folder(release_id: String, folder: Vec<u8>) -> Result<String, DbError> {
    let folder = bae_store::path_column::decode(folder).map_err(|error| {
        DbError::unreadable(format!("the queue entry of release {release_id}"), error.to_string())
    })?;
    Ok(coven::path_text(&folder))
}

/// What the output produces.
pub(crate) fn output_kind(
    release_id: String,
    folder: Vec<u8>,
    kind: String,
    preset: Option<String>,
    filename_pattern: Option<String>,
    folder_pattern: Option<String>,
    extras: Option<String>,
) -> Result<BridgeOutputKind, DbError> {
    let payload = rows::output_payload(
        &release_id,
        folder,
        &kind,
        [preset, filename_pattern, folder_pattern, extras],
    )?;
    Ok(BridgeOutputKind::from_core(&payload.kind))
}
