//! The streams of the values core sends many times a second about imports,
//! each written by its feed until the app cancels or drops it or the library
//! closes.

use std::collections::HashMap;
use std::sync::Arc;

use crate::types::{BridgeFolderScanCount, BridgeImportFastValue};
use bae_bridge_shared::fast_value_stream::{feed, Writes};
use bae_bridge_shared::OperationRuntime;

bae_bridge_shared::fast_value_stream! {
    ImportFastValueStream => BridgeImportFastValue,
    change: BridgeImportFastValueChange
}

/// The stream [`BridgeImport::feed_import_percents`](crate::BridgeImport::feed_import_percents) hands out.
pub(crate) fn import_percents(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<bae_app_base::OpenLibrary>),
) -> Arc<ImportFastValueStream> {
    ImportFastValueStream::over(feed(runtime, run, move |library, writer| {
        let mut percents = library.import().watch_import_percents();
        async move {
            loop {
                let held: HashMap<Vec<u8>, BridgeImportFastValue> = percents
                    .percents()
                    .iter()
                    .map(|(key, percent)| {
                        (
                            key.as_bytes().to_vec(),
                            BridgeImportFastValue::ImportPercent { percent: *percent },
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

/// The stream [`BridgeImport::feed_folder_scan_counts`](crate::BridgeImport::feed_folder_scan_counts)
/// hands out.
pub(crate) fn folder_scan_counts(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<bae_app_base::OpenLibrary>),
) -> Arc<ImportFastValueStream> {
    ImportFastValueStream::over(feed(runtime, run, move |library, writer| {
        let mut counts = library.import().watch_scan_counts();
        async move {
            loop {
                writer.reset(folder_scan_values(counts.counts()));
                if counts.changed().await.is_err() {
                    return;
                }
            }
        }
    }))
}

/// `counts` as the stream holds them: each counted root under its folder's
/// path, and their sum under `""`.
fn folder_scan_values(counts: bae_import::ScanCounts) -> HashMap<Vec<u8>, BridgeImportFastValue> {
    let value = |count: bae_import::FolderCount| BridgeImportFastValue::FolderScanCount {
        count: BridgeFolderScanCount {
            read: count.read,
            listed: count.listed,
            share: count.share(),
        },
    };
    let total = counts.total.map(|total| (Vec::new(), value(total)));
    counts
        .roots
        .into_iter()
        .map(|(root, count)| (coven::path_bytes(&root), value(count)))
        .chain(total)
        .collect()
}
