//! The streams of values core sends many times a second, each written by
//! its feed until the app cancels or drops it or the library closes: the
//! only way such values reach an app. Each function here builds a stream and
//! the feed that writes it; the handle runs the feed as the library's work.

use std::collections::HashMap;
use std::sync::Arc;

use crate::AppServices;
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
