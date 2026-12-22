use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeImportFastValue, BridgeImportFastValueChange, BridgeSelectionActionProgress,
    ImportFastValueStream,
};
use gpui::App;

use crate::{FastStream, LatestFeed, LatestStream};

impl FastStream for ImportFastValueStream {
    type Change = BridgeImportFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        ImportFastValueStream::next(self).await
    }

    fn cancel(&self) {
        ImportFastValueStream::cancel(self);
    }
}

pub fn follow_import_progress(
    source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
    report: impl FnMut(BridgeError, &mut App) + 'static,
    cx: &App,
) -> (LatestStream<u32>, LatestFeed<u32>) {
    LatestStream::feed(
        source,
        |change| {
            let percent = match change.value {
                Some(BridgeImportFastValue::ImportPercent { percent }) => Some(percent),
                _ => None,
            };
            (change.key, percent)
        },
        report,
        cx,
    )
}

pub fn follow_selection_action(
    source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
    report: impl FnMut(BridgeError, &mut App) + 'static,
    cx: &App,
) -> (LatestStream<BridgeSelectionActionProgress>, LatestFeed<BridgeSelectionActionProgress>) {
    LatestStream::feed(
        source,
        |change| {
            let progress = match change.value {
                Some(BridgeImportFastValue::SelectionActionProgress { progress }) => Some(progress),
                _ => None,
            };
            (change.key, progress)
        },
        report,
        cx,
    )
}
