//! The streams of values core sends many times a second, each written by
//! its feed until the app cancels or drops it or the library closes: the
//! only way such values reach an app. Each function here builds a stream and
//! the feed that writes it; the handle runs the feed as the library's work.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use bae_app::AppServices;
use bae_library::CancellationToken;

use crate::keyed_values::{BridgeOutboxFeeds, KeyedValueStream, StreamValues, StreamWriter};
use crate::operation_runtime::OperationRuntime;
use crate::types::{BridgeError, BridgeFastValue, BridgeMoveToThisDeviceFeeds};

/// What a feed does to write its stream: from the library's services, lent
/// for the call, the watch it follows, and the writing that follows it.
pub(crate) type Writes =
    Box<dyn FnOnce(&AppServices) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

/// Where a feed's writes run: as the library's work, until the token it is
/// handed is cancelled, as cancelling or dropping the stream does.
pub(crate) trait RunFeed: FnOnce(CancellationToken, Writes) {}

impl<F: FnOnce(CancellationToken, Writes)> RunFeed for F {}

/// A new stream, its `writes` handed to `run`.
#[expect(
    clippy::disallowed_methods,
    reason = "the screens module builds each stream beside the feed that writes it"
)]
fn feed<Fut>(
    runtime: OperationRuntime,
    run: impl RunFeed,
    writes: impl FnOnce(&AppServices, StreamWriter) -> Fut + Send + 'static,
) -> Arc<KeyedValueStream>
where
    Fut: Future<Output = ()> + Send + 'static,
{
    let values = StreamValues::new();
    let stop = CancellationToken::new();
    let writer = StreamWriter::new(values.clone());
    run(stop.clone(), Box::new(move |services| Box::pin(writes(services, writer))));
    Arc::new(KeyedValueStream::new(values, stop, runtime))
}

/// Every release's progress in one read of a release transfer watch as its
/// stream holds it: under each release's id, the value `value` gives, and
/// nothing for a release it gives none.
fn release_transfers_held<Progress>(
    transfers: BTreeMap<String, Progress>,
    value: impl Fn(Progress) -> Option<BridgeFastValue>,
) -> HashMap<Vec<u8>, BridgeFastValue> {
    transfers
        .into_iter()
        .filter_map(|(release_id, progress)| Some((release_id.into_bytes(), value(progress)?)))
        .collect()
}

/// The files being sent together as their stream holds them: only while
/// any is being sent.
fn upload_total(transfer: bae_library::UploadTransfer) -> Option<BridgeFastValue> {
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
fn write_file_changes(writer: &StreamWriter, changes: Vec<bae_library::FileTransferChange>) {
    use bae_library::FileTransferChange;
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
    releases: &StreamWriter,
    total: &StreamWriter,
    transfers: bae_library::OutboxTransfers,
) {
    releases.reset(
        transfers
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
            .collect(),
    );
    match upload_total(transfers.total) {
        Some(value) => total.set_only(value),
        None => total.remove_only(),
    }
}

/// Two new streams written by one feed, which ends once the host has
/// cancelled or dropped both, or the library closes. Each stream is cancelled
/// on its own.
#[expect(
    clippy::disallowed_methods,
    reason = "the screens module builds each stream beside the feed that writes it"
)]
fn feed_pair<Fut>(
    runtime: OperationRuntime,
    run: impl RunFeed,
    writes: impl FnOnce(&AppServices, StreamWriter, StreamWriter) -> Fut + Send + 'static,
) -> (Arc<KeyedValueStream>, Arc<KeyedValueStream>)
where
    Fut: Future<Output = ()> + Send + 'static,
{
    let (first_values, second_values) = (StreamValues::new(), StreamValues::new());
    let (first_stop, second_stop) = (CancellationToken::new(), CancellationToken::new());
    let writers =
        (StreamWriter::new(first_values.clone()), StreamWriter::new(second_values.clone()));
    let both_cancelled = (first_stop.clone(), second_stop.clone());
    run(
        CancellationToken::new(),
        Box::new(move |services| {
            let writing = writes(services, writers.0, writers.1);
            Box::pin(async move {
                tokio::select! {
                    () = async {
                        both_cancelled.0.cancelled().await;
                        both_cancelled.1.cancelled().await;
                    } => {}
                    () = writing => {}
                }
            })
        }),
    );
    (
        Arc::new(KeyedValueStream::new(first_values, first_stop, runtime.clone())),
        Arc::new(KeyedValueStream::new(second_values, second_stop, runtime)),
    )
}

/// The streams [`AppHandle::feed_outbox_transfers`](crate::AppHandle::feed_outbox_transfers) hands out,
/// written by one read of the outbox's transfers.
pub(crate) fn outbox_transfer_feeds(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> BridgeOutboxFeeds {
    let (releases, total) = feed_pair(runtime, run, move |services, releases, total| {
        let mut transfers = services.watch_outbox_transfers();
        async move {
            while let Some(next) = transfers.next().await {
                let next = match next {
                    Ok(next) => next,
                    Err(error) => {
                        let error = BridgeError::database_query(error);
                        releases.fail(error.clone());
                        total.fail(error);
                        continue;
                    }
                };
                write_outbox_transfers(&releases, &total, next);
            }
        }
    });
    BridgeOutboxFeeds::Streams { releases, total }
}

/// The stream [`AppHandle::feed_upload_file_shares`](crate::AppHandle::feed_upload_file_shares) hands out.
pub(crate) fn upload_file_shares(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut files = services.watch_upload_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    })
}

/// The stream [`AppHandle::feed_pin_file_shares`](crate::AppHandle::feed_pin_file_shares) hands out.
pub(crate) fn pin_file_shares(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut files = services.watch_pin_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    })
}

/// The stream [`AppHandle::feed_activity_bars`](crate::AppHandle::feed_activity_bars) hands out.
/// Each line's bar comes from the line's own watch.
pub(crate) fn activity_bars(runtime: OperationRuntime, run: impl RunFeed) -> Arc<KeyedValueStream> {
    use crate::types::BridgeActivityLine;
    use bae_transfers::DownloadKind;
    feed(runtime, run, move |services, writer| {
        let mut uploads = services.watch_upload_bar();
        let mut pins = services.watch_download_bar(DownloadKind::Pin);
        let mut moves = services.watch_download_bar(DownloadKind::MoveToThisDevice);
        async move {
            tokio::join!(
                async {
                    while let Some(read) = uploads.next().await {
                        write_activity_bar(&writer, BridgeActivityLine::Uploads, read);
                    }
                },
                async {
                    while let Some(read) = pins.next().await {
                        write_activity_bar(&writer, BridgeActivityLine::Pins, read);
                    }
                },
                async {
                    while let Some(read) = moves.next().await {
                        write_activity_bar(&writer, BridgeActivityLine::MovingToThisDevice, read);
                    }
                },
            );
        }
    })
}

/// Write one line's bar under the line's key from the line's latest read. A
/// failed read takes the line's bar from the stream and tells the stream's
/// puller the error; the line's next read writes the bar again.
fn write_activity_bar(
    writer: &StreamWriter,
    line: crate::types::BridgeActivityLine,
    read: Result<f64, bae_store::DbError>,
) {
    let key = line.stream_key();
    match read {
        Ok(fraction) => writer.set(key, BridgeFastValue::BatchShare { fraction }),
        Err(error) => writer.remove_and_fail(&key, BridgeError::database_query(error)),
    }
}

/// A download as the pins' stream holds it: its progress if it is a pin,
/// else nothing.
fn pin_value(transfer: bae_transfers::DownloadTransfer) -> Option<BridgeFastValue> {
    match transfer {
        bae_transfers::DownloadTransfer::Pin(progress) => Some(BridgeFastValue::Download {
            progress: crate::types::BridgeDownloadTransferProgress::from_core(progress),
        }),
        bae_transfers::DownloadTransfer::MoveToThisDevice(_) => None,
    }
}

/// The stream [`AppHandle::feed_download_transfers`](crate::AppHandle::feed_download_transfers) hands out.
pub(crate) fn download_transfers(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut transfers = services.watch_download_transfers();
        async move {
            while let Some(downloads) = transfers.next().await {
                writer.reset(release_transfers_held(downloads, pin_value));
            }
        }
    })
}

/// Write the current move's release and file progress under their own keys.
fn write_move_to_this_device_transfers(
    releases: &StreamWriter,
    files: &StreamWriter,
    transfers: bae_transfers::MoveToThisDeviceTransfers,
) {
    files.reset(file_shares_held(transfers.files));
    releases.reset(release_transfers_held(transfers.releases, |progress| {
        Some(BridgeFastValue::MoveToThisDevice {
            progress: crate::types::BridgeMoveToThisDeviceProgress::from_core(progress),
        })
    }));
}

/// The pair of streams [`AppHandle::feed_move_to_this_device_transfers`](crate::AppHandle::feed_move_to_this_device_transfers) hands out.
pub(crate) fn move_to_this_device_transfers(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> BridgeMoveToThisDeviceFeeds {
    let (releases, files) = feed_pair(runtime, run, move |services, releases, files| {
        let mut transfers = services.watch_download_transfers();
        async move {
            while let Some(moves) = transfers.next_moves_to_this_device().await {
                write_move_to_this_device_transfers(&releases, &files, moves);
            }
        }
    });
    BridgeMoveToThisDeviceFeeds::Streams { releases, files }
}

/// The stream [`AppHandle::feed_playback_positions`](crate::AppHandle::feed_playback_positions) hands out.
pub(crate) fn playback_positions(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut positions = services.subscribe_playback_positions();
        async move {
            loop {
                write_track_position(&writer, &positions.positions());
                if positions.changed().await.is_err() {
                    return;
                }
            }
        }
    })
}

/// The stream [`AppHandle::feed_track_buffered`](crate::AppHandle::feed_track_buffered) hands out.
pub(crate) fn track_buffered(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut buffered = services.follow_track_buffered();
        async move {
            while let Some(held) = buffered.next().await {
                writer.reset_resting(track_buffered_held(held), |_, value| {
                    track_is_fully_buffered(value)
                });
            }
        }
    })
}

#[cfg(desktop)]
/// The stream [`AppHandle::feed_preview_position`](crate::AppHandle::feed_preview_position) hands out.
pub(crate) fn preview_position(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut positions = services.subscribe_playback_positions();
        async move {
            loop {
                let held = positions.positions();
                match held.preview {
                    Some(position) => writer.set_only(BridgeFastValue::PreviewPosition {
                        position: crate::types::BridgePreviewPosition::from_core(position),
                    }),
                    None => writer.remove_only(),
                }
                if positions.changed().await.is_err() {
                    return;
                }
            }
        }
    })
}

#[cfg(desktop)]
/// The stream [`AppHandle::feed_import_percents`](crate::AppHandle::feed_import_percents) hands out.
pub(crate) fn import_percents(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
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
    })
}

// Gated on the target, not on `desktop`: bae-library gates `mod export` itself on
// the target.
#[cfg(desktop)]
/// The stream [`AppHandle::feed_export_percents`](crate::AppHandle::feed_export_percents) hands out.
pub(crate) fn export_percents(
    runtime: OperationRuntime,
    run: impl RunFeed,
) -> Arc<KeyedValueStream> {
    feed(runtime, run, move |services, writer| {
        let mut transfers = services.watch_output_transfers();
        async move {
            while let Some(exports) = transfers.next().await {
                writer.reset(release_transfers_held(exports, |percent| {
                    Some(BridgeFastValue::ExportPercent { percent })
                }));
            }
        }
    })
}

/// Write each position the audio output reports for the playing track. A
/// paused or loading track's position does not change, so the stream marks it
/// as at rest.
fn write_track_position(writer: &StreamWriter, positions: &bae_playback::PlaybackPositions) {
    writer.reset_resting(track_position_held(positions), |_, _| !positions.playing);
}

/// Answers what the stream holds for the playing track: its position under
/// its track's key, or nothing while no track has a position.
fn track_position_held(
    positions: &bae_playback::PlaybackPositions,
) -> HashMap<Vec<u8>, BridgeFastValue> {
    positions
        .library
        .clone()
        .map(|position| {
            (
                position.track_id.clone().into_bytes(),
                BridgeFastValue::TrackPosition {
                    position: crate::types::BridgeTrackPosition::from_core(position),
                },
            )
        })
        .into_iter()
        .collect()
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

/// Whether `value` is a track held from its start to its end in one stretch,
/// which no longer changes.
fn track_is_fully_buffered(value: &BridgeFastValue) -> bool {
    matches!(
        value,
        BridgeFastValue::TrackBuffered { buffered }
            if matches!(buffered.ranges.as_slice(), [span] if span.start == 0.0 && span.end == 1.0)
    )
}

#[cfg(test)]
#[path = "streams_tests.rs"]
mod tests;
