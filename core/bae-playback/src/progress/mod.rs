mod channel;
pub mod handle;
pub mod timeline;
use crate::renderer::CastReceiver;
use crate::service::PlaybackState;
use crate::timeline::{StreamPosition, TrackTimeline};
pub(crate) use channel::{progress_channel, ProgressReceiver, ProgressSender};
#[cfg(any(test, feature = "test-utils"))]
pub use handle::PlaybackPositionsWatch;
pub use handle::{PlaybackProgressFeed, PlaybackProgressHandle};
pub use timeline::{PlaybackTimeline, PreviewTimelinePoint, TimelinePoint};
use tracing::warn;

/// Display-ready state of preview (source-window audition) playback. Carries
/// identity and duration only — its position is [`PreviewPosition`], which
/// moves while the preview plays.
#[derive(Debug, Clone, PartialEq)]
pub enum PreviewState {
    Idle,
    Playing { target: bae_track_audio::PreviewTarget, duration_ms: u64 },
    Paused { target: bae_track_audio::PreviewTarget, duration_ms: u64 },
}

/// How a reported position moves on until the next report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositionMotion {
    /// This device's output plays on from it.
    Output,
    /// A receiver plays on from it, at the speed it stated.
    Receiver,
    /// It stays where it is: no audio flows from it, or a receiver stated no
    /// speed.
    Held,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackPosition {
    pub track_id: String,
    /// Track-relative position: negative while pregap audio plays, zero at
    /// INDEX 01, positive afterward.
    pub position_ms: i64,
    /// `None` when the track's length is unknown.
    pub duration_ms: Option<u64>,
    pub motion: PositionMotion,
    /// How many seeks by the seek bar playback has taken of this track
    /// ([`TimelinePoint::seeks`]).
    pub seeks: u64,
}

/// Where the preview is in its clip, and which clip that is, so a surface
/// never shows one preview's position against another preview.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewPosition {
    pub target: bae_track_audio::PreviewTarget,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub motion: PositionMotion,
    /// How many seeks by the seek bar the preview player has taken of this
    /// clip ([`PreviewTimelinePoint::seeks`]).
    pub seeks: u64,
}

/// What playback is doing, apart from where it is in what it plays: these
/// change when playback does something, while [`PlaybackPositions`] move
/// as audio plays.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackValues {
    pub state: PlaybackState,
    pub volume: f32,
    pub is_muted: bool,
    /// Where playback is going: this device's own output, a remote renderer,
    /// or back here after the link to a renderer was lost.
    pub remote: RemotePlayback,
    pub preview: PreviewState,
}

/// One change to what playback is doing, as the device's `playback_now` row
/// takes it: a value that changed, or a failure.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaybackChange {
    State(PlaybackState),
    Volume(f32),
    Muted(bool),
    Remote(RemotePlayback),
    Preview(PreviewState),
    /// Playback or a preview failed; the row holds why until playback next
    /// plays or the person dismisses the failure notice.
    Failed(crate::PlaybackErrorReason),
}

/// How much audio an output plays between the positions it reports, in
/// milliseconds. No surface draws each report: the surfaces move on along
/// [`PlaybackTimeline`]'s lines, and the reports check where playback is. An
/// output also reports at once as it starts to play, as its track changes
/// and as it reaches the end of what it was given.
pub const POSITION_REPORT_INTERVAL_MS: u32 = 250;

/// Where playback is in what it plays: the library track's position and the
/// preview's. Each names the track or clip it is a position of.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackPositions {
    /// `None` until the playing track reports a position, and again once
    /// playback moves to another track or stops.
    pub library: Option<PlaybackPosition>,
    /// `None` while no preview is loaded.
    pub preview: Option<PreviewPosition>,
}

/// Where playback is going, for the cast surfaces: the speaker button's state,
/// the picker's active device, and why the last device stopped playing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemotePlayback {
    /// This device's own output.
    Local,
    /// A remote renderer (Cast, DLNA or AirPlay).
    On(CastReceiver),
    /// Back on this device's own output because the link to `device` was lost:
    /// the receiver stopped its app, went unreachable, or the network dropped.
    /// `detail` is why, untranslated. Held until playback moves to a device
    /// again, so the picker can say what happened to the last one.
    Ended { device: CastReceiver, detail: String },
}

impl PlaybackValues {
    /// What playback does as it starts: stopped, at full volume, unmuted,
    /// on this device's output, previewing nothing. The `playback_now` row
    /// starting playback leaves holds these, apart from a resumed volume
    /// and mute, which playback announces as it resumes.
    pub(super) fn initial() -> Self {
        Self {
            state: PlaybackState::Stopped,
            volume: 1.0,
            is_muted: false,
            remote: RemotePlayback::Local,
            preview: PreviewState::Idle,
        }
    }

    /// What `event` asks the row to take: a value it moves, or the failure it
    /// reports. `None` when it moves none of them. These values are left as
    /// they are: they follow the row, through [`Self::took`].
    pub(super) fn change_for(&self, event: &PlaybackProgress) -> Option<PlaybackChange> {
        fn moved<T: PartialEq + Clone>(
            held: &T,
            next: &T,
            change: impl FnOnce(T) -> PlaybackChange,
        ) -> Option<PlaybackChange> {
            (held != next).then(|| change(next.clone()))
        }
        match event {
            PlaybackProgress::StateChanged { state } => {
                moved(&self.state, state, PlaybackChange::State)
            }
            PlaybackProgress::VolumeChanged { volume } => {
                moved(&self.volume, volume, PlaybackChange::Volume)
            }
            PlaybackProgress::MuteChanged { is_muted } => {
                moved(&self.is_muted, is_muted, PlaybackChange::Muted)
            }
            PlaybackProgress::RemoteStatusChanged { remote } => {
                moved(&self.remote, remote, PlaybackChange::Remote)
            }
            PlaybackProgress::PreviewStateChanged(state) => {
                moved(&self.preview, state, PlaybackChange::Preview)
            }
            PlaybackProgress::PlaybackError { reason }
            | PlaybackProgress::ResumeFailed { reason }
            | PlaybackProgress::PreviewFailed { reason } => {
                Some(PlaybackChange::Failed(reason.clone()))
            }
            PlaybackProgress::PositionUpdate { .. }
            | PlaybackProgress::Seeked { .. }
            | PlaybackProgress::SeekTaken { .. }
            | PlaybackProgress::PreviewPositionUpdate { .. }
            | PlaybackProgress::PreviewSeeked { .. }
            | PlaybackProgress::PreviewSeekTaken
            | PlaybackProgress::TrackCompleted { .. }
            | PlaybackProgress::DecodeStats { .. }
            | PlaybackProgress::ServiceEnded => None,
        }
    }

    /// The row took `change`: these values now hold it. A failure is not one
    /// of the values.
    pub(super) fn took(&mut self, change: &PlaybackChange) {
        match change {
            PlaybackChange::State(state) => self.state = state.clone(),
            PlaybackChange::Volume(volume) => self.volume = *volume,
            PlaybackChange::Muted(is_muted) => self.is_muted = *is_muted,
            PlaybackChange::Remote(remote) => self.remote = remote.clone(),
            PlaybackChange::Preview(preview) => self.preview = preview.clone(),
            PlaybackChange::Failed(_) => {}
        }
    }
}

impl PlaybackPositions {
    pub(super) fn initial() -> Self {
        Self { library: None, preview: None }
    }

    /// These positions after `event`, or `None` when `event` is not about
    /// them.
    pub(super) fn applying(&self, event: &PlaybackProgress) -> Option<Self> {
        let mut next = self.clone();
        match event {
            PlaybackProgress::StateChanged { state } => {
                // A position is of its track: a state on another track, or
                // none, ends it.
                if next
                    .library
                    .as_ref()
                    .is_some_and(|position| state.track_id() != Some(position.track_id.as_str()))
                {
                    next.library = None;
                }
            }
            PlaybackProgress::PositionUpdate { track_id, position_ms, duration_ms, motion } => {
                next.library = Some(next.library_at(track_id, *position_ms, *duration_ms, *motion));
            }
            PlaybackProgress::Seeked { track_id, position_ms, duration_ms } => {
                // The stream the seek rebuilt reports again once it plays.
                next.library = Some(next.library_at(
                    track_id,
                    *position_ms,
                    *duration_ms,
                    PositionMotion::Held,
                ));
            }
            PlaybackProgress::SeekTaken { track_id } => {
                let Some(position) = next.library.as_mut().filter(|p| p.track_id == *track_id)
                else {
                    tracing::debug!(
                        "a taken seek of track {track_id} arrived with no position of it; dropped"
                    );
                    return None;
                };
                position.seeks += 1;
            }
            PlaybackProgress::PreviewStateChanged(PreviewState::Idle) => next.preview = None,
            PlaybackProgress::PreviewStateChanged(
                PreviewState::Playing { target, duration_ms }
                | PreviewState::Paused { target, duration_ms },
            ) => {
                // The same clip pausing, resuming or reloading for a seek
                // keeps its place; another clip starts from its beginning,
                // where it stays until its output reports.
                let (position_ms, motion, seeks) = next
                    .preview
                    .as_ref()
                    .filter(|preview| preview.target == *target)
                    .map_or((0, PositionMotion::Held, 0), |preview| {
                        (preview.position_ms, preview.motion, preview.seeks)
                    });
                next.preview = Some(PreviewPosition {
                    target: target.clone(),
                    duration_ms: *duration_ms,
                    position_ms,
                    motion,
                    seeks,
                });
            }
            PlaybackProgress::PreviewPositionUpdate { position_ms, motion } => {
                let Some(preview) = next.preview.as_mut() else {
                    tracing::debug!(
                        "preview position {position_ms} ms arrived with no preview loaded; dropped"
                    );
                    return None;
                };
                preview.position_ms = *position_ms;
                preview.motion = *motion;
            }
            PlaybackProgress::PreviewSeeked { position_ms } => {
                let Some(preview) = next.preview.as_mut() else {
                    tracing::debug!(
                        "preview seek to {position_ms} ms arrived with no preview loaded; dropped"
                    );
                    return None;
                };
                preview.position_ms = *position_ms;
                preview.motion = PositionMotion::Held;
            }
            PlaybackProgress::PreviewSeekTaken => {
                let Some(preview) = next.preview.as_mut() else {
                    tracing::debug!("a taken preview seek arrived with no preview loaded; dropped");
                    return None;
                };
                preview.seeks += 1;
            }
            PlaybackProgress::VolumeChanged { .. }
            | PlaybackProgress::MuteChanged { .. }
            | PlaybackProgress::RemoteStatusChanged { .. }
            | PlaybackProgress::PlaybackError { .. }
            | PlaybackProgress::ResumeFailed { .. }
            | PlaybackProgress::PreviewFailed { .. }
            | PlaybackProgress::TrackCompleted { .. }
            | PlaybackProgress::DecodeStats { .. }
            | PlaybackProgress::ServiceEnded => return None,
        }
        Some(next)
    }

    /// The library position at `position_ms` of `track_id`, with the seeks
    /// these positions have counted of that track.
    fn library_at(
        &self,
        track_id: &str,
        position_ms: i64,
        duration_ms: Option<u64>,
        motion: PositionMotion,
    ) -> PlaybackPosition {
        let seeks = self
            .library
            .as_ref()
            .filter(|position| position.track_id == track_id)
            .map_or(0, |position| position.seeks);
        PlaybackPosition { track_id: track_id.to_string(), position_ms, duration_ms, motion, seeks }
    }
}

/// Progress updates during playback. The variants below the "Internal events"
/// divider are consumed by `PlaybackService` itself (`TrackCompleted` drives
/// auto-advance); external subscribers can ignore them, since the transitions
/// they cause emit their own `StateChanged`.
#[derive(Debug, Clone)]
pub enum PlaybackProgress {
    StateChanged {
        state: PlaybackState,
    },
    PositionUpdate {
        position_ms: i64,
        /// User-facing track duration, paired with
        /// `position_ms` so consumers don't re-derive it from track state;
        /// `None` when the track's length is unknown.
        duration_ms: Option<u64>,
        track_id: String,
        motion: PositionMotion,
    },
    VolumeChanged {
        volume: f32,
    },
    MuteChanged {
        is_muted: bool,
    },
    /// The active renderer changed: playback moved to a remote renderer
    /// (Cast, DLNA, or AirPlay), returned to local output on a user stop, or
    /// returned because the link to the device was lost, with why. The UI
    /// reflects the speaker button's active state, the picker's active device,
    /// the "Playing on `<name>`" row, and the lost device's reason from this.
    RemoteStatusChanged {
        remote: RemotePlayback,
    },
    /// Playback error (e.g. storage offline) — a typed reason the UI renders
    /// for its locale.
    PlaybackError {
        reason: crate::PlaybackErrorReason,
    },
    /// The output wouldn't open to resume a paused track. The track stays
    /// paused where it is, so unlike a `PlaybackError` this halts nothing.
    /// Screens show the reason as they show a playback error.
    ResumeFailed {
        reason: crate::PlaybackErrorReason,
    },
    /// A preview failed, before it started or as it played. The preview ends;
    /// the main player is not the preview's to halt, so it plays on. Screens
    /// show the reason as they show a playback error.
    PreviewFailed {
        reason: crate::PlaybackErrorReason,
    },

    // -- Internal events --
    /// The track drained. Drives auto-advance.
    TrackCompleted {
        track_id: String,
    },
    /// Position moved within the same track. Emitted by a seek, and by `restore`
    /// and the pause/resume refresh, which need the display repositioned without
    /// a state change.
    Seeked {
        position_ms: i64,
        /// User-facing track duration, paired with
        /// `position_ms` so consumers don't re-derive it from track state;
        /// `None` when the track's length is unknown.
        duration_ms: Option<u64>,
        track_id: String,
    },
    /// Playback took a seek the seek bar made on the track, whether it moved
    /// the track, left it where it was or ended playback: the track's
    /// [`PlaybackPosition::seeks`] counts it.
    SeekTaken {
        track_id: String,
    },
    /// Decode stats for a track that finished or was stopped.
    DecodeStats {
        track_id: String,
        error_count: u32,
        samples_decoded: u64,
    },
    /// Preview state changed (playing, paused, finished, idle).
    PreviewStateChanged(PreviewState),
    /// Preview position tick (decoupled from state so ticks don't imply playing).
    PreviewPositionUpdate {
        position_ms: u64,
        motion: PositionMotion,
    },
    /// The preview's stream was rebuilt at a new position, by a seek: the
    /// position moved, and the seek is applied.
    PreviewSeeked {
        position_ms: u64,
    },
    /// The preview player took a seek the seek bar made on the preview,
    /// whether it moved the preview or ended it: the preview's
    /// [`PreviewPosition::seeks`] counts it.
    PreviewSeekTaken,
    /// A service ended and its end has been told: nothing of it follows, and
    /// whatever comes next is another service's.
    ServiceEnded,
}

impl PlaybackProgress {
    /// A position report at `position` of a track on `timeline`.
    pub(crate) fn position_update(
        timeline: TrackTimeline,
        track_id: String,
        position: StreamPosition,
        motion: PositionMotion,
    ) -> Self {
        Self::PositionUpdate {
            position_ms: timeline.track_time(position).as_millis(),
            duration_ms: timeline.duration_ms(),
            track_id,
            motion,
        }
    }

    /// The display moved to `position` of a track on `timeline` without a
    /// state change.
    pub(crate) fn seeked(
        timeline: TrackTimeline,
        track_id: String,
        position: StreamPosition,
    ) -> Self {
        Self::Seeked {
            position_ms: timeline.track_time(position).as_millis(),
            duration_ms: timeline.duration_ms(),
            track_id,
        }
    }

    /// A preview position report at `position`.
    pub(crate) fn preview_position(position: StreamPosition, motion: PositionMotion) -> Self {
        Self::PreviewPositionUpdate { position_ms: position.as_millis(), motion }
    }

    /// The preview's stream rebuilt at `position`.
    pub(crate) fn preview_seeked(position: StreamPosition) -> Self {
        Self::PreviewSeeked { position_ms: position.as_millis() }
    }
}

/// Emit a progress event to subscribers. Logs at warn-level if no subscribers
/// remain (the progress fan-out task has shut down).
pub(crate) fn emit_progress(tx: &ProgressSender, event: PlaybackProgress) {
    if let Err(err) = tx.send(event) {
        warn!("playback progress channel closed; dropped {:?}", err.0);
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
