use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeTransfersFastValue, BridgeTransfersFastValueChange, TransfersFastValueStream,
};
use gpui::App;

use crate::{FastStream, LatestFeed, LatestStream};

impl FastStream for TransfersFastValueStream {
    type Change = BridgeTransfersFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        TransfersFastValueStream::next(self).await
    }

    fn cancel(&self) {
        TransfersFastValueStream::cancel(self);
    }
}

pub fn follow_transfer<V: Clone + PartialEq + 'static>(
    source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
    value: impl Fn(BridgeTransfersFastValue) -> V + 'static,
    on_error: impl Fn(BridgeError) + 'static,
    cx: &App,
) -> (LatestStream<V>, LatestFeed<V>) {
    LatestStream::feed(
        source,
        move |change| (change.key, change.value.map(&value)),
        move |error, _| on_error(error),
        cx,
    )
}

pub(crate) fn file_share(value: BridgeTransfersFastValue) -> f64 {
    match value {
        BridgeTransfersFastValue::FileShare { fraction } => fraction,
        other => panic!("A file share feed delivered {other:?}"),
    }
}
