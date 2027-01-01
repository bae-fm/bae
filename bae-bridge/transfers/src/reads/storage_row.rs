//! A Storage Manager row: the release's half and its album's, and what its
//! storage state shows.

use crate::types::{BridgeAlbum, BridgeReleaseSummary, BridgeStorageRowStatus};
use bae_bridge_shared::{
    BridgeError, BridgeMediaCount, BridgeOtherDevice, BridgeReleaseStorageAction,
    BridgeUnavailableOriginals,
};
use bae_records::records::fragments::AlbumSummary;
use bae_records::release_storage::ReleaseStorage;
use bae_records::{ReleaseStorageState, UploadStep};
use bae_store::DbError;
use bae_transfers::download_entry::QueuedDownloadEntry;
use bae_transfers::storage_actions::ReleaseStorageActions;
use bae_transfers::{DownloadEntry, DownloadKind, DownloadStep, ReleaseChange};
use bae_views::fragments::StoragePlace;

// Each release of the Storage Manager's list as its row shows it: where it
// sorts by storage and when it was added, from its listing row; its storage
// row, the storage actions it offers, its entry in the download queue and its
// media; its own cover's version; and its album's summary.
coven::fragment!(
    StorageListRow {
        storage_order: i64,
        release_cover_version: Option<String>,
        release_media: json<Vec<bae_types::pressing::MediaCount>>,
    }
    record BridgeStorageRow {
        release: crate::types::BridgeReleaseSummary =
            crate::reads::storage_row::release(
                row_release_id,
                storage,
                actions,
                release_media,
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
           storage.*, actions.*, download.*,
           media.media AS release_media,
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

/// The release's half of the row: its media, files and storage actions, with
/// its own cover.
pub(crate) fn release(
    id: String,
    storage: ReleaseStorage,
    actions: ReleaseStorageActions,
    media: Vec<bae_types::pressing::MediaCount>,
    album: AlbumSummary,
    cover_version: Option<String>,
) -> Result<BridgeReleaseSummary, DbError> {
    let media: Vec<BridgeMediaCount> = media.into_iter().map(BridgeMediaCount::from_core).collect();
    let offered = actions.actions().offered.list();
    Ok(BridgeReleaseSummary {
        album_id: album.album_id().to_string(),
        cover: bae_records::cover_ref(&id, cover_version),
        id,
        media_terms: (!media.is_empty()).then(|| bae_bridge_shared::bridge_media_terms(media)),
        storage_actions: offered.into_iter().map(BridgeReleaseStorageAction::from_core).collect(),
        file_count: storage.file_count(),
        total_size: storage.total_size()?,
    })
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

/// What the row's storage state shows. On the computer that keeps the library
/// it is that computer, for a release that it has. Elsewhere it comes from the
/// place the listing's `storage_order` names, the release's download queue
/// entry, the step of its upload, the file whose changed original made its move
/// fail and, at rest, the other device that alone has its audio. A place that
/// names a queue without the release in it is a row the listing and the queue
/// disagree on.
pub(crate) fn status(
    storage_order: i64,
    download: Option<QueuedDownloadEntry>,
    storage: ReleaseStorage,
) -> Result<BridgeStorageRowStatus, DbError> {
    let elsewhere = match storage.state()? {
        ReleaseStorageState::OnThisComputer { unavailable } => {
            let unavailable = unavailable.map(BridgeUnavailableOriginals::from_core);
            return Ok(BridgeStorageRowStatus::OnThisComputer { unavailable });
        }
        ReleaseStorageState::OnOtherDevice(device) => Some(BridgeOtherDevice::from_core(device)),
        ReleaseStorageState::OnOneDevice | ReleaseStorageState::InStorage { .. } => None,
    };
    let download = download.map(|queued| queued.entry()).transpose()?;
    let upload = storage.upload()?.map(|raw| UploadStep::of_release(&raw));
    let failed_move_file = storage.failed_move().map(|(file, _cause)| file.to_string());
    let place = StoragePlace::of_storage_order(storage_order).ok_or_else(|| {
        DbError::unreadable(
            "a release's storage state",
            format!("storage order {storage_order} names no place"),
        )
    })?;
    status_of(place, elsewhere, download, upload, failed_move_file)
        .map_err(|reason| DbError::unreadable("a release's storage state", reason))
}

/// The status of a release at `place`, with the other device that alone has its
/// audio (`elsewhere`), its download queue entry, the step of its upload while
/// files of it wait in the upload queue and, while its move has failed, the name
/// of the file whose original changed. When both a
/// download and the move failed, the status is the failed download.
fn status_of(
    place: StoragePlace,
    elsewhere: Option<BridgeOtherDevice>,
    download: Option<DownloadEntry>,
    upload: Option<UploadStep>,
    failed_move_file: Option<String>,
) -> Result<BridgeStorageRowStatus, String> {
    Ok(match (place, download, failed_move_file) {
        (
            StoragePlace::Failed,
            Some(DownloadEntry { kind, step: DownloadStep::Failed { error } }),
            _,
        ) => match kind {
            DownloadKind::Pin => {
                BridgeStorageRowStatus::DownloadFailed { error: BridgeError::from_core(error) }
            }
            DownloadKind::MoveToThisDevice => BridgeStorageRowStatus::MoveToThisDeviceFailed {
                error: BridgeError::from_core(error),
            },
        },
        (StoragePlace::Failed, _, Some(file_name)) => {
            BridgeStorageRowStatus::MoveFailed { file_name }
        }
        (StoragePlace::Failed, ..) => {
            return Err("the listing says a download failed but the queue holds none".into())
        }
        (StoragePlace::Uploading, ..) => {
            let Some(step) = upload else {
                return Err("the listing says an upload waits but the queue holds none".into());
            };
            BridgeStorageRowStatus::from_change(ReleaseChange::Uploading { step })
        }
        (StoragePlace::Pinning, Some(DownloadEntry { kind, step }), _) => {
            let change = ReleaseChange::of_release(None, Some(&DownloadEntry { kind, step }));
            let Some(change) = change else {
                return Err(
                    "the listing says a download waits but the queue holds a failure".into()
                );
            };
            BridgeStorageRowStatus::from_change(change)
        }
        (StoragePlace::Pinning, ..) => {
            return Err("the listing says a download waits but the queue holds none".into())
        }
        (StoragePlace::OnOneDevice, ..) => match elsewhere {
            Some(device) => BridgeStorageRowStatus::OnOtherDevice { device },
            None => BridgeStorageRowStatus::OnOneDevice,
        },
        (StoragePlace::Pinned, ..) => BridgeStorageRowStatus::Pinned,
        (StoragePlace::InStorage, ..) => BridgeStorageRowStatus::InStorage,
    })
}

#[cfg(test)]
#[path = "storage_row_tests.rs"]
mod tests;
