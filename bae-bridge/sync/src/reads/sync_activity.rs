//! What the activity indicator in the app's title bar and each line of the
//! Activity panel show, each from a live read of its own: the indicator, the
//! panel's Syncing changes line, and the Uploading, Pinning and Moving to this
//! device lines.

use crate::types::BridgeDownloadQueueActivity;
use bae_bridge_shared::BridgeError;
use bae_bridge_shared::{BridgeQueueWait, BridgeUploadQueueWait};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::records::queued_uploads::UploadQueueHeld;
use bae_store::{at_most_one, DbError, Store};
use bae_sync_status::full_disk::FullDiskCauses;
use bae_sync_status::sync_status::fragments::CurrentSyncStatus;
use bae_transfers::DownloadKind;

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

// What the activity indicator shows: sync's failure, the full disk that
// stopped a write, whether it spins and whether it shows the pause symbol.
// The Activity panel lists the failure and the full disk under Needs attention
// from this read too. Each line's bar is not part of it: the bar changes with
// each part a provider confirms or a download receives, and travels on the
// Activity bars' stream. The indicator spins while bytes move, not while a
// queue only holds work: a pass alone doesn't count, since one runs every half
// minute while idle and would blink the indicator for nothing.
coven::read!(
    SyncIndicatorShown
    record Option<BridgeSyncIndicator> {
        moving = movement.moving,
        held = movement.held,
        failure: Option<bae_bridge_shared::BridgeError> =
            crate::reads::sync_activity::failure(current)?,
        full_disk: Option<bae_bridge_shared::BridgeError> =
            crate::reads::sync_activity::full_disk(current, stopped)?,
    },
    r#"
    SELECT current.*, movement.*, stopped.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
    JOIN @crate::reads::sync_activity::TransferMovement AS movement ON 1
    LEFT JOIN @bae_sync_status::full_disk::FullDiskCauses AS stopped ON 1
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
// is stored and none is queued, with what holds the upload queue back and
// whether the person paused it. A cover, artist picture or avatar belongs to
// no release and counts in no line.
coven::read!(
    UploadingLineShown { paused: bool }
    record Option<BridgeUploadQueueActivity> {
        batch,
        wait: Option<bae_bridge_shared::BridgeUploadQueueWait> =
            crate::reads::sync_activity::upload_wait(held)?,
        paused,
    },
    r#"
    SELECT batch.*, held.*, held.upload_paused AS paused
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
    DownloadLineShown(kind: String) { paused: bool },
    r#"
    SELECT batch.*, held.*, held.download_paused AS paused
    FROM @crate::reads::sync_activity::ShownDownloadBatch(kind: :kind) AS batch
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS held ON 1
    WHERE batch.total > 0
"#
);

/// Sync's failure, such as being offline; `None` while sync has none.
pub(crate) fn failure(current: CurrentSyncStatus) -> Result<Option<BridgeError>, DbError> {
    Ok(current.into_snapshot()?.failure().map(BridgeError::from_core))
}

/// The full disk that stopped a write, `stopped`; `None` while there is none,
/// and while sync's own failure is a full disk, which says the same.
pub(crate) fn full_disk(
    current: CurrentSyncStatus,
    stopped: Option<FullDiskCauses>,
) -> Result<Option<BridgeError>, DbError> {
    let Some(stopped) = stopped else { return Ok(None) };
    let sync_says_so = current.into_snapshot()?.failure().is_some_and(|failure| {
        let UiError::Diagnostic { category, .. } = failure;
        category == UiErrorCategory::DiskFull
    });
    Ok((!sync_says_so).then(|| BridgeError::from_core(stopped.into_error())))
}

pub(crate) fn syncing(current: CurrentSyncStatus) -> Result<bool, DbError> {
    Ok(current.into_snapshot()?.syncing())
}

pub(crate) fn upload_wait(held: UploadQueueHeld) -> Result<Option<BridgeUploadQueueWait>, DbError> {
    Ok(held.wait()?.map(BridgeUploadQueueWait::from_core))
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
    store.subscribe(DownloadLineShownParams { kind: kind.key().to_string() }).process(|rows| {
        at_most_one::<DownloadLineShownParams, _>(rows)?
            .map(|row| {
                Ok(BridgeDownloadQueueActivity {
                    batch: row.batch.record()?,
                    wait: row.held.wait()?.map(BridgeQueueWait::from_core),
                    paused: row.paused,
                })
            })
            .transpose()
    })
}

#[cfg(test)]
#[path = "sync_activity_tests.rs"]
mod tests;
