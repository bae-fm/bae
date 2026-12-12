//! A Storage Manager row: the release's half and its album's, and what its
//! storage state shows.

use crate::types::{
    BridgeAlbum, BridgeDownloadEntryStep, BridgeReleaseSummary, BridgeStorageRowStatus,
};
use bae_records::records::fragments::{AlbumSummary, MediaOfRelease};
use bae_records::release_storage::ReleaseStorage;
use bae_store::DbError;
use bae_transfers::download_entry::QueuedDownloadEntry;
use bae_transfers::storage_actions::ReleaseStorageActions;
use bae_transfers::{DownloadEntry, DownloadKind, DownloadStep};

// Each release of the Storage Manager's list as its row shows it: where it
// sorts by storage and when it was added, from its listing row; its storage
// row, the storage actions it offers, its entry in the download queue and its
// media; its own cover's version; and its album's summary.
coven::fragment!(
    StorageListRow { storage_order: i64, release_cover_version: Option<String> }
    record BridgeStorageRow {
        release: crate::types::BridgeReleaseSummary =
            crate::reads::storage_row::release(
                row_release_id,
                storage,
                actions,
                download,
                media,
                album,
                release_cover_version,
            )?,
        album: crate::types::BridgeAlbum = crate::reads::storage_row::album(album)?,
        status: crate::types::BridgeStorageRowStatus =
            crate::reads::storage_row::status(storage_order, download, storage)?,
        cancel_only: bool = crate::reads::storage_row::cancel_only(actions),
        date_added: std::time::SystemTime = crate::reads::storage_row::date_added(date_added)?,
    },
    r#"
    SELECT kept.release_id AS row_release_id, kept.storage_order,
           kept.created_at AS date_added,
           storage.*, actions.*, download.*, media.*,
           (SELECT cover.version
            FROM @bae_records::records::files::CoverVersion AS cover
            WHERE cover.id = kept.release_id) AS release_cover_version,
           album.*
    FROM @bae_views::fragments::ReleaseListing AS kept
    CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
            ON storage.release_id = kept.release_id
    CROSS JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
            ON actions.actions_release_id = kept.release_id
    LEFT JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS download
           ON download.release_id = kept.release_id
    CROSS JOIN @bae_records::records::fragments::MediaOfRelease AS media
            ON media.media_release_id = kept.release_id
    CROSS JOIN @bae_records::records::fragments::AlbumSummary AS album
            ON album.summary_album_id = kept.album_id
"#
);

/// The release's half of the row: its media, files, upload and storage
/// actions, with its own cover.
pub(crate) fn release(
    id: String,
    storage: ReleaseStorage,
    actions: ReleaseStorageActions,
    download: Option<QueuedDownloadEntry>,
    media: MediaOfRelease,
    album: AlbumSummary,
    cover_version: Option<String>,
) -> Result<BridgeReleaseSummary, DbError> {
    let cover = bae_records::cover_ref(&id, cover_version);
    let raw = bae_views::DbReleaseSummary {
        album_id: album.album_id().to_string(),
        id,
        media: media.counts()?,
        remote: storage.stored()?,
        pinned: storage.pinned(),
        upload: storage.upload()?,
        download: download.map(|queued| queued.entry()).transpose()?,
        file_count: storage.file_count(),
        total_size: storage.total_size()?,
        actions: actions.actions(),
    };
    Ok(BridgeReleaseSummary::from_core(bae_views::album_detail::ReleaseSummary::from_raw(
        raw, cover,
    )))
}

/// The album's half of the row.
pub(crate) fn album(album: AlbumSummary) -> Result<BridgeAlbum, DbError> {
    let raw = album.into_row()?.process()?;
    Ok(BridgeAlbum::from_core(bae_views::album_detail::AlbumSummary::from_raw(raw)))
}

/// Whether Cancel is the only action the release offers.
pub(crate) fn cancel_only(actions: ReleaseStorageActions) -> bool {
    actions.actions().offered.cancel_only
}

/// When the release was added.
pub(crate) fn date_added(added: String) -> Result<std::time::SystemTime, DbError> {
    bae_util::timestamp::parse_rfc3339(&added)
        .map(std::time::SystemTime::from)
        .map_err(|_unparsed| DbError::unreadable("when a release was added", &added))
}

/// What the row's storage state shows, from the place the listing's
/// `storage_order` names, the release's download queue entry and the file
/// whose changed original made its move fail. A place that names the download
/// queue without its entry is a row the listing and the queue disagree on.
pub(crate) fn status(
    storage_order: i64,
    download: Option<QueuedDownloadEntry>,
    storage: ReleaseStorage,
) -> Result<BridgeStorageRowStatus, DbError> {
    let download = download.map(|queued| queued.entry()).transpose()?;
    let failed_move_file = storage.failed_move().map(|(file, _cause)| file.to_string());
    status_of(storage_order, download, failed_move_file)
        .map_err(|reason| DbError::unreadable("a release's storage state", reason))
}

/// The status of a release at the place `storage_order` names, with its
/// download queue entry and, while its move has failed, the name of the file
/// whose original changed. When both a download and the move failed, the
/// status is the failed download.
fn status_of(
    storage_order: i64,
    download: Option<DownloadEntry>,
    failed_move_file: Option<String>,
) -> Result<BridgeStorageRowStatus, String> {
    Ok(match (storage_order, download, failed_move_file) {
        (0, Some(DownloadEntry { kind, step: DownloadStep::Failed { error } }), _) => match kind {
            DownloadKind::Pin => BridgeStorageRowStatus::DownloadFailed { error },
            DownloadKind::MoveToThisDevice => {
                BridgeStorageRowStatus::MoveToThisDeviceFailed { error }
            }
        },
        (0, _, Some(file_name)) => BridgeStorageRowStatus::MoveFailed { file_name },
        (0, ..) => return Err("the listing says a download failed but the queue holds none".into()),
        (1, ..) => BridgeStorageRowStatus::Uploading,
        (2, Some(DownloadEntry { kind, step }), _) => {
            let step = match step {
                DownloadStep::Queued => BridgeDownloadEntryStep::Queued,
                DownloadStep::Running => BridgeDownloadEntryStep::Running,
                DownloadStep::Failed { .. } => {
                    return Err(
                        "the listing says a download waits but the queue holds a failure".into()
                    )
                }
            };
            match kind {
                DownloadKind::Pin => BridgeStorageRowStatus::Pinning { step },
                DownloadKind::MoveToThisDevice => {
                    BridgeStorageRowStatus::MovingToThisDevice { step }
                }
            }
        }
        (2, ..) => return Err("the listing says a download waits but the queue holds none".into()),
        (3, ..) => BridgeStorageRowStatus::OnOneDevice,
        (4, ..) => BridgeStorageRowStatus::Pinned,
        (5, ..) => BridgeStorageRowStatus::InStorage,
        (order, ..) => return Err(format!("storage order {order} names no place")),
    })
}

#[cfg(test)]
#[path = "storage_row_tests.rs"]
mod tests;
