//! The streams of the values core sends many times a second about imports,
//! each written by its feed until the app cancels or drops it or the library
//! closes.

use std::collections::HashMap;
use std::sync::Arc;

use crate::types::BridgeImportFastValue;
use crate::ImportServices;
use bae_bridge_shared::fast_value_stream::{feed, Writes};
use bae_bridge_shared::OperationRuntime;

bae_bridge_shared::fast_value_stream! {
    ImportFastValueStream => BridgeImportFastValue,
    change: BridgeImportFastValueChange
}

/// The stream [`BridgeImport::feed_import_percents`](crate::BridgeImport::feed_import_percents) hands out.
pub(crate) fn import_percents(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<ImportServices>),
) -> Arc<ImportFastValueStream> {
    ImportFastValueStream::over(feed(runtime, run, move |services, writer| {
        let mut percents = services.library.import().watch_import_percents();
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
