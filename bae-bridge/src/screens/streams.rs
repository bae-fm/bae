//! The streams of values core sends many times a second, each written by
//! its feed until the app cancels or drops it or the library closes: the
//! only way such values reach an app. Each function here builds a stream and
//! the feed that writes it; the handle runs the feed as the library's work.

use std::sync::Arc;

use bae_store::live_results::Counted;

use crate::types::BridgeFastValue;
use bae_bridge_shared::fast_value_stream::{feed, StreamWriter, Writes};
use bae_bridge_shared::BridgeError;
use bae_bridge_shared::OperationRuntime;

bae_bridge_shared::fast_value_stream! {
    FastValueStream => BridgeFastValue,
    change: BridgeFastValueChange
}

/// The stream [`AppHandle::feed_activity_bars`](crate::AppHandle::feed_activity_bars) hands out.
pub(crate) fn activity_bars(
    runtime: OperationRuntime,
    run: impl FnOnce(bae_app_base::CancellationToken, Writes<bae_app_base::OpenLibrary>),
) -> Arc<FastValueStream> {
    FastValueStream::over(feed(runtime, run, move |library, writer| {
        let mut bars = library.manager().watch_activity_bars();
        async move {
            loop {
                write_activity_bar(&writer, bars.next_counted().await);
            }
        }
    }))
}

/// Write one line's bar, or why the line's latest read failed, under the
/// line's key.
fn write_activity_bar(
    writer: &StreamWriter<BridgeFastValue>,
    change: Counted<bae_app_base::ActivityBarChange>,
) {
    use crate::types::{BridgeActivityBar, BridgeActivityLine};
    let (change, count) = change.into_parts();
    let line = match change.line {
        bae_app_base::ActivityLine::Uploads => BridgeActivityLine::Uploads,
        bae_app_base::ActivityLine::Pins => BridgeActivityLine::Pins,
        bae_app_base::ActivityLine::MovingToThisDevice => BridgeActivityLine::MovingToThisDevice,
        bae_app_base::ActivityLine::SyncingChanges => BridgeActivityLine::SyncingChanges,
    };
    let bar = match change.bar {
        Ok(Some(fraction)) => BridgeActivityBar::Share { fraction },
        Ok(None) => BridgeActivityBar::Uncounted,
        Err(error) => BridgeActivityBar::Failed { error: BridgeError::database_query(error) },
    };
    writer.deliver(count.as_ref(), |writes| {
        writes.set(line.stream_key(), BridgeFastValue::ActivityBar { bar })
    });
}

#[cfg(test)]
#[path = "streams_tests.rs"]
mod tests;
