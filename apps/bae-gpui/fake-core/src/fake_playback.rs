use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeMediaControlPlayback, BridgePlayOutcome, BridgePlaybackContext,
    BridgePlaybackValueState, BridgeQueueEntry, BridgeQueueStatus, BridgeRepeatMode,
};
use bae_gpui_bae_kit::{BridgeLoudness, BridgeSidePauseCountdown, BridgeTrackList};
use bae_gpui_bae_kit_services::{Playback, PlaybackSources};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{receivers::FakeReceivers, FakeSettings, OwedAnswers, PullQueue};

pub(super) fn opening_sources(
    line: &OwedAnswers,
    state: BridgePlaybackValueState,
    up_next: Result<Vec<BridgeQueueEntry>, BridgeError>,
    playing_from: Option<BridgePlaybackContext>,
    repeat_mode: BridgeRepeatMode,
    receivers: &mut FakeReceivers,
) -> PlaybackSources {
    receivers.set_state(state);
    let up_next_count = up_next.as_ref().map_or(0, Vec::len);
    let has_context = playing_from.is_some();
    PlaybackSources {
        values: receivers.values.subscribe(line, "subscribe_playback_values"),
        queue_status: initial_read(
            line,
            "subscribe_queue_status",
            BridgeQueueStatus {
                context: playing_from,
                shuffled: false,
                repeat_mode,
                has_next: has_context || up_next_count > 0,
                has_previous: false,
                up_next_count: u32::try_from(up_next_count).expect("a queue of a few entries"),
                is_empty: !has_context && up_next_count == 0,
            },
        ),
        up_next: first_answer(line, "subscribe_up_next", up_next),
        preview: receivers.preview.subscribe(line, "subscribe_preview"),
        media_control: initial_read(
            line,
            "subscribe_media_control",
            BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Stopped },
        ),
        timeline: receivers.timeline.subscribe(line, "subscribe_playback_timeline"),
        receivers: receivers.listed.subscribe(line, "subscribe_cast_receivers"),
        picker_empty: receivers
            .lists_nothing
            .subscribe(line, "subscribe_cast_picker_lists_nothing"),
    }
}

fn initial_read<V: Send + 'static>(
    line: &OwedAnswers,
    name: &str,
    first: V,
) -> Arc<PulledValues<V>> {
    first_answer(line, name, Ok(first))
}

fn first_answer<V: Send + 'static>(
    line: &OwedAnswers,
    name: &str,
    first: Result<V, BridgeError>,
) -> Arc<PulledValues<V>> {
    let read = PullQueue::new(line, name);
    read.owe(first);
    PulledValues::map(read, std::convert::identity)
}

/// Each answer is `None` until a test gives one: a call that needs it then fails the test.
#[derive(Default)]
pub struct FakePlayback {
    pub line: OwedAnswers,
    pub write: Option<Result<(), BridgeError>>,
    pub play: Option<Result<BridgePlayOutcome, BridgeError>>,
    /// The open library's settings, which a write of a playback setting changes, so that the
    /// settings read answers with it. `None` for a player that a test makes on its own, which
    /// `write` answers.
    pub settings: Option<Arc<FakeSettings>>,
}

impl FakePlayback {
    async fn write(
        self: Arc<Self>,
        name: &'static str,
        arguments: String,
    ) -> Result<(), BridgeError> {
        self.line.write_answer(name, &arguments, &self.write).await
    }

    async fn play(
        self: Arc<Self>,
        name: &'static str,
        arguments: String,
    ) -> Result<BridgePlayOutcome, BridgeError> {
        self.line.write_answer(name, &arguments, &self.play).await
    }
}

impl Playback for FakePlayback {
    fn pause(&self) {
        self.line.record_infallible("pause");
    }

    fn resume(&self) {
        self.line.record_infallible("resume");
    }

    fn cancel_side_pause_countdown(&self) {
        self.line.record_infallible("cancel_side_pause_countdown");
    }

    fn next_track(&self) {
        self.line.record_infallible("next_track");
    }

    fn previous_track(&self) {
        self.line.record_infallible("previous_track");
    }

    fn seek_by_ratio(&self, ratio: f64) {
        self.line.record_infallible_with("seek_by_ratio", &ratio.to_string());
    }

    fn set_volume(
        self: Arc<Self>,
        volume: f32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("set_volume", volume.to_string())
    }

    fn set_volume_live(&self, volume: f32) {
        self.line.record_infallible_with("set_volume_live", &volume.to_string());
    }

    fn set_muted(&self, muted: bool) {
        self.line.record_infallible_with("set_muted", &muted.to_string());
    }

    fn set_repeat_mode(
        self: Arc<Self>,
        mode: BridgeRepeatMode,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("set_repeat_mode", format!("{mode:?}"))
    }

    fn play_release(
        self: Arc<Self>,
        release_id: String,
        start_track_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.play("play_release", format!("{release_id}, {start_track_id:?}, {shuffle}"))
    }

    fn play_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.play("play_releases", format!("{release_ids:?}"))
    }

    fn play_picked_tracks(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.play("play_picked_tracks", format!("{list:?}, {track_ids:?}"))
    }

    fn play_playlist(
        self: Arc<Self>,
        playlist_id: String,
        start_position_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.play("play_playlist", format!("{playlist_id}, {start_position_id:?}, {shuffle}"))
    }

    fn play_library_shuffled(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.play("play_library_shuffled", String::new())
    }

    async fn set_pause_between_sides(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        match &self.settings {
            Some(settings) => settings.config.set_pause_between_sides(enabled).await,
            None => self.write("set_pause_between_sides", enabled.to_string()).await,
        }
    }

    async fn set_side_pause_countdown(
        self: Arc<Self>,
        countdown: BridgeSidePauseCountdown,
    ) -> Result<(), BridgeError> {
        match &self.settings {
            Some(settings) => settings.config.set_side_pause_countdown(countdown).await,
            None => self.write("set_side_pause_countdown", format!("{countdown:?}")).await,
        }
    }

    async fn set_loudness(self: Arc<Self>, loudness: BridgeLoudness) -> Result<(), BridgeError> {
        match &self.settings {
            Some(settings) => settings.config.set_loudness(loudness).await,
            None => self.write("set_loudness", format!("{loudness:?}")).await,
        }
    }

    fn set_show_remaining_time(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("set_show_remaining_time", enabled.to_string())
    }

    fn dismiss_failure(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.write("dismiss_failure", String::new())
    }
}
