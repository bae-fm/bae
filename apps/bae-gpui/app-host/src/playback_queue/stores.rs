//! The playback stores over reads a test controls, as an open library's service makes them.

use bae_gpui_bae_kit::{
    BridgeError, BridgeMediaControlPlayback, BridgePlaybackTimeline, BridgePlaybackValueState,
    BridgePlaybackValues, BridgePreviewState, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRepeatMode, BridgeTrackBufferedChange,
};
use bae_gpui_bae_kit_services::{
    fixed_value, CastStore, CommonSubscriptions, PlaybackSources, PlaybackStore,
};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_fake_core::{FakeStream, OwedAnswers};
use gpui::{App, AppContext, Entity};

pub(crate) struct Followed {
    pub(crate) playback: Entity<PlaybackStore>,
    pub(crate) cast: CastStore,
    /// Keeps the reads running.
    _subscriptions: Entity<CommonSubscriptions>,
}

/// Fails the test on a read that a test did not mean to fail.
pub(crate) fn no_failure(operation: &'static str, error: &BridgeError, _: &mut App) {
    panic!("{operation} failed ({error})");
}

/// Sources of a library that plays nothing.
pub(crate) fn stopped_sources() -> PlaybackSources {
    PlaybackSources {
        values: fixed_value(BridgePlaybackValues {
            state: BridgePlaybackValueState::Stopped,
            volume: 1.,
            is_muted: false,
            remote: BridgeRemotePlayback::Local,
            failure: None,
        }),
        queue_status: fixed_value(BridgeQueueStatus {
            context: None,
            shuffled: false,
            repeat_mode: BridgeRepeatMode::Off,
            has_next: false,
            has_previous: false,
            up_next_count: 0,
            is_empty: true,
        }),
        up_next: fixed_value(Vec::new()),
        preview: fixed_value(BridgePreviewState::Idle),
        media_control: fixed_value(BridgeMediaControlPlayback::Library {
            state: BridgePlaybackValueState::Stopped,
        }),
        timeline: fixed_value(BridgePlaybackTimeline { library: None, preview: None }),
        receivers: fixed_value(Vec::new()),
        picker_empty: fixed_value(true),
    }
}

pub(crate) fn follow_playback(
    sources: PlaybackSources,
    line: &OwedAnswers,
    unanswered: &UnansweredCount,
    on_read_error: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
    cx: &mut App,
) -> Followed {
    let (track_buffered, buffered_feed) = LatestStream::track_buffered(
        FakeStream::<BridgeTrackBufferedChange>::new(line, "feed_track_buffered"),
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    let playback = cx.new(|cx| {
        PlaybackStore::new(
            track_buffered,
            unanswered.clone(),
            |error| panic!("an upcoming read did not close ({error})"),
            cx,
        )
    });
    let cast = CastStore::new(cx);
    let subscriptions = cx.new(|cx| {
        CommonSubscriptions::start(
            sources,
            buffered_feed,
            playback.clone(),
            cast.clone(),
            unanswered,
            on_read_error,
            |operation, error| panic!("{operation} did not close ({error})"),
            cx,
        )
    });
    Followed { playback, cast, _subscriptions: subscriptions }
}
