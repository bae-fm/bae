use std::{future::Future, sync::Arc};

use bae_bridge_playback::{BridgePlayback, BridgePlaybackValueState, BridgeRepeatMode};
use bae_bridge_shared::{BridgePlayOutcome, BridgeTrackList};
use bae_gpui_bae_kit::{
    BridgeError, BridgeLoudness, BridgePlaylists, BridgeSettings, BridgeSidePauseCountdown,
};

/// Playback's transport: play and pause, seek, volume, repeat mode, the plays, and the
/// preferences the transport's surfaces write.
pub trait Playback: Send + Sync + 'static {
    fn pause(&self);
    fn resume(&self);
    /// Stop a running side-pause countdown and stay paused at the boundary. Play still starts the
    /// next side.
    fn cancel_side_pause_countdown(&self);
    fn next_track(&self);
    fn previous_track(&self);
    fn seek_by_ratio(&self, ratio: f64);
    /// Set the level where a volume drag ends, and answer once playback stores that level.
    fn set_volume(
        self: Arc<Self>,
        volume: f32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Move the output to the level a volume drag is at, storing nothing.
    fn set_volume_live(&self, volume: f32);
    /// A volume drag ended with no drop: put the output back at the level playback stores, silent
    /// when it is muted.
    fn cancel_volume_drag(&self);
    fn set_muted(
        self: Arc<Self>,
        muted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_repeat_mode(
        self: Arc<Self>,
        mode: BridgeRepeatMode,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Play a release from a track, from its first track, or shuffled.
    fn play_release(
        self: Arc<Self>,
        release_id: String,
        start_track_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static;
    /// Play several releases as one context, concatenated in the given order.
    fn play_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static;
    /// Play the tracks a person picked in `list`, `track_ids` in no order: core plays them in the
    /// order the list shows them.
    fn play_picked_tracks(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static;
    /// Play a playlist's tracks in its order, from the entry `start_position_id` names or from
    /// the first, or shuffled.
    fn play_playlist(
        self: Arc<Self>,
        playlist_id: String,
        start_position_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static;
    /// Play the whole library in a freshly seeded shuffle.
    fn play_library_shuffled(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static;
    fn set_pause_between_sides(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_side_pause_countdown(
        self: Arc<Self>,
        countdown: BridgeSidePauseCountdown,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// How this device's playback evens out loudness.
    fn set_loudness(
        self: Arc<Self>,
        loudness: BridgeLoudness,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Whether the seek bar's leading label counts down the time remaining.
    fn set_show_remaining_time(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// The person dismissed the failure alert: ask core to clear the failure.
    fn dismiss_failure(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;

    /// Send the transport command that brings `now_playing` to the wanted state: resume to
    /// play, else pause, and nothing while stopped, where a resume would still end a file preview.
    fn set_playing(&self, now_playing: &BridgePlaybackValueState, playing: bool) {
        match now_playing {
            BridgePlaybackValueState::Stopped => {}
            _ if playing => self.resume(),
            _ => self.pause(),
        }
    }

    /// Answer the side/disc pause prompt. An unchecked pause-between-sides box turns the setting
    /// off; a checked one leaves it as it is. Play starts the next side now; Close stays paused
    /// and stops any countdown. Either happens even when the setting write fails, and the answer
    /// is that failure.
    fn answer_side_pause_prompt(
        self: Arc<Self>,
        keep_pausing: bool,
        play: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        async move {
            let write = if keep_pausing {
                Ok(())
            } else {
                self.clone().set_pause_between_sides(false).await
            };
            if play {
                self.resume();
            } else {
                self.cancel_side_pause_countdown();
            }
            write
        }
    }
}

/// [`Playback`] on the open library: a facet of its handle, over the calls of its player, its
/// playlists and its settings.
pub struct AppHandlePlayback {
    playback: Arc<BridgePlayback>,
    playlists: Arc<BridgePlaylists>,
    settings: Arc<BridgeSettings>,
}

impl AppHandlePlayback {
    pub(crate) fn new(
        playback: Arc<BridgePlayback>,
        playlists: Arc<BridgePlaylists>,
        settings: Arc<BridgeSettings>,
    ) -> Self {
        Self { playback, playlists, settings }
    }
}

impl Playback for AppHandlePlayback {
    fn pause(&self) {
        self.playback.pause();
    }

    fn resume(&self) {
        self.playback.resume();
    }

    fn cancel_side_pause_countdown(&self) {
        self.playback.cancel_side_pause_countdown();
    }

    fn next_track(&self) {
        self.playback.next_track();
    }

    fn previous_track(&self) {
        self.playback.previous_track();
    }

    fn seek_by_ratio(&self, ratio: f64) {
        self.playback.seek_by_ratio(ratio);
    }

    fn set_volume(
        self: Arc<Self>,
        volume: f32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.playback.clone().set_volume(volume)
    }

    fn set_volume_live(&self, volume: f32) {
        self.playback.set_volume_live(volume);
    }

    fn cancel_volume_drag(&self) {
        self.playback.cancel_volume_drag();
    }

    fn set_muted(
        self: Arc<Self>,
        muted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.playback.clone().set_muted(muted)
    }

    fn set_repeat_mode(
        self: Arc<Self>,
        mode: BridgeRepeatMode,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.playback.clone().set_repeat_mode(mode)
    }

    fn play_release(
        self: Arc<Self>,
        release_id: String,
        start_track_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.playback.clone().play_release(release_id, start_track_id, shuffle)
    }

    fn play_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.playback.clone().play_releases(release_ids)
    }

    fn play_picked_tracks(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.playback.clone().play_picked_tracks(list, track_ids)
    }

    fn play_playlist(
        self: Arc<Self>,
        playlist_id: String,
        start_position_id: Option<String>,
        shuffle: bool,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.playlists.clone().play_playlist(playlist_id, start_position_id, shuffle)
    }

    fn play_library_shuffled(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send + 'static {
        self.playback.clone().play_library_shuffled()
    }

    fn set_pause_between_sides(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.settings.clone().set_pause_between_sides(enabled)
    }

    fn set_side_pause_countdown(
        self: Arc<Self>,
        countdown: BridgeSidePauseCountdown,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.settings.clone().set_side_pause_countdown(countdown)
    }

    fn set_loudness(
        self: Arc<Self>,
        loudness: BridgeLoudness,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.settings.clone().set_loudness(loudness)
    }

    fn set_show_remaining_time(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.settings.clone().set_show_remaining_time(enabled)
    }

    fn dismiss_failure(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        self.playback.clone().dismiss_playback_failure()
    }
}
