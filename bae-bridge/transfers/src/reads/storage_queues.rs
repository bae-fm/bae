//! The transfer queues the Storage Manager shows, each one live read: a value
//! while the queue holds work and none otherwise.

use bae_store::{DbError, Store};

// What holds the upload queue back and whether the person paused it, in a row
// while the queue holds a file and none otherwise.
coven::read!(
    StorageUploadQueue { paused: bool }
    record Option<BridgeUploadQueueRun> {
        wait: Option<crate::types::BridgeUploadQueueWait> =
            crate::reads::storage_queues::upload_wait(held)?,
        paused,
    },
    r#"
    SELECT held.*, held.upload_paused AS paused
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS held
    WHERE held.upload_queued
"#
);

// What holds the download queue back, whether the person paused it and the
// release it runs, in a row while the queue holds an entry waiting or running
// and none otherwise.
coven::read!(
    StorageDownloadQueue { paused: bool }
    record Option<BridgeReleaseQueueRun> {
        wait: Option<crate::types::BridgeQueueWait> =
            crate::reads::storage_queues::download_wait(work)?,
        paused,
        active: Option<String> = crate::reads::storage_queues::download_active(work),
    },
    r#"
    SELECT work.*, work.download_paused AS paused
    FROM @bae_transfers::queue_counts::DownloadQueueWork AS work
    WHERE work.download_working
"#
);

// What holds the export and save queue back, whether the person paused it and
// the release it runs, in a row while the queue holds an entry waiting or
// running and none otherwise.
coven::read!(
    StorageOutputQueue { paused: bool }
    record Option<BridgeReleaseQueueRun> {
        wait: Option<crate::types::BridgeQueueWait> =
            crate::reads::storage_queues::output_wait(work),
        paused,
        active: Option<String> = crate::reads::storage_queues::output_active(work),
    },
    r#"
    SELECT work.*, work.output_paused AS paused
    FROM @bae_transfers::queue_counts::OutputQueueWork AS work
    WHERE work.output_working
"#
);

/// What holds the upload queue back, as the app words it.
pub(crate) fn upload_wait(
    held: bae_records::records::queued_uploads::UploadQueueHeld,
) -> Result<Option<crate::types::BridgeUploadQueueWait>, DbError> {
    Ok(held.wait()?.map(crate::types::BridgeUploadQueueWait::from_core))
}

/// What holds the download queue back.
pub(crate) fn download_wait(
    work: bae_transfers::queue_counts::DownloadQueueWork,
) -> Result<Option<crate::types::BridgeQueueWait>, DbError> {
    Ok(work.wait()?.map(crate::types::BridgeQueueWait::from_core))
}

/// The release the download queue runs.
pub(crate) fn download_active(
    work: bae_transfers::queue_counts::DownloadQueueWork,
) -> Option<String> {
    work.active_release().map(str::to_string)
}

/// What holds the export and save queue back.
pub(crate) fn output_wait(
    work: bae_transfers::queue_counts::OutputQueueWork,
) -> Option<crate::types::BridgeQueueWait> {
    work.wait().map(crate::types::BridgeQueueWait::from_core)
}

/// The release the export and save queue runs.
pub(crate) fn output_active(work: bae_transfers::queue_counts::OutputQueueWork) -> Option<String> {
    work.active_release().map(str::to_string)
}

/// Follow the upload queue: a value while it holds a file.
pub(crate) fn subscribe_upload_queue(
    store: &Store,
) -> coven::LiveQuery<Option<BridgeUploadQueueRun>, DbError> {
    store
        .subscribe(StorageUploadQueueParams {})
        .process(|rows| Ok(StorageUploadQueueRow::records(rows)?))
}

/// Follow the download queue: a value while it holds an entry waiting or
/// running.
pub(crate) fn subscribe_download_queue(
    store: &Store,
) -> coven::LiveQuery<Option<BridgeReleaseQueueRun>, DbError> {
    store
        .subscribe(StorageDownloadQueueParams {})
        .process(|rows| Ok(StorageDownloadQueueRow::records(rows)?))
}

/// Follow the export and save queue: a value while it holds an entry waiting
/// or running.
pub(crate) fn subscribe_output_queue(
    store: &Store,
) -> coven::LiveQuery<Option<BridgeReleaseQueueRun>, DbError> {
    store
        .subscribe(StorageOutputQueueParams {})
        .process(|rows| Ok(StorageOutputQueueRow::records(rows)?))
}

#[cfg(test)]
#[path = "storage_queues_tests.rs"]
mod tests;
