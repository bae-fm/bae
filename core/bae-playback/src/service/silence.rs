//! The wait for audio of a track that is meant to play and has none: how it
//! shows, and when it ends.
//!
//! The playing track ran out of decoded audio, or loads and has none yet.
//! While it waits on storage, playback loads the track and plays on by itself
//! once as much audio is decoded as a start needs. When storage hasn't brought
//! that for [`STORAGE_PATIENCE`], the track stays loaded, paused at its place,
//! and the person is told why.
//!
//! With no wait on storage, the decoder has the bytes it needs. One that
//! decodes nothing for [`STALLED_AFTER`] is stuck for good, such as one blocked
//! on a byte buffer whose fill died, and playback stops with an error. A slow
//! decoder goes on decoding, which tells the two apart.

use super::*;
use time::UtcDateTime;

/// How long the person hears nothing of a track that waits on storage before
/// playback pauses.
const STORAGE_PATIENCE: time::Duration = time::Duration::seconds(60);

/// How long a decoder with nothing to wait for may decode nothing before it
/// counts as stuck.
const STALLED_AFTER: time::Duration = time::Duration::seconds(30);

/// One wait for audio.
pub(super) struct Silence {
    since: UtcDateTime,
    /// Whether the track waited on storage when last looked at.
    on_storage: bool,
    /// How much of the track was decoded when last looked at.
    decoded: Option<u64>,
    /// Since when no more of it was, leaving out the time it waited on
    /// storage.
    stalled_since: UtcDateTime,
}

impl PlaybackService {
    /// The track that is meant to play has no audio from this moment on.
    pub(super) fn begin_silence(&mut self) {
        let now = self.clock.now();
        self.silence = Some(Silence {
            since: now,
            on_storage: false,
            decoded: self.samples_decoded(),
            stalled_since: now,
        });
    }

    /// Audio flows again, or nothing is meant to play.
    pub(super) fn end_silence(&mut self) {
        self.silence = None;
    }

    /// How much of the track on this device's output has been decoded.
    fn samples_decoded(&self) -> Option<u64> {
        let output = self.output.as_ref()?;
        let samples = output.source.lock().unwrap().samples_decoded();
        Some(samples)
    }

    /// The output of the playing track ran dry at `position`.
    pub(super) fn ran_dry(&mut self, fmt: &TrackFmt, position: StreamPosition) {
        let playing = matches!(
            &self.slot,
            PlaybackSlot::Active(cur)
                if cur.prepared.track_id == fmt.track_id && matches!(cur.phase, TrackPhase::Playing)
        );
        if !playing {
            debug!(track_id = %fmt.track_id, "a track that no longer plays had run dry");
            return;
        }
        self.report_stalled_position(position);
        if self.silence.is_none() {
            self.record_telemetry(TelemetryEvent::PlaybackStarved {
                track_id: LocalId(fmt.track_id.clone()),
                track_time: fmt.timeline.track_time(position),
            });
            self.begin_silence();
        }
    }

    /// Show what a wait on storage makes of the current track: a playing one
    /// that has no audio loads until its audio is back, and one that loads
    /// toward a pause stands paused once its fetch was lost, since nothing is
    /// asked for again while nobody listens. The time a decoder may take starts
    /// as the wait ends, since it has its bytes from then on. The run loop calls
    /// this before it reads [`Self::silence_deadline`].
    pub(super) fn follow_storage_wait(&mut self) {
        let wait = self.storage_wait();
        let (now, decoded) = (self.clock.now(), self.samples_decoded());
        if let Some(silence) = &mut self.silence {
            if std::mem::replace(&mut silence.on_storage, wait.is_some()) && !silence.on_storage {
                silence.decoded = decoded;
                silence.stalled_since = now;
            }
        }
        let (Some(wait), PlaybackSlot::Active(cur)) = (wait, &mut self.slot) else {
            return;
        };
        match &cur.phase {
            TrackPhase::Playing if self.silence.is_some() => self.await_audio(),
            TrackPhase::Loading { target: PlayTarget::Paused(pause), .. }
                if wait.waits_for == bae_track_audio::StorageWaitFor::LostFetch =>
            {
                let pause = pause.clone();
                cur.phase = TrackPhase::Paused(pause);
            }
            _ => return,
        }
        self.sync_audio_state();
        self.emit_state();
    }

    /// Turn the current track to loading toward playing, which lasts until its
    /// output has as much audio as a start needs.
    pub(super) fn await_audio(&mut self) {
        let Some(output) = &self.output else { return };
        let ready = output.source.lock().unwrap().when_ready();
        let generation = self.next_load_generation();
        let PlaybackSlot::Active(cur) = &mut self.slot else { return };
        cur.phase = TrackPhase::Loading { generation, target: PlayTarget::Playing };
        let track_id = cur.prepared.track_id.clone();
        self.follow_readiness(track_id, generation, ready, Vec::new());
    }

    /// The current track's wait on storage, while it waits.
    fn storage_wait(&self) -> Option<bae_track_audio::StorageWait> {
        self.file_buffers.storage_wait(self.current_track_id()?)
    }

    /// When the silence comes to an end of its own, or `None` while audio
    /// flows.
    pub(super) fn silence_deadline(&self) -> Option<UtcDateTime> {
        let silence = self.silence.as_ref()?;
        Some(if silence.on_storage {
            silence.since + STORAGE_PATIENCE
        } else {
            silence.stalled_since + STALLED_AFTER
        })
    }

    /// The silence that ends at `deadline` lasted until then. Dropped when
    /// that is no longer when it ends.
    pub(super) async fn silence_lasted(&mut self, deadline: UtcDateTime) {
        if self.silence_deadline() != Some(deadline) {
            debug!("ignoring the end of a silence that is over");
            return;
        }
        let now = self.clock.now();
        let decoded = self.samples_decoded();
        let Some(silence) = &mut self.silence else { return };
        if silence.on_storage {
            self.pause_without_storage().await;
            return;
        }
        if silence.decoded != decoded {
            silence.decoded = decoded;
            silence.stalled_since = now;
            return;
        }
        let track_id = self.current_track_id().map(str::to_owned);
        error!(
            ?track_id,
            "the decoder decoded nothing for {STALLED_AFTER} with nothing to wait for"
        );
        self.fail_playback(
            PlaybackOperation::Starvation,
            crate::PlaybackErrorReason::internal(format!(
                "Playback stalled on track {track_id:?} for {STALLED_AFTER} with no progress"
            )),
        );
        self.stop().await;
    }

    /// Storage brought too little to play: pause the track at its place, and
    /// tell the person why. Play asks storage again.
    async fn pause_without_storage(&mut self) {
        warn!("storage brought no audio to play in {STORAGE_PATIENCE} of silence; pausing");
        self.telemetry_playback_failed(PlaybackOperation::Read);
        self.pause().await;
        self.capture_listening_position();
        self.persist_listening().await;
        self.persist_playback_state().await;
        let reason = self.why_storage_is_silent().await;
        emit_progress(&self.progress_tx, PlaybackProgress::StaysPaused { reason });
    }

    /// Why no audio came: the computer that keeps the library does not answer,
    /// or else storage can't be reached.
    async fn why_storage_is_silent(&self) -> crate::PlaybackErrorReason {
        match bae_store::network::computer_away(&self.store).await {
            Ok(Some(computer)) => {
                return crate::PlaybackErrorReason::ComputerNotReached { computer }
            }
            Ok(None) => {}
            Err(error) => {
                warn!("whether the computer that keeps the library answers can't be read: {error}");
            }
        }
        crate::PlaybackErrorReason::storage_unreachable(format!(
            "no audio came from storage for {STORAGE_PATIENCE}"
        ))
    }
}

#[cfg(test)]
#[path = "silence_tests.rs"]
mod tests;
