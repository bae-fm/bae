//! The pulls the playback screens read through, and the stream of the playing
//! track's held bytes. Every value a playback screen shows reaches the app by
//! pull: the app awaits each value's `next()`.

use std::collections::HashMap;
use std::sync::Arc;

use bae_app_base::{CancellationToken, OpenLibrary};
use bae_bridge_shared::fast_value_stream::{feed, Writes};
use bae_bridge_shared::OperationRuntime;
use bae_store::live_query::LiveValues;

use crate::upcoming_list::Rows;
use crate::{
    BridgeMediaControlPlayback, BridgePlaybackTimeline, BridgePlaybackValues, BridgePreviewState,
    BridgeQueueEntry, BridgeQueueStatus, BridgeTrackBuffered, BridgeTrackSpan, BridgeUpNext,
};

list_view_subscription! {
    UpcomingViewSubscription => BridgeUpcomingView,
    handle: bae_bridge_shared::lists::view::ListViewHandle<Rows>,
    fields of window: Rows {
        play: Option<i64> = window.rows.play,
        rows: Vec<BridgeQueueEntry> = window.rows.entries,
    }
}

pulled_read! {
    /// How many tracks come after the playing one.
    UpcomingCountSubscription: LiveValues<u64> => u64,
    converted by std::convert::identity,
    built by upcoming_count
}

pulled_read! {
    /// What playback is doing, apart from where it is in what it plays: a
    /// track the library no longer holds shows as removed until playback
    /// moves off it.
    PlaybackValuesSubscription:
        LiveValues<BridgePlaybackValues> => BridgePlaybackValues,
    converted by |value| value,
    built by playback_values
}

pulled_read! {
    /// What the system's media controls show: the library's playing track, or
    /// the file the preview player holds.
    MediaControlSubscription:
        LiveValues<BridgeMediaControlPlayback> => BridgeMediaControlPlayback,
    converted by |value| value,
    built by media_control
}

pulled_read! {
    /// What the preview player holds: nothing, or the stretch of a file it
    /// plays or has paused.
    PreviewSubscription:
        LiveValues<BridgePreviewState> => BridgePreviewState,
    converted by |value| value,
    built by preview
}

pulled_read! {
    /// Where playback is, for a surface that moves the position on itself:
    /// the timeline now, then each time playback leaves the line it holds.
    PlaybackTimelineSubscription:
        LiveValues<BridgePlaybackTimeline> => BridgePlaybackTimeline,
    converted by |value| value,
    built by playback_timeline
}

pulled_read! {
    #[cfg(feature = "cast")]
    /// The receivers the cast picker lists, one row each: the cast-to
    /// receiver first, then the rest by name. No rows when it lists nothing.
    CastReceiversSubscription:
        LiveValues<Vec<crate::BridgeListedCastReceiver>>
            => Vec<crate::BridgeListedCastReceiver>,
    converted by |receivers| receivers,
    built by cast_receivers
}

pulled_read! {
    #[cfg(feature = "cast")]
    /// Whether the cast picker lists nothing: no receiver playback is cast to
    /// and none discovery found. A live query of its own, beside the rows.
    CastPickerListsNothingSubscription: LiveValues<bool> => bool,
    converted by |lists_nothing: bool| lists_nothing,
    built by cast_picker_lists_nothing
}

pulled_read! {
    /// The queue's status as its screens show it: what the context lane plays
    /// from, shuffle, repeat, and whether the transport can step either way.
    QueueStatusSubscription:
        LiveValues<BridgeQueueStatus> => BridgeQueueStatus,
    converted by |status| status,
    built by queue_status
}

pulled_read! {
    /// Up Next as its screens show it: how many entries it has, and each entry
    /// with its track, in order.
    UpNextSubscription:
        LiveValues<BridgeUpNext> => BridgeUpNext,
    converted by |up_next| up_next,
    built by up_next
}

pulled_read! {
    /// The tracks after the playing one as the system media session lists
    /// them.
    SessionUpNextSubscription:
        LiveValues<Vec<BridgeQueueEntry>> => Vec<BridgeQueueEntry>,
    converted by |rows| rows,
    built by session_up_next
}

// The parts of the playing track whose bytes this device holds, keyed by
// track id, the playing track's alone.
fast_value_stream! {
    TrackBufferedStream => BridgeTrackBuffered, change: BridgeTrackBufferedChange
}

/// The stream [`BridgePlayback::feed_track_buffered`](crate::BridgePlayback::feed_track_buffered) hands out.
pub(crate) fn track_buffered(
    runtime: OperationRuntime,
    run: impl FnOnce(CancellationToken, Writes<OpenLibrary>),
) -> Arc<TrackBufferedStream> {
    TrackBufferedStream::over(feed(runtime, run, move |library: &OpenLibrary, writer| {
        let mut buffered = library.playback().follow_track_buffered();
        async move {
            while let Some(held) = buffered.next().await {
                writer.reset(track_buffered_held(held));
            }
        }
    }))
}

/// The playing track's held stretches as their stream holds them: under its
/// track's key, or nothing while no track plays.
fn track_buffered_held(
    buffered: Option<bae_playback::TrackBuffered>,
) -> HashMap<Vec<u8>, BridgeTrackBuffered> {
    buffered
        .map(|buffered| {
            (
                buffered.track_id.into_bytes(),
                BridgeTrackBuffered {
                    ranges: buffered.ranges.into_iter().map(BridgeTrackSpan::from_core).collect(),
                },
            )
        })
        .into_iter()
        .collect()
}

#[cfg(test)]
#[path = "screens_tests.rs"]
mod tests;
