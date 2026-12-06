//! What the activity indicator in the app's title bar and each line of the
//! Activity panel show, each from a live query of its own: the indicator, the
//! panel's Syncing changes line, and the Uploading, Pinning and Moving to this
//! device lines.

use super::*;
use bae_diagnostics::UiError;
use bae_transfers::{DownloadKind, QueueWait};

/// What the activity indicator shows: sync's failure, whether it spins and
/// whether it shows the pause symbol. The Activity panel lists the failure
/// under Needs attention from this read too. Each line's bar is not part of
/// it: the bar changes with each part a provider confirms or a download
/// receives, and travels on the Activity bars' stream.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncIndicator {
    /// Sync's failure, such as being offline: the indicator shows a warning
    /// while it exists, and the panel lists it under Needs attention.
    pub failure: Option<UiError>,
    /// Bytes are moving: this process is sending a file, a cover or picture
    /// among them, or the download queue is downloading a release. The
    /// indicator spins while they do, not while a queue only holds work. A
    /// pass alone doesn't count: one runs every half minute while idle, and
    /// would blink the indicator for nothing.
    pub moving: bool,
    /// A queue is held and no bytes move: a line shows what holds its queue
    /// in its count's place, whatever holds it (a pause, the network, a
    /// metered network, a retry's time). The indicator shows a pause symbol
    /// while it does, so the hold stays in reach. A queue holds nothing back
    /// with no line to say so.
    pub held: bool,
}

/// The releases a transfer line's batch holds, and how many of them are
/// done. A batch is the releases its line has held since the line last had
/// none waiting or moving, so its total only grows until it starts over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferBatch {
    pub done: u32,
    pub total: u32,
}

/// The Uploading line: the releases with files queued to upload since none
/// had any, a release done once every file is stored and none is queued. A
/// cover, artist picture or avatar belongs to no release and counts in no
/// line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadQueueActivity {
    pub batch: TransferBatch,
    /// What holds the upload queue back, shown in place of the count. The
    /// line ends in Resume, not Pause, while the person paused the queue.
    pub wait: Option<bae_records::UploadQueueWait>,
}

/// The Pinning or the Moving to this device line: the releases queued as that
/// kind since none of it waited or downloaded. A pin is done once no pin entry
/// of it is in the queue and every file is pinned; a move-to-this-device once
/// no move-to-this-device entry of it is in the queue and it is no longer
/// stored in the cloud.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadQueueActivity {
    pub batch: TransferBatch,
    /// What holds the download queue back, shown in place of the count. Pins
    /// and moves-to-this-device share the queue, so both lines show the same hold.
    pub wait: Option<QueueWait>,
}

impl DownloadQueueActivity {
    /// The person paused the download queue: the line ends in Resume, not
    /// Pause. Pins and moves-to-this-device share the queue, so both lines say so.
    pub fn paused(&self) -> bool {
        self.wait == Some(QueueWait::Paused)
    }
}

#[cfg(test)]
#[path = "sync_activity_tests.rs"]
pub(crate) mod tests;

// The Uploading line's batch: the releases it holds, and how many of them are
// done (every file stored and none queued). The bytes the files move are not
// read, so a confirmed part reruns nothing.
coven::fragment!(
    UploadBatchCounts { upload_total: u32, upload_done: u32 },
    r#"
    SELECT (SELECT COUNT(*) FROM upload_batch) AS upload_total,
           (SELECT COUNT(*)
            FROM upload_batch AS batch
            CROSS JOIN @bae_records::release_storage::ReleaseStorage AS storage
                ON storage.release_id = batch.release_id
            WHERE storage.stored = 1 AND storage.queued_count = 0) AS upload_done
"#
);

// The batch of the download line of `:kind`: the releases it holds, and how
// many of them are done.
coven::fragment!(
    DownloadBatchCounts(kind: String) { batch_total: u32, batch_done: u32 },
    r#"
    SELECT COUNT(*) AS batch_total,
           COUNT(*) FILTER (WHERE batched.done) AS batch_done
    FROM @crate::download_batches::DownloadBatchRelease AS batched
    WHERE batched.kind = :kind
"#
);

// Whether bytes move and whether a queue is held with its line showing: one
// row. Bytes move while this process sends a file or the download queue
// downloads a release. A queue is held while it has a wait, a line of its
// own shows (the upload batch or a download batch holds a release) and no
// bytes move.
coven::fragment!(
    TransferMovement { moving: bool, held: bool },
    r#"
    SELECT (EXISTS (SELECT 1 FROM coven_sending) OR downloads.download_moving) AS moving,
           NOT (EXISTS (SELECT 1 FROM coven_sending) OR downloads.download_moving)
               AND ((uploads.upload_wait IS NOT NULL
                     AND EXISTS (SELECT 1 FROM upload_batch))
                    OR (downloads.download_wait IS NOT NULL
                        AND EXISTS (SELECT 1
                                    FROM @crate::download_batches::DownloadBatchRelease AS batched)))
               AS held
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS uploads
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS downloads ON 1
"#
);

// The activity indicator: sync's state and the transfers' movement, one row.
coven::read!(
    writer SyncIndicatorRead,
    r#"
    SELECT current.*, movement.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
    JOIN @crate::sync_activity::TransferMovement AS movement ON 1
"#
);

// The Uploading line, while its batch holds a release, with what holds the
// upload queue.
coven::read!(
    writer UploadingLine,
    r#"
    SELECT batch.*, held.*
    FROM @crate::sync_activity::UploadBatchCounts AS batch
    JOIN @bae_records::records::queued_uploads::UploadQueueHeld AS held ON 1
    WHERE batch.upload_total > 0
"#
);

// The Pinning or the Moving to this device line, by `:kind`, while its batch
// holds a release, with what holds the download queue.
coven::read!(
    writer DownloadLine(kind: String),
    r#"
    SELECT batch.*, held.*
    FROM @crate::sync_activity::DownloadBatchCounts(kind: :kind) AS batch
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS held ON 1
    WHERE batch.batch_total > 0
"#
);

impl LibraryViews {
    /// Follow what the activity indicator shows: one live query of coven's
    /// sync state joined to the library's rows. Bytes moving change none of
    /// what it reads, so they send nothing.
    pub fn subscribe_sync_indicator(
        &self,
    ) -> bae_store::live_results::LiveResults<coven::LiveQuery<SyncIndicator, bae_store::DbError>>
    {
        self.store.results(self.store.subscribe_row(SyncIndicatorReadParams {}).process(
            |SyncIndicatorReadRow { current, movement }| {
                Ok(SyncIndicator {
                    failure: current.into_snapshot()?.failure(),
                    moving: movement.moving,
                    held: movement.held,
                })
            },
        ))
    }

    /// Follow whether coven's sync state is syncing, which the panel's
    /// Syncing changes line shows: a pass is moving, or a file is being sent
    /// or downloaded.
    pub fn subscribe_syncing(
        &self,
    ) -> bae_store::live_results::LiveResults<coven::LiveQuery<bool, bae_store::DbError>> {
        self.store.results(
            bae_sync_status::subscribe_sync_status(&self.store)
                .process(|status| Ok(status.syncing())),
        )
    }

    /// Follow the Uploading line, none while its batch holds no release.
    pub fn subscribe_uploading_line(
        &self,
    ) -> bae_store::live_results::LiveResults<
        coven::LiveQuery<Option<UploadQueueActivity>, bae_store::DbError>,
    > {
        self.store.results(self.store.subscribe_optional(UploadingLineParams {}).process(|row| {
            row.map(|UploadingLineRow { batch, held }| {
                Ok(UploadQueueActivity {
                    batch: TransferBatch { done: batch.upload_done, total: batch.upload_total },
                    wait: held.wait()?,
                })
            })
            .transpose()
        }))
    }

    /// Follow the Pinning line, none while its batch holds no release.
    pub fn subscribe_pinning_line(
        &self,
    ) -> bae_store::live_results::LiveResults<
        coven::LiveQuery<Option<DownloadQueueActivity>, bae_store::DbError>,
    > {
        self.subscribe_download_line(DownloadKind::Pin)
    }

    /// Follow the Moving to this device line, none while its batch holds no
    /// release.
    pub fn subscribe_moving_to_this_device_line(
        &self,
    ) -> bae_store::live_results::LiveResults<
        coven::LiveQuery<Option<DownloadQueueActivity>, bae_store::DbError>,
    > {
        self.subscribe_download_line(DownloadKind::MoveToThisDevice)
    }

    fn subscribe_download_line(
        &self,
        kind: DownloadKind,
    ) -> bae_store::live_results::LiveResults<
        coven::LiveQuery<Option<DownloadQueueActivity>, bae_store::DbError>,
    > {
        let params = DownloadLineParams { kind: kind.key().to_string() };
        self.store.results(self.store.subscribe_optional(params).process(|row| {
            row.map(|DownloadLineRow { batch, held }| {
                Ok(DownloadQueueActivity {
                    batch: TransferBatch { done: batch.batch_done, total: batch.batch_total },
                    wait: held.wait()?,
                })
            })
            .transpose()
        }))
    }
}
