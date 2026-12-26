//! Playback: the service that plays the queue on this device's output or a
//! remote renderer, the queue and its resume point as the store keeps them,
//! the outputs it plays on, the preview player, and the renderer session a
//! connected cast or UPnP device is driven through.
#[cfg(target_os = "android")]
pub mod aaudio_output;
pub mod airplay_output;
mod audio_focus;
pub mod audio_output;
#[cfg(any(test, feature = "test-utils"))]
mod capture_output;
mod clock;
mod context;
#[cfg(not(target_os = "android"))]
pub mod cpal_output;
// The formats bae puts Mac output devices back to; its tests run on any host.
#[cfg(any(target_os = "macos", test))]
mod device_formats;
// The blocking-write device writer is AAudio's; its tests run on the host.
#[cfg(any(target_os = "android", test))]
mod device_writer;
mod error;
mod error_reason;
mod event_relay;
/// The measurements `tests/measure.rs` runs.
#[cfg(feature = "test-utils")]
pub mod measurements {
    pub use crate::tables::library_play;
}
mod now_playing;
#[cfg(any(target_os = "macos", test))]
mod output_rate;
mod preview_player;
pub mod progress;
mod queue;
#[cfg(any(test, feature = "test-utils"))]
mod queue_values;
pub mod renderer;
mod repeat_mode;
mod replay_gain;
mod resampling_drain;
pub mod service;
mod silent_output;
pub mod source;
pub mod stream_pipeline;
pub mod tables;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_capture;
pub mod timeline;
mod track_buffered;
mod volume_level;

include!(concat!(env!("OUT_DIR"), "/schema.rs"));

/// The schema this crate's tests open their stores on: records' and release
/// storage's parts, people's and membership's, preferences' and playback's.
#[cfg(any(test, feature = "test-utils"))]
static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_members::SCHEMA_PARTS,
        bae_preferences::SCHEMA_PARTS,
        SCHEMA_PARTS,
    ]);
    &SCHEMA
};

pub use audio_focus::{AudioFocus, AudioFocusRefused, AudioFocusSystem};
#[cfg(any(test, feature = "test-utils"))]
pub use audio_output::AudioOutput;
pub use audio_output::{AudioError, AudioFault, AudioOutputDevice};
#[cfg(any(test, feature = "test-utils"))]
pub use capture_output::{
    AudioClock, CaptureAudioDevice, CapturedStream, CapturedStreams, ManualCaptureDevice,
};
#[cfg(any(test, feature = "test-utils"))]
pub use clock::ManualPlaybackClock;
#[cfg(any(test, feature = "test-utils"))]
pub use clock::UtcZone;
pub use clock::WallPlaybackClock;
pub use clock::{LocalZone, LocalZoneError, LocalZoneRef};
pub use clock::{PlaybackClock, PlaybackClockRef, PlaybackSleep};
pub use context::ContextSource;
pub use error::read_failure_reason;
pub use error_reason::{AudioOutputProblem, PlaybackDiagnostic, PlaybackErrorReason};
#[cfg(any(test, feature = "test-utils"))]
pub use now_playing::NowPlayingValues;
pub use now_playing::{PlayingTrack, TrackDisplay};
#[cfg(any(test, feature = "test-utils"))]
pub use progress::PlaybackPositionsWatch;
pub use progress::{
    PlaybackChange, PlaybackProgress, PlaybackProgressFeed, PlaybackTimeline, PreviewState,
    PreviewTimelinePoint, RemotePlayback, TimelinePoint, POSITION_REPORT_INTERVAL_MS,
};
pub(crate) use queue::QueueLane;
pub use queue::{NextEntry, PlaybackQueue, PreviousAction, QueueEntry, QueueEntryId, QueueGap};
#[cfg(any(test, feature = "test-utils"))]
pub use queue_values::{QueueStatus, ResolvedQueueSnapshot};
pub use repeat_mode::RepeatMode;
#[cfg(any(test, feature = "test-utils"))]
pub use replay_gain::loudness_gain_linear_for_test;
pub use replay_gain::{loudness_gain_db, ReplayGainModeCell, TrackLoudness};
pub use service::{
    LoadingTrack, PlayError, PlayOutcome, PlaybackHandle, PlaybackPauseReason, PlaybackService,
    PlaybackSideCountdown, PlaybackSidePausePrompt, PlaybackState, PlaybackTrackInfo,
    QueueEditError, SaveStateError, SetVolumeError,
};
pub use silent_output::SilentAudioDevice;
pub use timeline::StreamPosition;
pub use track_buffered::{TrackBuffered, TrackBufferedFollow, TrackSpan};
pub use volume_level::Volume;
