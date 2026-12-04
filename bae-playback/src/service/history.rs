use super::renderer::ObservedStatus;
use super::*;
use bae_members::history::{HistoryPlay, PlayRecordError};
use std::time::Duration;

pub(super) struct Listening {
    play: HistoryPlay,
    meter: ListeningMeter,
    saved: Duration,
}

pub(super) struct BufferedListening {
    listening: Listening,
    tail: Option<AudibleTail>,
}

struct AudibleTail {
    fmt: Arc<TrackFmt>,
    position: StreamPosition,
    finishes_at: time::UtcDateTime,
    /// When the play comes to count as played partway through the tail, and
    /// so is due a save: the tail is heard at the rate it plays. `None` when
    /// it already counted, or counts only at the tail's end or not at all.
    /// Cleared once passed.
    qualifies_at: Option<time::UtcDateTime>,
}

impl AudibleTail {
    /// The next moment this tail makes a save due.
    fn next_due(&self) -> time::UtcDateTime {
        self.qualifies_at.map_or(self.finishes_at, |at| at.min(self.finishes_at))
    }
}

impl BufferedListening {
    fn advance(&mut self, now: time::UtcDateTime) {
        let Some(tail) = &self.tail else {
            return;
        };
        let remaining = if now < tail.finishes_at {
            Duration::try_from(tail.finishes_at - now)
                .expect("a future audio deadline has positive duration")
        } else {
            Duration::ZERO
        };
        self.listening.observe_local(tail.fmt.clone(), tail.position.saturating_sub(remaining));
        if remaining.is_zero() {
            self.tail = None;
        } else if let Some(tail) = &mut self.tail {
            tail.qualifies_at = tail.qualifies_at.filter(|at| *at > now);
        }
    }
}

/// Which plays a save writes.
#[derive(Clone, Copy)]
enum ListeningSave {
    /// Every play whose played time changed since its last save.
    Changed,
    /// Only plays that newly count as played or whose audio has finished.
    Due,
}

enum ListeningMeter {
    Local(Option<(Arc<TrackFmt>, Duration)>),
    Remote { position: StreamPosition, reported_at: time::UtcDateTime },
}

impl Listening {
    fn observe_local(&mut self, fmt: Arc<TrackFmt>, position: StreamPosition) {
        if fmt.track_id != self.play.entry().track_id {
            return;
        }
        // Count only the track body; generated and stored pregaps precede INDEX 01.
        let start = fmt.starts_at.max(fmt.timeline.track_start()).as_duration();
        let heard = position.as_duration().saturating_sub(start);
        let previous = match &self.meter {
            ListeningMeter::Local(Some((previous, amount))) if Arc::ptr_eq(previous, &fmt) => {
                *amount
            }
            _ => Duration::ZERO,
        };
        self.play.set_played(self.play.entry().played + heard.saturating_sub(previous));
        self.meter = ListeningMeter::Local(Some((fmt, heard.max(previous))));
    }
}

impl PlaybackService {
    pub(super) async fn begin_listening(&mut self) -> bool {
        if self.listening.is_some() {
            return true;
        }
        let PlaybackSlot::Active(cur) = &self.slot else {
            return true;
        };
        if !matches!(cur.phase, TrackPhase::Playing) {
            return true;
        }
        let track = cur.prepared.track_id.clone();
        let position = cur.position;
        let duration = cur.prepared.timeline.duration();
        let now = self.clock.now();
        let zone = self.local_zone.borrow().clone();
        let offset = zone
            .ok_or_else(|| crate::LocalZoneError("the app told playback no time zone".into()))
            .and_then(|zone| zone.offset_at(now));
        let played_on = match offset {
            Ok(offset) => now.to_offset(offset).date(),
            // A bug: the app tells its zone when it opens the library, and
            // answers with an offset. It reaches the crash reporter, and the
            // track plays without a history row.
            Err(error) => {
                self.diagnostics.report_bug("take a play's day in the device's time zone", &error);
                return true;
            }
        };
        match self.profiles.begin_play(self.ids.new_id(), &track, duration, now, played_on).await {
            // The person keeps no listening history: nothing of this play is metered.
            Ok(None) => true,
            // A bug: every registered member has a profile. It reaches the
            // crash reporter, and the track plays without a history row.
            Err(error @ (PlayRecordError::NoMember | PlayRecordError::NoProfile(_))) => {
                self.diagnostics.report_bug("begin a play's history row", &error);
                true
            }
            Ok(Some(play)) => {
                let meter = if self.renderer.is_remote() {
                    ListeningMeter::Remote { position, reported_at: now }
                } else {
                    ListeningMeter::Local(None)
                };
                self.listening = Some(Listening { play, meter, saved: Duration::ZERO });
                true
            }
            Err(error) => {
                self.listening_failed(error.into());
                false
            }
        }
    }

    pub(super) fn capture_listening_position(&mut self) {
        let Some(listening) = &mut self.listening else {
            return;
        };
        if self.renderer.is_remote() {
            // What the device has played since its last status, worked out
            // from that status: the play is credited up to this moment.
            self.observe_remote_now();
            return;
        }
        if let Some(output) = &self.output {
            let (fmt, mut position) = output.source.lock().unwrap().position_event();
            if let Some(delay) = self.renderer.airplay_delay() {
                position = position.saturating_sub(delay.unheard);
            }
            listening.observe_local(fmt, position);
        }
    }

    pub(super) fn observe_listening_position(
        &mut self,
        fmt: Arc<TrackFmt>,
        position: StreamPosition,
    ) {
        if let Some(listening) = &mut self.listening {
            listening.observe_local(fmt, position);
        }
    }

    pub(super) fn finish_listening_audio(&mut self, fmt: Arc<TrackFmt>, samples: u64) {
        let PlaybackSlot::Active(cur) = &self.slot else {
            return;
        };
        let Some(listening) = &mut self.listening else {
            return;
        };
        if listening.play.entry().track_id != fmt.track_id {
            return;
        }
        let decoded = bae_util::sample_time::frame_start(
            samples / u64::from(cur.prepared.channels),
            cur.prepared.sample_rate,
        );
        let position = fmt.starts_at + decoded;
        listening.play.finish_at(
            position.as_duration().saturating_sub(fmt.timeline.track_start().as_duration()),
        );
        if let Some(delay) = self.renderer.airplay_delay() {
            listening.observe_local(fmt.clone(), position.saturating_sub(delay.unheard));
            let listening = self.listening.take().expect("the finishing play is present");
            let now = self.clock.now();
            let finishes_at = now
                + time::Duration::try_from(delay.latency)
                    .expect("receiver latency fits a clock deadline");
            // A tail that starts before the track body is heard slower at
            // first, so this can come early; the save is then due at the end.
            let qualifies_at = listening
                .play
                .left_to_qualify()
                .and_then(|left| time::Duration::try_from(left).ok())
                .map(|left| now + left)
                .filter(|at| *at < finishes_at);
            self.buffered_listening.push(BufferedListening {
                listening,
                tail: Some(AudibleTail { fmt, position, finishes_at, qualifies_at }),
            });
        } else {
            listening.observe_local(fmt, position);
        }
    }

    /// The next moment audio still in an AirPlay receiver makes something due,
    /// or the play on a device comes to count as played:
    /// a finished play whose audio has been heard, or comes to count as played,
    /// and saves; a drained track whose last audio has been heard, and
    /// completes. The run loop waits for it, then checkpoints and publishes.
    pub(super) fn audible_deadline(&self) -> Option<time::UtcDateTime> {
        let completing = matches!(
            &self.slot,
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Completed)
        );
        let completion =
            self.audible_completion.as_ref().filter(|_| completing).map(|c| c.audible_at);
        self.buffered_listening
            .iter()
            .filter_map(|buffered| buffered.tail.as_ref().map(AudibleTail::next_due))
            .chain(completion)
            .chain(self.remote_qualifies_at())
            .min()
    }

    /// Save plays at a boundary: pause, seek, finish. Each save is a synced
    /// library write, so audio progress between boundaries goes through
    /// `checkpoint_listening` instead.
    pub(super) async fn persist_listening(&mut self) -> bool {
        self.save_listening(ListeningSave::Changed).await
    }

    /// Save what audio progress alone makes due: a play that has just come
    /// to count as played, and a finished play whose audio has now been
    /// heard. Saving every change would write continuously while audio plays.
    pub(super) async fn checkpoint_listening(&mut self) -> bool {
        self.save_listening(ListeningSave::Due).await
    }

    async fn save_listening(&mut self, save: ListeningSave) -> bool {
        let now = self.clock.now();
        let mut failures = Vec::new();
        if let Some(listening) = &mut self.listening {
            let due = match save {
                ListeningSave::Changed => true,
                ListeningSave::Due => listening.saved.is_zero(),
            };
            if due {
                if let Err(error) = persist(&self.profiles, listening).await {
                    failures.push(error);
                }
            }
        }
        for buffered in &mut self.buffered_listening {
            buffered.advance(now);
            let due = match save {
                ListeningSave::Changed => true,
                ListeningSave::Due => buffered.tail.is_none() || buffered.listening.saved.is_zero(),
            };
            if due {
                if let Err(error) = persist(&self.profiles, &mut buffered.listening).await {
                    failures.push(error);
                }
            }
        }
        self.buffered_listening.retain(|buffered| buffered.tail.is_some());
        let succeeded = failures.is_empty();
        for error in failures {
            self.listening_failed(error.into());
        }
        succeeded
    }

    /// A receiver flush discards queued sound. Freeze each completed play at
    /// what was audible and skip the current decoder's unplayed send-ahead.
    pub(super) fn discard_buffered_listening(&mut self) {
        let now = self.clock.now();
        for buffered in &mut self.buffered_listening {
            buffered.advance(now);
            buffered.tail = None;
        }
        if !self.renderer.is_airplay() {
            return;
        }
        self.capture_listening_position();
        if let (Some(listening), Some(output)) = (&mut self.listening, &self.output) {
            let (fmt, position) = output.source.lock().unwrap().position_event();
            if fmt.track_id == listening.play.entry().track_id {
                let start = fmt.starts_at.max(fmt.timeline.track_start()).as_duration();
                let sent = position.as_duration().saturating_sub(start);
                listening.meter = ListeningMeter::Local(Some((fmt, sent)));
            }
        }
    }

    pub(super) async fn finish_listening(&mut self) {
        self.persist_listening().await;
        self.listening = None;
    }

    pub(super) fn reset_remote_listening_position(&mut self, position: StreamPosition) {
        if let Some(listening) = &mut self.listening {
            listening.meter = ListeningMeter::Remote { position, reported_at: self.clock.now() };
        }
    }

    /// Credit the play with what the device has played by now, worked out from
    /// its last status. Nothing without a status.
    pub(super) fn observe_remote_now(&mut self) {
        let now = self.clock.now();
        let Some(ObservedStatus { status, observed_at }) = self.renderer.last_remote_status()
        else {
            return;
        };
        let Some(position) = status.position_at(observed_at, now) else {
            return;
        };
        let playing = matches!(status.player_state, crate::renderer::RendererPlayerState::Playing);
        self.observe_remote_listening(StreamPosition::from_duration(position), playing, now);
    }

    /// The moment the remote play comes to count as played, from the last
    /// status and what the play has been credited so far: when the position
    /// has reached the track body and the time left to qualify has passed. The
    /// device's movement counts at most as fast as real time, as
    /// [`Self::observe_remote_listening`] counts it. `None` when the device
    /// isn't playing at a known rate, or the play already counts.
    pub(super) fn remote_qualifies_at(&self) -> Option<time::UtcDateTime> {
        let listening = self.listening.as_ref()?;
        let ListeningMeter::Remote { position, reported_at } = listening.meter else {
            return None;
        };
        let PlaybackSlot::Active(cur) = &self.slot else {
            return None;
        };
        let ObservedStatus { status, .. } = self.renderer.last_remote_status()?;
        let rate = status.rate.filter(|rate| *rate > 0.0 && rate.is_finite())?;
        if !matches!(status.player_state, crate::renderer::RendererPlayerState::Playing) {
            return None;
        }
        let left = listening.play.left_to_qualify()?;
        let to_body = cur
            .prepared
            .timeline
            .track_start()
            .as_duration()
            .saturating_sub(position.as_duration())
            .as_secs_f64()
            / rate;
        let after = (to_body + left.as_secs_f64() / rate).max(left.as_secs_f64());
        let after = Duration::try_from_secs_f64(after).ok()?;
        Some(reported_at + time::Duration::try_from(after).ok()?)
    }

    pub(super) fn observe_remote_listening(
        &mut self,
        position: StreamPosition,
        playing: bool,
        now: time::UtcDateTime,
    ) {
        let track_start = match &self.slot {
            PlaybackSlot::Active(cur) => cur.prepared.timeline.track_start().as_duration(),
            _ => return,
        };
        let Some(listening) = &mut self.listening else {
            return;
        };
        if let ListeningMeter::Remote { position: previous, reported_at } = listening.meter {
            if playing {
                // A device-side seek must not turn skipped positions into listening.
                let elapsed = match Duration::try_from(now - reported_at) {
                    Ok(elapsed) => elapsed,
                    Err(_) => {
                        warn!("playback clock moved backwards while reading remote listening");
                        Duration::ZERO
                    }
                };
                let moved = position
                    .as_duration()
                    .saturating_sub(track_start)
                    .saturating_sub(previous.as_duration().saturating_sub(track_start));
                listening.play.set_played(listening.play.entry().played + moved.min(elapsed));
            }
        }
        listening.meter = ListeningMeter::Remote { position, reported_at: now };
    }

    fn listening_failed(&self, error: PlaybackError) {
        error!("could not record listening history: {error}");
        self.fail_playback(PlaybackOperation::History, error.ui_reason());
    }
}

async fn persist(
    profiles: &bae_members::Profiles,
    listening: &mut Listening,
) -> Result<(), PlayRecordError> {
    if listening.play.qualifies()
        && listening.play.entry().played.as_millis() != listening.saved.as_millis()
    {
        profiles.record_play(&listening.play).await?;
        listening.saved = listening.play.entry().played;
    }
    Ok(())
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
