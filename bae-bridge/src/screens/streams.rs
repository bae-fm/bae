//! The streams of values core sends many times a second, each written by
//! its feed until the app cancels or drops it or the library closes: the
//! only way such values reach an app. Each function here builds a stream and
//! the feed that writes it; the handle runs the feed as the library's work.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::AppServices;
use bae_store::live_results::{Counted, Undelivered};

use crate::types::{
    BridgeFastValue, BridgeFastValueChange, BridgeMoveToThisDeviceFeeds, BridgeOutboxFeeds,
};
use bae_bridge_shared::fast_value_stream::{feed, feed_pair, StreamPulls, StreamWriter, Writes};
use bae_bridge_shared::BridgeError;
use bae_bridge_shared::OperationRuntime;

/// The keyed values a feed writes and the app pulls.
#[derive(uniffi::Object)]
pub struct FastValueStream {
    pulls: StreamPulls<BridgeFastValue>,
}

impl FastValueStream {
    pub(crate) fn over(pulls: StreamPulls<BridgeFastValue>) -> Arc<Self> {
        Arc::new(Self { pulls })
    }
}

#[cfg(test)]
impl FastValueStream {
    pub fn latest(&self, key: Vec<u8>) -> Option<BridgeFastValue> {
        self.pulls.latest(&key)
    }

    pub fn written(&self) -> Vec<BridgeFastValueChange> {
        self.pulls.written().into_iter().map(BridgeFastValueChange::from).collect()
    }
}

#[uniffi::export]
impl FastValueStream {
    /// Cancel the feed and remove every value from the stream.
    pub fn cancel(&self) {
        self.pulls.cancel();
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl FastValueStream {
    /// Wait for the keys whose latest value the app has yet to pull. The
    /// stream sends a key's first value and its removal immediately, and
    /// sends updates to that key at most once every quarter second. A failed
    /// read clears its keys before the stream reports the failure. On
    /// cancellation the stream reports which keys went away, then answers
    /// subsequent pulls with a cancellation error.
    pub async fn next(self: Arc<Self>) -> Result<Vec<BridgeFastValueChange>, BridgeError> {
        let changes = self.pulls.pull("FastValueStream.next").await?;
        Ok(changes.into_iter().map(BridgeFastValueChange::from).collect())
    }
}

/// A delivery of transfer progress, keyed by release id.
fn release_transfers_held<Progress>(
    transfers: BTreeMap<String, Progress>,
    value: impl Fn(Progress) -> BridgeFastValue,
) -> HashMap<Vec<u8>, BridgeFastValue> {
    transfers
        .into_iter()
        .map(|(release_id, progress)| (release_id.into_bytes(), value(progress)))
        .collect()
}

/// The files being sent together as their stream holds them: only while
/// any is being sent.
fn upload_total(transfer: bae_transfers::UploadTransfer) -> Option<BridgeFastValue> {
    transfer.bar.is_some().then(|| BridgeFastValue::UploadTotal {
        transfer: crate::types::BridgeUploadTransfer::from_core(transfer),
    })
}

/// The key a file uses in a stream of file shares.
fn file_share_key(file: coven::FileId) -> Vec<u8> {
    file.to_string().into_bytes()
}

/// One file's share, under the same key for a batch and a single update.
fn file_share_entry(file: coven::FileId, fraction: f64) -> (Vec<u8>, BridgeFastValue) {
    (file_share_key(file), BridgeFastValue::FileShare { fraction })
}

/// A delivery of every file's share.
fn file_shares_held(shares: BTreeMap<coven::FileId, f64>) -> HashMap<Vec<u8>, BridgeFastValue> {
    shares.into_iter().map(|(file, fraction)| file_share_entry(file, fraction)).collect()
}

/// Write each batch of a file transfer watch, keyed by file id.
fn write_file_changes(
    writer: &StreamWriter<BridgeFastValue>,
    changes: Vec<bae_transfers::FileTransferChange>,
) {
    use bae_transfers::FileTransferChange;
    for change in changes {
        match change {
            FileTransferChange::Updated { file, fraction } => {
                let (key, value) = file_share_entry(file, fraction);
                writer.set(key, value);
            }
            FileTransferChange::Removed { file } => writer.remove(&file_share_key(file)),
            FileTransferChange::Reset(files) => writer.reset(file_shares_held(files)),
        }
    }
}

/// Write one delivery of the outbox's transfers: every release's into the
/// releases' stream, which then names no other release, and the files being
/// sent together into the total's stream.
fn write_outbox_transfers(
    releases: &StreamWriter<BridgeFastValue>,
    total: &StreamWriter<BridgeFastValue>,
    transfers: bae_transfers::OutboxTransfers,
    count: Option<&Undelivered>,
) {
    let held = transfers
        .releases
        .into_iter()
        .map(|(release_id, transfer)| {
            (
                release_id.into_bytes(),
                BridgeFastValue::ReleaseUpload {
                    transfer: crate::types::BridgeReleaseUploadTransfer::from_core(transfer),
                },
            )
        })
        .collect();
    releases.deliver(count, |writes| writes.reset(held));
    total.deliver(count, |writes| match upload_total(transfers.total) {
        Some(value) => writes.set_only(value),
        None => writes.remove_only(),
    });
}

/// The streams [`AppHandle::feed_outbox_transfers`](crate::AppHandle::feed_outbox_transfers) hands out,
/// written by one read of the outbox's transfers.
pub(crate) fn outbox_transfer_feeds(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> BridgeOutboxFeeds {
    let (releases, total) = feed_pair(runtime, run, move |services, releases, total| {
        let mut transfers = services.watch_outbox_transfers();
        async move {
            while let Some(Counted { value: next, count }) = transfers.next_counted().await {
                let next = match next {
                    Ok(next) => next,
                    Err(error) => {
                        let error = BridgeError::database_query(error);
                        releases.fail(error.clone(), count.as_ref());
                        total.fail(error, count.as_ref());
                        continue;
                    }
                };
                write_outbox_transfers(&releases, &total, next, count.as_ref());
            }
        }
    });
    BridgeOutboxFeeds::Streams {
        releases: FastValueStream::over(releases),
        total: FastValueStream::over(total),
    }
}

/// The stream [`AppHandle::feed_upload_file_shares`](crate::AppHandle::feed_upload_file_shares) hands out.
pub(crate) fn upload_file_shares(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut files = services.watch_upload_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    }))
}

/// The stream [`AppHandle::feed_pin_file_shares`](crate::AppHandle::feed_pin_file_shares) hands out.
pub(crate) fn pin_file_shares(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut files = services.watch_pin_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    }))
}

/// The stream [`AppHandle::feed_activity_bars`](crate::AppHandle::feed_activity_bars) hands out.
pub(crate) fn activity_bars(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut bars = services.watch_activity_bars();
        async move {
            while let Some(change) = bars.next_counted().await {
                write_activity_bar(&writer, change);
            }
        }
    }))
}

/// Write one line's bar under the line's key. A failed read takes the line's
/// bar from the stream and tells the stream's puller the error; the line's
/// next read writes the bar again.
fn write_activity_bar(
    writer: &StreamWriter<BridgeFastValue>,
    change: Counted<bae_app_base::ActivityBarChange>,
) {
    use crate::types::BridgeActivityLine;
    let Counted { value: change, count } = change;
    let line = match change.line {
        bae_app_base::ActivityLine::Uploads => BridgeActivityLine::Uploads,
        bae_app_base::ActivityLine::Pins => BridgeActivityLine::Pins,
        bae_app_base::ActivityLine::MovingToThisDevice => BridgeActivityLine::MovingToThisDevice,
    };
    let key = line.stream_key();
    match change.bar {
        Ok(fraction) => writer.deliver(count.as_ref(), |writes| {
            writes.set(key, BridgeFastValue::BatchShare { fraction })
        }),
        Err(error) => {
            writer.remove_and_fail(&key, BridgeError::database_query(error), count.as_ref())
        }
    }
}

fn pin_value(progress: bae_transfers::DownloadTransferProgress) -> BridgeFastValue {
    BridgeFastValue::Download {
        progress: crate::types::BridgeDownloadTransferProgress::from_core(progress),
    }
}

/// The stream [`AppHandle::feed_download_transfers`](crate::AppHandle::feed_download_transfers) hands out.
pub(crate) fn download_transfers(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut transfers = services.watch_download_transfers();
        async move {
            while let Some(downloads) = transfers.next_pins().await {
                writer.reset(release_transfers_held(downloads, pin_value));
            }
        }
    }))
}

/// Write the current move's release and file progress under their own keys.
fn write_move_to_this_device_transfers(
    releases: &StreamWriter<BridgeFastValue>,
    files: &StreamWriter<BridgeFastValue>,
    transfers: bae_transfers::MoveToThisDeviceTransfers,
) {
    files.reset(file_shares_held(transfers.files));
    releases.reset(release_transfers_held(transfers.releases, |progress| {
        BridgeFastValue::MoveToThisDevice {
            progress: crate::types::BridgeMoveToThisDeviceProgress::from_core(progress),
        }
    }));
}

/// The pair of streams [`AppHandle::feed_move_to_this_device_transfers`](crate::AppHandle::feed_move_to_this_device_transfers) hands out.
pub(crate) fn move_to_this_device_transfers(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> BridgeMoveToThisDeviceFeeds {
    let (releases, files) = feed_pair(runtime, run, move |services, releases, files| {
        let mut transfers = services.watch_download_transfers();
        async move {
            while let Some(moves) = transfers.next_moves_to_this_device().await {
                write_move_to_this_device_transfers(&releases, &files, moves);
            }
        }
    });
    BridgeMoveToThisDeviceFeeds::Streams {
        releases: FastValueStream::over(releases),
        files: FastValueStream::over(files),
    }
}

/// The stream [`AppHandle::feed_track_buffered`](crate::AppHandle::feed_track_buffered) hands out.
pub(crate) fn track_buffered(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut buffered = services.follow_track_buffered();
        async move {
            while let Some(held) = buffered.next().await {
                writer.reset(track_buffered_held(held));
            }
        }
    }))
}

#[cfg(desktop)]
/// The stream [`AppHandle::feed_import_percents`](crate::AppHandle::feed_import_percents) hands out.
pub(crate) fn import_percents(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut percents = services.watch_import_percents();
        async move {
            loop {
                let held: HashMap<Vec<u8>, BridgeFastValue> = percents
                    .percents()
                    .iter()
                    .map(|(key, percent)| {
                        (
                            key.as_bytes().to_vec(),
                            BridgeFastValue::ImportPercent { percent: *percent },
                        )
                    })
                    .collect();
                writer.reset(held);
                if percents.changed().await.is_err() {
                    return;
                }
            }
        }
    }))
}

// Gated on the target, not on `desktop`: bae-transfers gates `mod export` itself on
// the target.
#[cfg(desktop)]
/// The stream [`AppHandle::feed_export_percents`](crate::AppHandle::feed_export_percents) hands out.
pub(crate) fn export_percents(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<AppServices>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut transfers = services.watch_output_transfers();
        async move {
            while let Some(exports) = transfers.next().await {
                writer.reset(release_transfers_held(exports, |percent| {
                    BridgeFastValue::ExportPercent { percent }
                }));
            }
        }
    }))
}

/// The playing track's held stretches as their stream holds them: under its
/// track's key, or nothing while no track plays.
fn track_buffered_held(
    buffered: Option<bae_playback::TrackBuffered>,
) -> HashMap<Vec<u8>, BridgeFastValue> {
    buffered
        .map(|buffered| {
            (
                buffered.track_id.into_bytes(),
                BridgeFastValue::TrackBuffered {
                    buffered: crate::types::BridgeTrackBuffered {
                        ranges: buffered
                            .ranges
                            .into_iter()
                            .map(crate::types::BridgeTrackSpan::from_core)
                            .collect(),
                    },
                },
            )
        })
        .into_iter()
        .collect()
}

#[cfg(test)]
#[path = "streams_tests.rs"]
mod tests;
