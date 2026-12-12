//! The Storage Manager inspector's release: its files, each beside its
//! download or upload while one waits, and the release's entry in each
//! transfer queue. Each value is read in one go for the release id the read is
//! set to. The inspector's file details are a read of their own.

use crate::types::{
    BridgeDownloadKind, BridgeFileDownload, BridgeFileProblem, BridgeFileUpload, BridgePendingWait,
    BridgeReleaseUpload, BridgeStorageInspector, BridgeStorageInspectorTransfer,
    BridgeTransferCount, BridgeUploadFileState,
};
use bae_records::release_storage::ReleaseStorage;
use bae_store::{at_most_one, DbError, Store};
use bae_transfers::file_downloads::FileDownloadStage;
use bae_transfers::{DownloadKind, TransferStage};

// The release `release` as the inspector's transfers show it: its album's
// title, its storage row (its files' count and size, its upload and its failed
// move), its entries in the download and export queues, and, while the download
// queue pins it, how many of its files are downloading, waiting and kept. No
// row for a release the library does not hold.
coven::read!(
    InspectedRelease(release: String) {
        struct PinCounts { downloading: u32, waiting: u32, kept: u32 }
        pins: json<Option<PinCounts>>,
    },
    r#"
    SELECT album.*, storage.*, download.*, output.*,
           (SELECT json_object(
                       'downloading',
                       COUNT(*) FILTER (WHERE pinning.download_stage = 'downloading'),
                       'waiting',
                       COUNT(*) FILTER (WHERE pinning.download_stage = 'waiting'),
                       'kept', COUNT(*) FILTER (WHERE pinning.download_stage = 'done'))
            FROM @bae_transfers::file_downloads::ReleaseFileDownload AS pinning
            WHERE pinning.download_release_id = :release AND pinning.download_kind = 'pin'
            HAVING COUNT(*) > 0) AS pins
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    JOIN @bae_records::records::fragments::AlbumTitle AS album
      ON album.album_id = held.album_id
    JOIN @bae_records::release_storage::ReleaseStorage AS storage
      ON storage.release_id = :release
    LEFT JOIN @crate::reads::transfer_rows::ShownDownload AS download
           ON download.release_id = :release
    LEFT JOIN @crate::reads::transfer_rows::ShownOutput AS output
           ON output.release_id = :release
    WHERE held.release_id = :release
"#
);

// The files of the release `release` in natural filename order, each with its
// download while the release has one, its upload while it waits in the queue,
// and what a move that found its original missing or changed waits on.
coven::read!(
    InspectedFiles(release: String) {
        file_id: String,
        original_filename: String,
        file_size: Option<u64>,
        stored_file: coven::FileId,
        download_kind: Option<bae_transfers::DownloadKind>,
        download_stage: Option<bae_transfers::file_downloads::FileDownloadStage>,
        upload_file: Option<coven::FileId>,
        upload_sending: Option<bool>,
        upload_pending: Option<coven::PendingRecord>,
        upload_cause: Option<String>,
        move_record: Option<coven::PendingRecord>,
    }
    record Vec<BridgeStorageInspectorFile> {
        id = file_id,
        original_filename,
        file_size: u64 = file_size,
        upload: Option<crate::types::BridgeFileUpload> = crate::reads::storage_inspector::upload(
            upload_file,
            upload_sending,
            upload_pending,
            upload_cause,
        ),
        download: Option<crate::types::BridgeFileDownload> =
            crate::reads::storage_inspector::download(download_kind, download_stage, stored_file),
        problem: Option<crate::types::BridgeFileProblem> =
            crate::reads::storage_inspector::problem(move_record),
    },
    r#"
    SELECT file.id AS file_id, file.original_filename, file.file_size, file.file AS stored_file,
           download.download_kind, download.download_stage,
           upload.uploading_file AS upload_file, upload.sending AS upload_sending,
           upload.pending AS upload_pending, upload.pending_cause AS upload_cause,
           moved.move_record
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    LEFT JOIN @bae_transfers::file_downloads::ReleaseFileDownload AS download
           ON download.download_release_id = :release AND download.download_file_id = file.id
    LEFT JOIN @bae_records::records::queued_uploads::FileUpload AS upload
           ON upload.uploading_file = file.file
    LEFT JOIN @bae_records::records::queued_uploads::OriginalMoveRecord AS moved
           ON moved.original_file = file.file
    WHERE file.release_id = :release
    ORDER BY file.original_filename COLLATE natural_order, file.id
"#
);

/// A file's queued upload, with the text of the error behind what it waits on.
pub(crate) fn upload(
    file: Option<coven::FileId>,
    sending: Option<bool>,
    pending: Option<coven::PendingRecord>,
    cause: Option<String>,
) -> Option<BridgeFileUpload> {
    let (file, sending) = (file?, sending?);
    Some(BridgeFileUpload {
        file_id: file.to_string(),
        state: if sending {
            BridgeUploadFileState::Uploading
        } else {
            BridgeUploadFileState::Waiting
        },
        pending: pending.map(|mut record| {
            record.cause = cause;
            BridgePendingWait::from_core(bae_sync_status::PendingWait::of(&record))
        }),
    })
}

/// Where the file stands in its release's download.
pub(crate) fn download(
    kind: Option<DownloadKind>,
    stage: Option<FileDownloadStage>,
    file: coven::FileId,
) -> Option<BridgeFileDownload> {
    let kind = BridgeDownloadKind::from_core(kind?);
    Some(match stage? {
        FileDownloadStage::Waiting => BridgeFileDownload::Waiting { kind },
        FileDownloadStage::Downloading => {
            BridgeFileDownload::Downloading { kind, file_id: file.to_string() }
        }
        FileDownloadStage::Done => BridgeFileDownload::Done,
    })
}

/// What a move found wrong with the file's original.
pub(crate) fn problem(record: Option<coven::PendingRecord>) -> Option<BridgeFileProblem> {
    use bae_sync_status::FileProblem;
    Some(match FileProblem::of_reason(&record?.reason)? {
        FileProblem::OriginalMissing => BridgeFileProblem::OriginalMissing,
        FileProblem::OriginalChanged => BridgeFileProblem::OriginalChanged,
    })
}

/// What the inspector shows of the release beside its files: its entry in each
/// queue that holds one, downloads first, then exports, then its files waiting
/// to upload, then its failed move; and whether it has a file.
struct InspectedTransfers {
    transfers: Vec<BridgeStorageInspectorTransfer>,
    has_files: bool,
}

fn transfers_of(release_id: &str, row: InspectedReleaseRow) -> Result<InspectedTransfers, DbError> {
    let InspectedReleaseRow { album, storage, download, output, pins } = row;
    let title = album.into_title();
    let file_count = file_count(&storage)?;
    let total_size = storage.total_size()?;
    let mut transfers = Vec::new();
    if let Some(download) = download {
        transfers.push(BridgeStorageInspectorTransfer::Download {
            operation: download.record()?,
            summary: pins.map(|pins| pin_summary(pins.downloading, pins.waiting, pins.kept)),
        });
    }
    if let Some(output) = output {
        transfers.push(BridgeStorageInspectorTransfer::Output { operation: output.record()? });
    }
    if let Some(upload) = storage.upload()? {
        transfers.push(BridgeStorageInspectorTransfer::Upload {
            release_id: release_id.to_string(),
            title: title.clone(),
            file_count,
            total_size,
            upload: BridgeReleaseUpload::from_core(
                bae_views::album_detail::ReleaseUpload::from_raw(upload),
            ),
        });
    }
    if let Some((changed, detail)) = storage.failed_move() {
        transfers.push(BridgeStorageInspectorTransfer::MoveFailed {
            release_id: release_id.to_string(),
            title,
            file_count,
            total_size,
            changed: changed.to_string(),
            detail: detail.map(str::to_string),
        });
    }
    Ok(InspectedTransfers { transfers, has_files: file_count > 0 })
}

fn file_count(storage: &ReleaseStorage) -> Result<u64, DbError> {
    let count = storage.file_count();
    u64::try_from(count).map_err(|_negative| DbError::unreadable("a release's file count", count))
}

/// The counts of a pinning release's files by where their pins stand.
fn pin_summary(downloading: u32, waiting: u32, kept: u32) -> Vec<BridgeTransferCount> {
    bae_transfers::transfer_summary([
        ("core.queue.pinning", downloading, TransferStage::Moving),
        ("core.queue.queued_to_pin", waiting, TransferStage::Waiting),
        ("core.queue.pinned", kept, TransferStage::Done),
    ])
    .into_iter()
    .map(BridgeTransferCount::from_core)
    .collect()
}

/// The reads of the release `release_id` as the inspector shows it.
fn inspector_read(release_id: &str) -> coven::Both<InspectedReleaseParams, InspectedFilesParams> {
    let release = release_id.to_string();
    coven::Both(
        InspectedReleaseParams { release: release.clone() },
        InspectedFilesParams { release },
    )
}

/// The release as the inspector's rows hold it; `None` when the library holds
/// no such release.
fn inspector_of(
    release_id: &str,
    release: Vec<InspectedReleaseRow>,
    files: Vec<InspectedFilesRow>,
) -> Result<Option<BridgeStorageInspector>, DbError> {
    let Some(row) = at_most_one::<InspectedReleaseParams, _>(release)? else {
        return Ok(None);
    };
    let InspectedTransfers { transfers, has_files } = transfers_of(release_id, row)?;
    Ok(Some(BridgeStorageInspector {
        transfers,
        has_files,
        files: InspectedFilesRow::records(files)?,
    }))
}

/// Follow the release `initial` names, or none, as the inspector shows it;
/// none while no such release exists. Another release is a new request on the
/// same query.
pub(crate) fn subscribe_storage_inspector(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeStorageInspector>, DbError> {
    store
        .subscribe_reconfigurable(initial, |release_id| {
            Ok(coven::Maybe::new(release_id.clone(), |release_id| inspector_read(release_id)))
        })
        .process(|_, rows| {
            let Some((release_id, (release, files))) = rows else {
                return Ok(None);
            };
            inspector_of(&release_id, release, files)
        })
}

// The release file `file`, of whichever release holds it.
coven::read!(
    StorageFileOf(file: String),
    r#"
    SELECT record.*
    FROM @bae_records::records::file_fragments::ReleaseFileRecord AS record
    WHERE record.id = :file
"#
);

/// Follow the release file `initial` names, or none, as the inspector's file
/// details show it; none while the library holds no such file. Another file is
/// a new request on the same query.
#[cfg(desktop)]
pub(crate) fn subscribe_storage_file(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<crate::types::BridgeFile>, DbError> {
    store
        .subscribe_reconfigurable(initial, |file_id| {
            Ok(coven::Maybe::new(file_id.clone(), |file| StorageFileOfParams {
                file: file.clone(),
            }))
        })
        .process(|_, rows| {
            let Some(row) = rows
                .map(|(_, rows)| at_most_one::<StorageFileOfParams, _>(rows))
                .transpose()?
                .flatten()
            else {
                return Ok(None);
            };
            let file = bae_views::album_detail::FileDetail::from_raw(row.record.into_file()?);
            Ok(Some(crate::types::BridgeFile::from_core(file)))
        })
}

#[cfg(test)]
#[path = "storage_inspector_tests.rs"]
mod tests;
