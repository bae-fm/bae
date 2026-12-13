//! What the activity indicator in the app's title bar and each line of the
//! Activity panel show, each from a live read of its own: the indicator, the
//! panel's Syncing changes line, and the Uploading, Pinning and Moving to this
//! device lines.

use crate::types::{BridgeQueueWait, BridgeUploadQueueWait};
use bae_bridge_shared::BridgeError;
use bae_records::records::queued_uploads::UploadQueueHeld;
use bae_store::{DbError, Store};
use bae_sync_status::sync_status::fragments::CurrentSyncStatus;
use bae_transfers::queue_counts::DownloadQueueHold;
use bae_transfers::{DownloadKind, QueueWait};

// Whether bytes move and whether a queue is held with its line showing: one
// row. Bytes move while this process sends a file or the download queue
// downloads a release. A queue is held while it has a wait, a line of its
// own shows (the upload batch or a download batch holds a release) and no
// bytes move.
coven::fragment!(
    TransferMovement { moving: bool, held: bool },
    r#"
    SELECT (sending.upload_sending OR downloads.download_moving) AS moving,
           NOT (sending.upload_sending OR downloads.download_moving)
               AND ((uploads.upload_wait IS NOT NULL AND batch.upload_total > 0)
                    OR (downloads.download_wait IS NOT NULL
                        AND EXISTS (SELECT 1
                                    FROM @bae_views::download_batches::DownloadBatchRelease
                                        AS batched)))
               AS held
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS uploads
    JOIN @bae_records::records::queued_uploads::UploadSending AS sending ON 1
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS downloads ON 1
    JOIN @bae_views::upload_batch::UploadBatchCounts AS batch ON 1
"#
);

// What the activity indicator shows: sync's failure, whether it spins and
// whether it shows the pause symbol. The Activity panel lists the failure
// under Needs attention from this read too. Each line's bar is not part of
// it: the bar changes with each part a provider confirms or a download
// receives, and travels on the Activity bars' stream. The indicator spins
// while bytes move, not while a queue only holds work: a pass alone doesn't
// count, since one runs every half minute while idle and would blink the
// indicator for nothing.
coven::read!(
    SyncIndicatorShown
    record Option<BridgeSyncIndicator> {
        moving = movement.moving,
        held = movement.held,
        failure: Option<bae_bridge_shared::BridgeError> =
            crate::reads::sync_activity::failure(current)?,
    },
    r#"
    SELECT current.*, movement.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
    JOIN @crate::reads::sync_activity::TransferMovement AS movement ON 1
"#
);

// Whether coven's sync state is syncing, which the panel's Syncing changes
// line shows: a pass is moving, or a file is being sent or downloaded.
coven::read!(
    SyncingShown
    record Option<BridgeSyncing> {
        syncing: bool = crate::reads::sync_activity::syncing(current)?,
    },
    r#"
    SELECT current.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
"#
);

// The releases the Uploading line's batch holds, and how many of them are
// done.
coven::fragment!(
    ShownUploadBatch { done: u32, total: u32 }
    record BridgeTransferBatch { done, total },
    r#"
    SELECT counts.upload_done AS done, counts.upload_total AS total
    FROM @bae_views::upload_batch::UploadBatchCounts AS counts
"#
);

// The releases the batch of the download line of `:kind` holds, and how many
// of them are done.
coven::fragment!(
    ShownDownloadBatch(kind: String) { done: u32, total: u32 }
    record BridgeTransferBatch { done, total },
    r#"
    SELECT counts.batch_done AS done, counts.batch_total AS total
    FROM @bae_views::download_batches::DownloadBatchCounts(kind: :kind) AS counts
"#
);

// The Uploading line, while its batch holds a release: the releases with
// files queued to upload since none had any, a release done once every file
// is stored and none is queued, with what holds the upload queue back. A
// cover, artist picture or avatar belongs to no release and counts in no
// line.
coven::read!(
    UploadingLineShown
    record Option<BridgeUploadQueueActivity> {
        batch,
        wait: Option<crate::types::BridgeUploadQueueWait> =
            crate::reads::sync_activity::upload_wait(held)?,
    },
    r#"
    SELECT batch.*, held.*
    FROM @crate::reads::sync_activity::ShownUploadBatch AS batch
    JOIN @bae_records::records::queued_uploads::UploadQueueHeld AS held ON 1
    WHERE batch.total > 0
"#
);

// The Pinning or the Moving to this device line, by `:kind`, while its batch
// holds a release: the releases queued as that kind since none of it waited
// or downloaded, with what holds the download queue back. Pins and
// moves-to-this-device share the queue, so both lines show the same hold, and
// both end in Resume, not Pause, while the person paused it.
coven::read!(
    DownloadLineShown(kind: String)
    record Option<BridgeDownloadQueueActivity> {
        batch,
        wait: Option<crate::types::BridgeQueueWait> =
            crate::reads::sync_activity::download_wait(held)?,
        paused: bool = crate::reads::sync_activity::paused(held)?,
    },
    r#"
    SELECT batch.*, held.*
    FROM @crate::reads::sync_activity::ShownDownloadBatch(kind: :kind) AS batch
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS held ON 1
    WHERE batch.total > 0
"#
);

/// Sync's failure, such as being offline; `None` while sync has none.
pub(crate) fn failure(current: CurrentSyncStatus) -> Result<Option<BridgeError>, DbError> {
    Ok(current.into_snapshot()?.failure().map(BridgeError::from_core))
}

pub(crate) fn syncing(current: CurrentSyncStatus) -> Result<bool, DbError> {
    Ok(current.into_snapshot()?.syncing())
}

pub(crate) fn upload_wait(held: UploadQueueHeld) -> Result<Option<BridgeUploadQueueWait>, DbError> {
    Ok(held.wait()?.map(BridgeUploadQueueWait::from_core))
}

pub(crate) fn download_wait(held: DownloadQueueHold) -> Result<Option<BridgeQueueWait>, DbError> {
    Ok(held.wait()?.map(BridgeQueueWait::from_core))
}

/// Whether the person paused the download queue.
pub(crate) fn paused(held: DownloadQueueHold) -> Result<bool, DbError> {
    Ok(held.wait()? == Some(QueueWait::Paused))
}

/// Follow what the activity indicator shows. Bytes arriving change none of
/// what it reads, so they send nothing.
pub(crate) fn subscribe_sync_indicator(
    store: &Store,
) -> coven::LiveQuery<BridgeSyncIndicator, DbError> {
    store.subscribe(SyncIndicatorShownParams {}).process(|rows| {
        SyncIndicatorShownRow::records(rows)?
            .ok_or_else(|| DbError::unreadable("the activity indicator", "no row"))
    })
}

/// Follow whether sync is syncing.
pub(crate) fn subscribe_syncing(store: &Store) -> coven::LiveQuery<BridgeSyncing, DbError> {
    store.subscribe(SyncingShownParams {}).process(|rows| {
        SyncingShownRow::records(rows)?
            .ok_or_else(|| DbError::unreadable("the sync status", "no row"))
    })
}

/// Follow the Uploading line, none while its batch holds no release.
pub(crate) fn subscribe_uploading_line(
    store: &Store,
) -> coven::LiveQuery<Option<BridgeUploadQueueActivity>, DbError> {
    store
        .subscribe(UploadingLineShownParams {})
        .process(|rows| Ok(UploadingLineShownRow::records(rows)?))
}

/// Follow the Pinning or the Moving to this device line, by `kind`, none while
/// its batch holds no release.
pub(crate) fn subscribe_download_line(
    store: &Store,
    kind: DownloadKind,
) -> coven::LiveQuery<Option<BridgeDownloadQueueActivity>, DbError> {
    store
        .subscribe(DownloadLineShownParams { kind: kind.key().to_string() })
        .process(|rows| Ok(DownloadLineShownRow::records(rows)?))
}

#[cfg(test)]
#[path = "sync_activity_tests.rs"]
mod tests;
