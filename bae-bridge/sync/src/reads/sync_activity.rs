//! What the activity indicator in the app's title bar and each line of the
//! Activity panel show, each from a live read of its own: the indicator, the
//! panel's Syncing changes line, and the Uploading, Pinning, Moving to this
//! device and Downloading metadata lines.

use crate::types::{BridgeActivityRing, BridgeDownloadQueueActivity, BridgeRingLine};
use bae_bridge_shared::BridgeError;
use bae_bridge_shared::BridgeMetadataWait;
use bae_bridge_shared::{BridgeQueueWait, BridgeTransferWait};
use bae_records::records::person_download_activity::PersonDownloadState;
use bae_records::records::queued_uploads::UploadQueueHeld;
use bae_store::{at_most_one, DbError, Store};
use bae_sync_status::full_disk::FullDiskCauses;
use bae_sync_status::sync_status::fragments::CurrentSyncStatus;
use bae_views::picture_batch::PictureSending;
use coven::DownloadKind;

// Whether anything moves, the first line that does, whether a queue is
// held with its line showing, and whether metadata only waits: one row.
// Something moves while this process sends a file, the download queue downloads
// a release or people's data downloads, which it does while anyone is left to
// download and nothing makes the downloads wait. `moving_line` names the line
// the ring follows, NULL while what moves counts in no line: the first that
// holds of Uploading while a release's file is being sent and nothing holds the
// upload queue; Pinning or Moving to this device while the release downloading
// is of that kind and nothing holds the download queue; Downloading metadata
// while people's data downloads; and Syncing changes while a file is being
// sent. A queue is held while it has a wait, a line of
// its own shows (the upload batch or a download batch holds a release) and
// nothing moves.
coven::fragment!(
    TransferMovement {
        moves: bool,
        moving_line: Option<String>,
        held: bool,
        metadata_waiting: bool,
    },
    r#"
    SELECT (sending.upload_sending OR downloads.download_active_kind IS NOT NULL
            OR (people.metadata_queued AND people.metadata_wait IS NULL)) AS moves,
           CASE
               WHEN sending.release_file_sending AND uploads.upload_wait IS NULL
                   THEN 'uploading'
               WHEN downloads.download_active_kind = 'pin' AND downloads.download_wait IS NULL
                   THEN 'pinning'
               WHEN downloads.download_active_kind = 'move'
                    AND downloads.download_wait IS NULL
                   THEN 'moving_to_this_device'
               WHEN people.metadata_queued AND people.metadata_wait IS NULL
                   THEN 'downloading_metadata'
               WHEN sending.upload_sending THEN 'syncing_changes'
           END AS moving_line,
           NOT (sending.upload_sending OR downloads.download_active_kind IS NOT NULL
                OR (people.metadata_queued AND people.metadata_wait IS NULL))
               AND ((uploads.upload_wait IS NOT NULL AND batch.upload_total > 0)
                    OR (downloads.download_wait IS NOT NULL
                        AND EXISTS (SELECT 1
                                    FROM @bae_views::download_batches::DownloadBatchRelease
                                        AS batched)))
               AS held,
           people.metadata_wait IS NOT NULL AS metadata_waiting
    FROM @bae_records::records::queued_uploads::UploadQueueHeld AS uploads
    JOIN @bae_records::records::queued_uploads::UploadSending AS sending ON 1
    JOIN @bae_transfers::queue_counts::DownloadQueueHold AS downloads ON 1
    JOIN @bae_views::upload_batch::UploadBatchCounts AS batch ON 1
    JOIN @bae_records::records::person_download_activity::PersonDownloadState AS people ON 1
"#
);

// What the activity indicator shows: sync's failure, the full disk that
// stopped a write, its ring, whether it shows the pause symbol and whether
// metadata only waits, which keeps an open panel's indicator there.
// The Activity panel lists the failure and the full disk under Needs attention
// from this read too. Each line's bar is not part of it: the bar changes with
// each part a provider confirms or a download receives, and travels on the
// Activity bars' stream. The ring shows while bytes move or metadata
// downloads, not while a queue only holds work: a pass alone doesn't count,
// since one runs every half minute while idle and would blink the indicator
// for nothing.
coven::read!(
    SyncIndicatorShown
    record Option<BridgeSyncIndicator> {
        ring: Option<crate::BridgeActivityRing> =
            crate::reads::sync_activity::ring(movement.moves, movement.moving_line)?,
        held = movement.held,
        metadata_waiting = movement.metadata_waiting,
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

// Whether the panel shows its Syncing changes line: coven's sync state is
// syncing, as a pass moves or a file is sent or downloaded, or bae sends a
// picture, such as a cover's original, that coven's state leaves out.
coven::read!(
    SyncingShown
    record Option<BridgeSyncing> {
        syncing: bool = crate::reads::sync_activity::syncing(current, pictures)?,
    },
    r#"
    SELECT current.*, pictures.*
    FROM @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
    JOIN @bae_views::picture_batch::PictureSending AS pictures ON 1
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

// The Uploading line, while its batch has a release: the releases whose files
// coven was asked to upload since it last had nothing to upload, pictures
// included, a release done once coven has stored each of those files, with what holds the upload queue back and
// whether the person paused it. A cover, artist picture or avatar belongs to
// no release: it adds nothing to this line, and shows under Syncing changes,
// whose bar counts it.
coven::read!(
    UploadingLineShown { paused: bool }
    record Option<BridgeUploadQueueActivity> {
        batch,
        wait: Option<bae_bridge_shared::BridgeTransferWait> =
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

// The people the Downloading metadata line's batch holds, and how many of them
// are done.
coven::fragment!(
    ShownMetadataBatch { done: u32, total: u32 }
    record BridgeTransferBatch { done, total },
    r#"
    SELECT counts.metadata_done AS done, counts.metadata_total AS total
    FROM @bae_records::records::person_download_activity::PersonDownloadCounts AS counts
"#
);

// The Downloading metadata line, while anyone is left to download: the people
// bae has had to download data for since none was left, the share of them
// done, which the line's bar shows, and what the downloads wait for.
coven::read!(
    DownloadingMetadataLineShown { share: Option<f64> }
    record Option<BridgeMetadataActivity> {
        batch,
        share: f64 = share,
        wait: Option<bae_bridge_shared::BridgeMetadataWait> =
            crate::reads::sync_activity::metadata_wait(people)?,
    },
    r#"
    SELECT batch.*, CAST(batch.done AS REAL) / batch.total AS share, people.*
    FROM @crate::reads::sync_activity::ShownMetadataBatch AS batch
    JOIN @bae_records::records::person_download_activity::PersonDownloadState AS people ON 1
    WHERE batch.total > 0
"#
);

/// The indicator's ring while something `moves`: it fills as far as
/// `moving_line`'s bar, or turns while what moves counts in no line.
pub(crate) fn ring(
    moves: bool,
    moving_line: Option<String>,
) -> Result<Option<BridgeActivityRing>, DbError> {
    let line = moving_line
        .map(|name| match name.as_str() {
            "uploading" => Ok(BridgeRingLine::Uploading),
            "pinning" => Ok(BridgeRingLine::Pinning),
            "moving_to_this_device" => Ok(BridgeRingLine::MovingToThisDevice),
            "downloading_metadata" => Ok(BridgeRingLine::DownloadingMetadata),
            "syncing_changes" => Ok(BridgeRingLine::SyncingChanges),
            _ => Err(DbError::unreadable("the activity ring's line", &name)),
        })
        .transpose()?;
    Ok(moves.then_some(match line {
        Some(line) => BridgeActivityRing::Fills { line },
        None => BridgeActivityRing::Turns,
    }))
}

/// Sync's failure, such as being offline; `None` while sync has none.
pub(crate) fn failure(current: CurrentSyncStatus) -> Result<Option<BridgeError>, DbError> {
    Ok(current.into_snapshot()?.failure().map(BridgeError::from_core))
}

/// The full disk that stopped a write, `stopped`, while the panel lists it
/// beside sync's status.
pub(crate) fn full_disk(
    current: CurrentSyncStatus,
    stopped: Option<FullDiskCauses>,
) -> Result<Option<BridgeError>, DbError> {
    let Some(stopped) = stopped else { return Ok(None) };
    Ok(stopped.listed_beside(current)?.map(BridgeError::from_core))
}

/// Whether the Syncing changes line shows: sync is syncing, or bae sends a
/// picture.
pub(crate) fn syncing(
    current: CurrentSyncStatus,
    pictures: PictureSending,
) -> Result<bool, DbError> {
    Ok(current.into_snapshot()?.syncing() || pictures.sending())
}

pub(crate) fn upload_wait(held: UploadQueueHeld) -> Result<Option<BridgeTransferWait>, DbError> {
    Ok(held.wait()?.map(BridgeTransferWait::from_core))
}

pub(crate) fn metadata_wait(
    people: PersonDownloadState,
) -> Result<Option<BridgeMetadataWait>, DbError> {
    Ok(people.wait()?.map(BridgeMetadataWait::from_core))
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

/// Follow whether the Syncing changes line shows.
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

/// Follow the Downloading metadata line, none while nobody is left to
/// download.
pub(crate) fn subscribe_downloading_metadata_line(
    store: &Store,
) -> coven::LiveQuery<Option<BridgeMetadataActivity>, DbError> {
    store
        .subscribe(DownloadingMetadataLineShownParams {})
        .process(|rows| Ok(DownloadingMetadataLineShownRow::records(rows)?))
}

/// Follow the Pinning or the Moving to this device line, by `kind`, none while
/// its batch holds no release.
pub(crate) fn subscribe_download_line(
    store: &Store,
    kind: DownloadKind,
) -> coven::LiveQuery<Option<BridgeDownloadQueueActivity>, DbError> {
    store.subscribe(DownloadLineShownParams { kind: kind.name().to_string() }).process(|rows| {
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
