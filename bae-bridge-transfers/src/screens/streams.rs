//! The streams of the values core sends many times a second about transfers,
//! each written by its feed until the app cancels or drops it or the library
//! closes. Each function here builds a stream and the feed that writes it; the
//! area's object runs the feed as the library's work.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::types::{BridgeMoveToThisDeviceFeeds, BridgeOutboxFeeds, BridgeTransfersFastValue};
use crate::TransfersServices;
use bae_bridge_shared::fast_value_stream::{feed, feed_pair, StreamWriter, Writes};
use bae_bridge_shared::BridgeError;
use bae_bridge_shared::OperationRuntime;
use bae_store::live_results::{Counted, Undelivered};

bae_bridge_shared::fast_value_stream! {
    TransfersFastValueStream => BridgeTransfersFastValue,
    change: BridgeTransfersFastValueChange
}

/// A delivery of transfer progress, keyed by release id.
fn release_transfers_held<Progress>(
    transfers: BTreeMap<String, Progress>,
    value: impl Fn(Progress) -> BridgeTransfersFastValue,
) -> HashMap<Vec<u8>, BridgeTransfersFastValue> {
    transfers
        .into_iter()
        .map(|(release_id, progress)| (release_id.into_bytes(), value(progress)))
        .collect()
}

/// The files being sent together as their stream holds them: only while
/// any is being sent.
fn upload_total(transfer: bae_transfers::UploadTransfer) -> Option<BridgeTransfersFastValue> {
    transfer.bar.is_some().then(|| BridgeTransfersFastValue::UploadTotal {
        transfer: crate::types::BridgeUploadTransfer::from_core(transfer),
    })
}

/// The key a file uses in a stream of file shares.
fn file_share_key(file: coven::FileId) -> Vec<u8> {
    file.to_string().into_bytes()
}

/// One file's share, under the same key for a batch and a single update.
fn file_share_entry(file: coven::FileId, fraction: f64) -> (Vec<u8>, BridgeTransfersFastValue) {
    (file_share_key(file), BridgeTransfersFastValue::FileShare { fraction })
}

/// A delivery of every file's share.
fn file_shares_held(
    shares: BTreeMap<coven::FileId, f64>,
) -> HashMap<Vec<u8>, BridgeTransfersFastValue> {
    shares.into_iter().map(|(file, fraction)| file_share_entry(file, fraction)).collect()
}

/// Write each batch of a file transfer watch, keyed by file id.
fn write_file_changes(
    writer: &StreamWriter<BridgeTransfersFastValue>,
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
    releases: &StreamWriter<BridgeTransfersFastValue>,
    total: &StreamWriter<BridgeTransfersFastValue>,
    transfers: bae_transfers::OutboxTransfers,
    count: Option<&Undelivered>,
) {
    let held = transfers
        .releases
        .into_iter()
        .map(|(release_id, transfer)| {
            (
                release_id.into_bytes(),
                BridgeTransfersFastValue::ReleaseUpload {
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

/// The streams [`BridgeTransfers::feed_outbox_transfers`](crate::BridgeTransfers::feed_outbox_transfers) hands out,
/// written by one read of the outbox's transfers.
pub(crate) fn outbox_transfer_feeds(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> BridgeOutboxFeeds {
    let (releases, total) = feed_pair(runtime, run, move |services, releases, total| {
        let mut transfers = services.library.transfers().watch_outbox_transfers();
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
        releases: TransfersFastValueStream::over(releases),
        total: TransfersFastValueStream::over(total),
    }
}

/// The stream [`BridgeTransfers::feed_upload_file_shares`](crate::BridgeTransfers::feed_upload_file_shares) hands out.
pub(crate) fn upload_file_shares(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> Arc<TransfersFastValueStream> {
    TransfersFastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut files = services.library.transfers().watch_upload_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    }))
}

/// The stream [`BridgeTransfers::feed_pin_file_shares`](crate::BridgeTransfers::feed_pin_file_shares) hands out.
pub(crate) fn pin_file_shares(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> Arc<TransfersFastValueStream> {
    TransfersFastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut files = services.library.transfers().watch_pin_file_transfers();
        async move {
            while let Some(changes) = files.next().await {
                write_file_changes(&writer, changes);
            }
        }
    }))
}

fn pin_value(progress: bae_transfers::DownloadTransferProgress) -> BridgeTransfersFastValue {
    BridgeTransfersFastValue::Download {
        progress: crate::types::BridgeDownloadTransferProgress::from_core(progress),
    }
}

/// The stream [`BridgeTransfers::feed_download_transfers`](crate::BridgeTransfers::feed_download_transfers) hands out.
pub(crate) fn download_transfers(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> Arc<TransfersFastValueStream> {
    TransfersFastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut transfers = services.library.transfers().watch_download_transfers();
        async move {
            while let Some(downloads) = transfers.next_pins().await {
                writer.reset(release_transfers_held(downloads, pin_value));
            }
        }
    }))
}

/// Write the current move's release and file progress under their own keys.
fn write_move_to_this_device_transfers(
    releases: &StreamWriter<BridgeTransfersFastValue>,
    files: &StreamWriter<BridgeTransfersFastValue>,
    transfers: bae_transfers::MoveToThisDeviceTransfers,
) {
    files.reset(file_shares_held(transfers.files));
    releases.reset(release_transfers_held(transfers.releases, |progress| {
        BridgeTransfersFastValue::MoveToThisDevice {
            progress: crate::types::BridgeMoveToThisDeviceProgress::from_core(progress),
        }
    }));
}

/// The pair of streams [`BridgeTransfers::feed_move_to_this_device_transfers`](crate::BridgeTransfers::feed_move_to_this_device_transfers) hands out.
pub(crate) fn move_to_this_device_transfers(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> BridgeMoveToThisDeviceFeeds {
    let (releases, files) = feed_pair(runtime, run, move |services, releases, files| {
        let mut transfers = services.library.transfers().watch_download_transfers();
        async move {
            while let Some(moves) = transfers.next_moves_to_this_device().await {
                write_move_to_this_device_transfers(&releases, &files, moves);
            }
        }
    });
    BridgeMoveToThisDeviceFeeds::Streams {
        releases: TransfersFastValueStream::over(releases),
        files: TransfersFastValueStream::over(files),
    }
}

// Gated on the target, not on `desktop`: bae-transfers gates `mod export` itself on
// the target.
#[cfg(desktop)]
/// The stream [`BridgeTransfers::feed_export_percents`](crate::BridgeTransfers::feed_export_percents) hands out.
pub(crate) fn export_percents(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<TransfersServices>),
) -> Arc<TransfersFastValueStream> {
    TransfersFastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut transfers = services.library.transfers().watch_output_transfers();
        async move {
            while let Some(exports) = transfers.next().await {
                writer.reset(release_transfers_held(exports, |percent| {
                    BridgeTransfersFastValue::ExportPercent { percent }
                }));
            }
        }
    }))
}

#[cfg(test)]
#[path = "streams_tests.rs"]
mod tests;
