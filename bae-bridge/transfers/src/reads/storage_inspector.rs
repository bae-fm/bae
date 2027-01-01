//! The Storage Manager inspector's release, the one release the list has among
//! the selected ones: its files, each beside its download or upload while one
//! waits, and the release's entry in each transfer queue. One query finds that
//! release and reads them for the request it is set to. The inspector's file
//! details are a read of their own.

use crate::reads::storage_list::order::StorageScope;
use crate::types::{
    BridgeDownloadKind, BridgeFileDownload, BridgeFileProblem, BridgeInspectedRelease,
    BridgePendingWait, BridgeStorageInspector, BridgeStorageInspectorRequest,
    BridgeStorageInspectorTransfer, BridgeUploadFileState,
};
use bae_bridge_shared::{
    BridgeMoveFailure, BridgeReleaseUpload, BridgeTransferCount, BridgeUnavailableOriginals,
    BridgeUploadStep,
};
use bae_records::release_storage::ReleaseStorage;
use bae_records::ReleaseStorageState;
use bae_store::{at_most_one, DbError, Store};
use bae_transfers::file_downloads::FileDownloadStage;
use bae_transfers::TransferStage;

// The sole release the list has among `selected`, as the inspector's transfers
// show it: its album's title, its storage row (its files' count and size, its
// upload and its failed move), its entries in the download and export queues,
// and, while the download queue pins it or moves it to this device, how many of
// its files are downloading, waiting and done. No row while the list has none of
// the selected releases, or several.
//
// Both statements compare with the sole release as a scalar subquery of `sole`,
// and never join `sole`: SQLite moves such a comparison into a joined fragment,
// where for a column of a joined table it makes the whole fragment first, and it
// walks the files in their order with no sort.
coven::read!(
    InspectedRelease(selected: String, stored: Option<i64>, search: Option<String>) {
        struct StageCounts { downloading: u32, waiting: u32, done: u32 }
        inspected_release: String,
        stages: json<Option<StageCounts>>,
    },
    r#"
    WITH sole AS MATERIALIZED (
        SELECT found.release_id
        FROM @crate::reads::storage_selection::SoleSelected(
                 selected: :selected, stored: :stored, search: :search) AS found
    )
    SELECT held.release_id AS inspected_release, album.*, storage.*, download.*, output.*,
           (SELECT json_object(
                       'downloading',
                       COUNT(*) FILTER (WHERE fetching.download_stage = 'downloading'),
                       'waiting',
                       COUNT(*) FILTER (WHERE fetching.download_stage = 'waiting'),
                       'done', COUNT(*) FILTER (WHERE fetching.download_stage = 'done'))
            FROM @bae_transfers::file_downloads::ReleaseFileDownload AS fetching
            WHERE fetching.download_release_id = (SELECT release_id FROM sole)
            HAVING COUNT(*) > 0) AS stages
    FROM @bae_records::records::fragments::ReleaseAlbum AS held
    JOIN @bae_records::records::fragments::AlbumTitle AS album
      ON album.album_id = held.album_id
    JOIN @bae_records::release_storage::ReleaseStorage AS storage
      ON storage.release_id = (SELECT release_id FROM sole)
    LEFT JOIN @crate::reads::transfer_rows::ShownDownload AS download
           ON download.release_id = (SELECT release_id FROM sole)
    LEFT JOIN @crate::reads::output_rows::ShownOutput AS output
           ON output.release_id = (SELECT release_id FROM sole)
    WHERE held.release_id = (SELECT release_id FROM sole)
"#
);

// Each file that waits in this device's upload queue, as the inspector shows
// it: whether it is being sent, and why it waits when it does.
coven::fragment!(
    InspectedUpload {
        upload_release_id: sql,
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
    SELECT file.release_id AS upload_release_id, queued.uploading_file, queued.sending,
           queued.pending, queued.pending_cause
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    CROSS JOIN @bae_records::records::queued_uploads::FileUpload AS queued
            ON queued.uploading_file = file.file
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

// The files of the sole release the list has among `selected`, in natural
// filename order, each with its download while the release has one, its upload
// while it waits in the queue, what a move that found its original missing or
// changed waits on, and, on the computer that keeps the library, why its
// original can't be read.
coven::read!(
    InspectedFiles(selected: String, stored: Option<i64>, search: Option<String>) {
        file_id: String,
        original_filename: String,
        file_size: Option<u64>,
        stored_file: coven::FileId,
        move_record: Option<coven::PendingRecord>,
        original_problem: Option<String>,
    }
    record Vec<BridgeStorageInspectorFile> {
        id = file_id,
        original_filename,
        file_size: u64 = file_size,
        upload,
        download: Option<crate::types::BridgeFileDownload> =
            crate::reads::storage_inspector::download(download, stored_file),
        problem: Option<crate::types::BridgeFileProblem> =
            crate::reads::storage_inspector::problem(move_record, original_problem)?,
    },
    r#"
    WITH sole AS MATERIALIZED (
        SELECT found.release_id
        FROM @crate::reads::storage_selection::SoleSelected(
                 selected: :selected, stored: :stored, search: :search) AS found
    )
    SELECT file.id AS file_id, file.original_filename, file.file_size, file.file AS stored_file,
           download.*, upload.*, moved.move_record,
           (SELECT unavailable.problem
            FROM @bae_records::unavailable_originals::UnavailableReleaseFile AS unavailable
            WHERE unavailable.file_id = file.id) AS original_problem
    FROM @bae_records::records::file_fragments::ReleaseFileName AS file
    LEFT JOIN @crate::reads::storage_inspector::InspectedDownload AS download
           ON download.download_release_id = (SELECT release_id FROM sole)
          AND download.download_file_id = file.id
    LEFT JOIN @crate::reads::storage_inspector::InspectedUpload AS upload
           ON upload.upload_release_id = (SELECT release_id FROM sole)
          AND upload.uploading_file = file.file
    LEFT JOIN @bae_records::records::queued_uploads::OriginalMoveRecord AS moved
           ON moved.original_file = file.file
    WHERE file.release_id = (SELECT release_id FROM sole)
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

/// What is wrong with the file's original: what a move of it found, or, on the
/// computer that keeps the library, where nothing moves, why it can't be read.
pub(crate) fn problem(
    record: Option<coven::PendingRecord>,
    unavailable: Option<String>,
) -> Result<Option<BridgeFileProblem>, DbError> {
    use bae_sync_status::FileProblem;
    if let Some(named) = unavailable {
        let problem = bae_store::original_problem::named("a file's original", &named)?;
        let problem = bae_bridge_shared::BridgeOriginalProblem::from_core(problem);
        return Ok(Some(BridgeFileProblem::Unavailable { problem }));
    }
    let moved = record.and_then(|record| FileProblem::of_reason(&record.reason));
    Ok(moved.map(|problem| match problem {
        FileProblem::OriginalMissing => BridgeFileProblem::OriginalMissing,
        FileProblem::OriginalChanged => BridgeFileProblem::OriginalChanged,
    }))
}

/// What the inspector shows of the release beside its files: its entry in each
/// queue that holds one, downloads first, then exports, then its files waiting
/// to upload, then its failed move; the file its upload waits for; its
/// originals that this computer, which keeps the library, can't read; and
/// whether it has a file.
struct InspectedTransfers {
    transfers: Vec<BridgeStorageInspectorTransfer>,
    waiting_file: Option<String>,
    unavailable: Option<BridgeUnavailableOriginals>,
    has_files: bool,
}

fn transfers_of(row: InspectedReleaseRow) -> Result<InspectedTransfers, DbError> {
    let InspectedReleaseRow { inspected_release, album, storage, download, output, stages } = row;
    let release = BridgeInspectedRelease {
        id: inspected_release,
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
    let unavailable = match storage.state()? {
        ReleaseStorageState::OnThisComputer { unavailable } => {
            unavailable.map(BridgeUnavailableOriginals::from_core)
        }
        ReleaseStorageState::OnOtherDevice(_)
        | ReleaseStorageState::OnOneDevice
        | ReleaseStorageState::InStorage { .. } => None,
    };
    Ok(InspectedTransfers { transfers, waiting_file, unavailable, has_files })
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

/// The reads of the inspector for `request`.
fn inspector_read(
    request: &BridgeStorageInspectorRequest,
) -> Result<coven::Both<InspectedReleaseParams, InspectedFilesParams>, DbError> {
    let selected = serde_json::to_string(&request.selected)
        .map_err(|error| DbError::encode("selected release ids", error))?;
    let (stored, search) = StorageScope::new(request.filter, &request.search).bound();
    Ok(coven::Both(
        InspectedReleaseParams { selected: selected.clone(), stored, search: search.clone() },
        InspectedFilesParams { selected, stored, search },
    ))
}

/// The release as the inspector's rows hold it; `None` when they hold no
/// release.
fn inspector_of(
    release: Vec<InspectedReleaseRow>,
    files: Vec<InspectedFilesRow>,
) -> Result<Option<BridgeStorageInspector>, DbError> {
    let Some(row) = at_most_one::<InspectedReleaseParams, _>(release)? else {
        return Ok(None);
    };
    let release_id = row.inspected_release.clone();
    let InspectedTransfers { transfers, waiting_file, unavailable, has_files } = transfers_of(row)?;
    Ok(Some(BridgeStorageInspector {
        release_id,
        transfers,
        waiting_file,
        unavailable,
        has_files,
        files: InspectedFilesRow::records(files)?,
    }))
}

/// Follow the sole release the list has among the selected ones of the request
/// `initial` names, or of none, as the inspector shows it; none while the list
/// has no such release. Another selection, filter or search is a new request on
/// the same query.
pub(crate) fn subscribe_storage_inspector(
    store: &Store,
    initial: Option<BridgeStorageInspectorRequest>,
) -> coven::ReconfigurableLiveQuery<
    Option<BridgeStorageInspectorRequest>,
    Option<BridgeStorageInspector>,
    DbError,
> {
    store
        .subscribe_reconfigurable(initial, |request| {
            coven::Maybe::try_new(request.clone(), inspector_read)
        })
        .process(|_, rows| {
            let Some((_, (release, files))) = rows else {
                return Ok(None);
            };
            inspector_of(release, files)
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
