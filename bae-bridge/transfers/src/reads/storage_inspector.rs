//! The Storage Manager inspector's release: its files, each beside its
//! download or upload while one waits, and the release's entry in each
//! transfer queue. Each value is read in one go for the release id the read is
//! set to. The inspector's file details are a read of their own.

use crate::types::{
    BridgeDownloadKind, BridgeFileDownload, BridgeFileProblem, BridgeInspectedRelease,
    BridgePendingWait, BridgeStorageInspector, BridgeStorageInspectorTransfer,
    BridgeUploadFileState,
};
use bae_bridge_shared::{
    BridgeMoveFailure, BridgeReleaseUpload, BridgeTransferCount, BridgeUploadStep,
};
use bae_records::release_storage::ReleaseStorage;
use bae_store::{at_most_one, DbError, Store};
use bae_transfers::file_downloads::FileDownloadStage;
use bae_transfers::TransferStage;

// The release `release` as the inspector's transfers show it: its album's
// title, its storage row (its files' count and size, its upload and its failed
// move), its entries in the download and export queues, and, while the download
// queue pins it or moves it to this device, how many of its files are
// downloading, waiting and done. No row for a release the library does not
// hold.
coven::read!(
    InspectedRelease(release: String) {
        struct StageCounts { downloading: u32, waiting: u32, done: u32 }
        stages: json<Option<StageCounts>>,
    },
    r#"
    SELECT album.*, storage.*, download.*, output.*,
           (SELECT json_object(
                       'downloading',
                       COUNT(*) FILTER (WHERE fetching.download_stage = 'downloading'),
                       'waiting',
                       COUNT(*) FILTER (WHERE fetching.download_stage = 'waiting'),
                       'done', COUNT(*) FILTER (WHERE fetching.download_stage = 'done'))
            FROM @bae_transfers::file_downloads::ReleaseFileDownload AS fetching
            WHERE fetching.download_release_id = :release
            HAVING COUNT(*) > 0) AS stages
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    JOIN @bae_records::records::fragments::AlbumTitle AS album
      ON album.album_id = held.album_id
    JOIN @bae_records::release_storage::ReleaseStorage AS storage
      ON storage.release_id = :release
    LEFT JOIN @crate::reads::transfer_rows::ShownDownload AS download
           ON download.release_id = :release
    LEFT JOIN @crate::reads::output_rows::ShownOutput AS output
           ON output.release_id = :release
    WHERE held.release_id = :release
"#
);

// Each file of the release that waits in this device's upload queue, as the
// inspector shows it: whether it is being sent, and why it waits when it does.
coven::fragment!(
    InspectedUpload(release: String) {
        uploading_file: coven::FileId,
        sending: bool,
        pending: Option<coven::PendingRecord>,
        pending_cause: Option<String>,
    }
    record BridgeFileUpload {
        file_id: String = crate::reads::storage_inspector::file_id(uploading_file),
        state: crate::types::BridgeUploadFileState =
            crate::reads::storage_inspector::upload_state(sending),
        pending: Option<crate::types::BridgePendingWait> =
            crate::reads::storage_inspector::pending_wait(pending, pending_cause),
    },
    r#"
    SELECT queued.uploading_file, queued.sending, queued.pending, queued.pending_cause
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    CROSS JOIN @bae_records::records::queued_uploads::FileUpload AS queued
            ON queued.uploading_file = file.file
    WHERE file.release_id = :release
"#
);

// Each file of a release with a queued or active download: what the download
// does, and where the file stands in it.
coven::fragment!(
    InspectedDownload {
        kind: bae_transfers::DownloadKind,
        stage: bae_transfers::file_downloads::FileDownloadStage,
        download_file_id: sql,
        download_release_id: sql,
    },
    r#"
    SELECT pinned.download_file_id, pinned.download_release_id,
           pinned.download_kind AS kind, pinned.download_stage AS stage
    FROM @bae_transfers::file_downloads::ReleaseFileDownload AS pinned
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
        move_record: Option<coven::PendingRecord>,
    }
    record Vec<BridgeStorageInspectorFile> {
        id = file_id,
        original_filename,
        file_size: u64 = file_size,
        upload,
        download: Option<crate::types::BridgeFileDownload> =
            crate::reads::storage_inspector::download(download, stored_file),
        problem: Option<crate::types::BridgeFileProblem> =
            crate::reads::storage_inspector::problem(move_record),
    },
    r#"
    SELECT file.id AS file_id, file.original_filename, file.file_size, file.file AS stored_file,
           download.*, upload.*, moved.move_record
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    LEFT JOIN @crate::reads::storage_inspector::InspectedDownload AS download
           ON download.download_release_id = :release AND download.download_file_id = file.id
    LEFT JOIN @crate::reads::storage_inspector::InspectedUpload(release: :release)
           AS upload
           ON upload.uploading_file = file.file
    LEFT JOIN @bae_records::records::queued_uploads::OriginalMoveRecord AS moved
           ON moved.original_file = file.file
    WHERE file.release_id = :release
    ORDER BY file.original_filename COLLATE natural_order, file.id
"#
);

pub(crate) fn file_id(file: coven::FileId) -> String {
    file.to_string()
}

pub(crate) fn upload_state(sending: bool) -> BridgeUploadFileState {
    if sending {
        BridgeUploadFileState::Uploading
    } else {
        BridgeUploadFileState::Waiting
    }
}

/// What a queued upload waits on, with the text of the error behind it.
pub(crate) fn pending_wait(
    pending: Option<coven::PendingRecord>,
    cause: Option<String>,
) -> Option<BridgePendingWait> {
    pending.map(|mut record| {
        record.cause = cause;
        BridgePendingWait::from_core(bae_sync_status::PendingWait::of(&record))
    })
}

/// Where the file stands in its release's download.
pub(crate) fn download(
    download: Option<InspectedDownload>,
    file: coven::FileId,
) -> Option<BridgeFileDownload> {
    let InspectedDownload { kind, stage } = download?;
    let kind = BridgeDownloadKind::from_core(kind);
    Some(match stage {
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
/// to upload, then its failed move; the file its upload waits for; and whether
/// it has a file.
struct InspectedTransfers {
    transfers: Vec<BridgeStorageInspectorTransfer>,
    waiting_file: Option<String>,
    has_files: bool,
}

fn transfers_of(release_id: &str, row: InspectedReleaseRow) -> Result<InspectedTransfers, DbError> {
    let InspectedReleaseRow { album, storage, download, output, stages } = row;
    let release = BridgeInspectedRelease {
        id: release_id.to_string(),
        title: album.into_title(),
        file_count: file_count(&storage)?,
        total_size: storage.total_size()?,
    };
    let has_files = release.file_count > 0;
    let mut transfers = Vec::new();
    if let Some(download) = download {
        let operation = download.record()?;
        let summary = stages.map(|stages| {
            download_summary(operation.kind, stages.downloading, stages.waiting, stages.done)
        });
        transfers.push(BridgeStorageInspectorTransfer::Download { operation, summary });
    }
    if let Some(output) = output {
        transfers.push(BridgeStorageInspectorTransfer::Output { operation: output.record()? });
    }
    let mut waiting_file = None;
    if let Some(upload) = storage.upload()? {
        let upload = BridgeReleaseUpload::from_core(
            bae_views::album_detail::ReleaseUpload::from_raw(upload),
        );
        if let BridgeUploadStep::WaitingForFile { file_name } = &upload.step {
            waiting_file = Some(file_name.clone());
        }
        transfers.push(BridgeStorageInspectorTransfer::Upload { release: release.clone(), upload });
    }
    if let Some(failure) = storage.failed_move() {
        let failure = BridgeMoveFailure::from_core(failure);
        transfers.push(BridgeStorageInspectorTransfer::MoveFailed { release, failure });
    }
    Ok(InspectedTransfers { transfers, waiting_file, has_files })
}

fn file_count(storage: &ReleaseStorage) -> Result<u64, DbError> {
    let count = storage.file_count();
    u64::try_from(count).map_err(|_negative| DbError::unreadable("a release's file count", count))
}

/// The counts of a downloading release's files by where each one stands, in
/// the words of what the download does.
fn download_summary(
    kind: BridgeDownloadKind,
    downloading: u32,
    waiting: u32,
    done: u32,
) -> Vec<BridgeTransferCount> {
    let [moving_key, waiting_key, done_key] = match kind {
        BridgeDownloadKind::Pin => {
            ["core.queue.pinning", "core.queue.queued_to_pin", "core.queue.pinned"]
        }
        BridgeDownloadKind::MoveToThisDevice => [
            "core.queue.moving_to_this_device",
            // After the count of files moving, which names the move, the
            // count of files waiting does not name it again.
            if downloading > 0 {
                "core.queue.queued_behind_move"
            } else {
                "core.queue.queued_to_move_to_this_device"
            },
            "core.queue.moved_to_this_device",
        ],
    };
    bae_transfers::transfer_summary([
        (moving_key, downloading, TransferStage::Moving),
        (waiting_key, waiting, TransferStage::Waiting),
        (done_key, done, TransferStage::Done),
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
    let InspectedTransfers { transfers, waiting_file, has_files } = transfers_of(release_id, row)?;
    Ok(Some(BridgeStorageInspector {
        transfers,
        waiting_file,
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
pub(crate) fn subscribe_storage_file(
    store: &Store,
    initial: Option<String>,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<bae_bridge_shared::BridgeFile>, DbError>
{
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
            Ok(Some(bae_bridge_shared::BridgeFile::from_core(file)))
        })
}

#[cfg(test)]
#[path = "storage_inspector_tests.rs"]
mod tests;
