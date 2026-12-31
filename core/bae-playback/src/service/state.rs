use super::*;

impl PlaybackService {
    /// The current track's id, once one exists (Active in any phase). None while
    /// the slot is Stopped or still resolving a fresh load.
    pub(super) fn current_track_id(&self) -> Option<&str> {
        self.slot.current_track_id()
    }

    /// The current track and where its stream has played to; `None` without
    /// a current track.
    pub(super) fn current_track_position(&mut self) -> Option<(String, StreamPosition)> {
        self.catch_up_position();
        match &self.slot {
            PlaybackSlot::Active(cur) => Some((cur.prepared.track_id.clone(), cur.position)),
            _ => None,
        }
    }

    /// How far the current track has played from its start (INDEX 01): the
    /// time the player shows, negative while the pregap plays. `None` without a
    /// current track.
    pub(super) fn current_track_time(&mut self) -> Option<TrackTime> {
        self.catch_up_position();
        match &self.slot {
            PlaybackSlot::Active(cur) => Some(cur.prepared.timeline.track_time(cur.position)),
            _ => None,
        }
    }

    /// `position` of the stream as the person hears it. On AirPlay the drain
    /// has pulled (and the stream sent) audio the receiver has not played
    /// yet, which the position stays behind by.
    pub(super) fn heard(&self, position: StreamPosition) -> StreamPosition {
        match self.renderer.airplay_delay() {
            Some(delay) => position.saturating_sub(delay.unheard),
            None => position,
        }
    }

    /// Where the current track is at this moment, read from this device's
    /// output or worked out from a receiver's last status. `None` when
    /// neither says.
    fn position_now(&self) -> Option<StreamPosition> {
        let PlaybackSlot::Active(cur) = &self.slot else {
            return None;
        };
        if self.renderer.is_remote() {
            let ObservedStatus { status, observed_at } = self.renderer.last_remote_status()?;
            return status
                .position_at(observed_at, self.clock.now())
                .map(StreamPosition::from_duration);
        }
        let output = self.output.as_ref()?;
        let (fmt, position) = output.source.lock().unwrap().position_event();
        // An output past a crossing playback has not taken up yet reads the
        // next track.
        (fmt.track_id == cur.prepared.track_id).then(|| self.heard(position))
    }

    /// Move a playing track's position to where it is now: an output reports
    /// every [`crate::POSITION_REPORT_INTERVAL_MS`], and a receiver only as
    /// its statuses arrive.
    pub(super) fn catch_up_position(&mut self) {
        let playing = matches!(
            &self.slot,
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Playing)
        );
        if !playing {
            return;
        }
        if let Some(position) = self.position_now() {
            if let PlaybackSlot::Active(cur) = &mut self.slot {
                cur.position = position;
            }
        }
    }

    /// Pause the current track and report where it stopped, so what shows it
    /// stands there. Nothing without a current track.
    pub(super) fn pause_current_track(&mut self) {
        let PlaybackSlot::Active(cur) = &mut self.slot else {
            return;
        };
        let was_playing = matches!(cur.phase, TrackPhase::Playing);
        cur.phase = TrackPhase::Paused(PausePhase::Manual);
        self.end_silence();
        // The output stops pulling before its position is read.
        self.sync_audio_state();
        if was_playing {
            if let Some(position) = self.position_now() {
                if let PlaybackSlot::Active(cur) = &mut self.slot {
                    cur.position = position;
                    let event = PlaybackProgress::position_update(
                        cur.prepared.timeline,
                        cur.prepared.track_id.clone(),
                        position,
                        PositionMotion::Held,
                    );
                    emit_progress(&self.progress_tx, event);
                }
            }
        }
        self.emit_state();
    }

    /// The output ran dry at `position` of the playing track: what shows the
    /// track stands there until audio flows again.
    pub(super) fn report_stalled_position(&mut self, position: StreamPosition) {
        let position = self.heard(position);
        let PlaybackSlot::Active(cur) = &mut self.slot else {
            return;
        };
        cur.position = position;
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::position_update(
                cur.prepared.timeline,
                cur.prepared.track_id.clone(),
                position,
                PositionMotion::Held,
            ),
        );
    }

    /// The output played audio. A load goes on waiting for a full ring, with
    /// what its output still played before it fell silent behind it.
    pub(super) fn audio_flowed(&mut self) {
        let loading = matches!(
            &self.slot,
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Loading { .. })
        );
        if !loading {
            self.end_silence();
        }
    }

    /// Whether a read of the current track's bytes failed for good.
    pub(super) fn current_read_failed(&self) -> bool {
        matches!(&self.slot, PlaybackSlot::Active(cur) if cur.prepared.read_failed())
    }

    /// Load the current track again at `position`, landing as it stands now:
    /// a read of its bytes failed for good, so its buffers bring no more.
    pub(super) async fn load_afresh(&mut self, position: StreamPosition) {
        let PlaybackSlot::Active(cur) = &self.slot else {
            return;
        };
        let (track_id, target) = (cur.prepared.track_id.clone(), cur.phase.target());
        self.play_track(&track_id, TrackStart::Position(position), target, TrackTransition::Manual)
            .await;
    }

    /// Play the current track on from its place by loading it again.
    pub(super) async fn play_afresh(&mut self) {
        let PlaybackSlot::Active(cur) = &mut self.slot else {
            return;
        };
        cur.phase = TrackPhase::Playing;
        let position = cur.position;
        self.load_afresh(position).await;
    }

    /// Turn the current track toward playing: at once when its output has
    /// audio, and once it has enough otherwise.
    pub(super) fn play_on(&mut self) {
        let dry = !self.renderer.is_remote()
            && self.output.as_ref().is_some_and(|out| out.source.lock().unwrap().is_dry());
        let PlaybackSlot::Active(cur) = &mut self.slot else {
            return;
        };
        if !dry {
            cur.phase = TrackPhase::Playing;
        } else if let TrackPhase::Loading { target, .. } = &mut cur.phase {
            *target = PlayTarget::Playing;
            self.begin_silence();
        } else {
            self.begin_silence();
            self.await_audio();
        }
    }

    /// Whether the person hears the current track on this device, or will
    /// once it has audio.
    pub(super) fn is_listened_to(&self) -> bool {
        !self.renderer.is_remote()
            && matches!(
                &self.slot,
                PlaybackSlot::Active(cur) if cur.phase.intent() != PlayIntent::Paused
            )
    }

    /// Emit the current track's position as a `Seeked` progress event, once
    /// playback has applied a seek. Nothing without a current track.
    pub(super) fn emit_position_display(&self) {
        let PlaybackSlot::Active(cur) = &self.slot else {
            return;
        };
        let timeline = cur.prepared.timeline;
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::seeked(timeline, cur.prepared.track_id.clone(), cur.position),
        );
    }

    /// The track playback loads now, or `None` while it loads none.
    fn loading_track(&self) -> Option<LoadingTrack> {
        match &self.slot {
            PlaybackSlot::Loading(track) => Some(track.clone()),
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Loading { .. }) => {
                Some(LoadingTrack::Prepared(PlayingTrack::from_prepared(&cur.prepared)))
            }
            PlaybackSlot::Stopped | PlaybackSlot::Active(_) => None,
        }
    }

    /// Count a load on this device as a change on its way until it lands: the
    /// `TrackReady` that turns it into playing or paused comes after the
    /// command that started it. A load that waits on storage or on a remote
    /// device is what the screens show meanwhile, and counts nothing.
    pub(super) fn follow_load(&mut self) {
        let under_way = !self.renderer.is_remote()
            && self
                .loading_track()
                .is_some_and(|track| !self.file_buffers.waits_for_a_fetch(track.track_id()));
        if !under_way {
            self.load_under_way = None;
        } else if self.load_under_way.is_none() {
            self.load_under_way = Some(self.store.undelivered_changes().start());
        }
    }

    /// Return the current slot as the public `PlaybackState`. A loading
    /// state also says whether its track waits on storage. The state
    /// leaves out the position: `PositionUpdate` and `Seeked` events carry
    /// it.
    pub(super) fn playback_state(&self) -> PlaybackState {
        if let Some(track) = self.loading_track() {
            return PlaybackState::Loading {
                waits_on_storage: self.file_buffers.waits_for_a_fetch(track.track_id()),
                track,
            };
        }
        match &self.slot {
            PlaybackSlot::Stopped => PlaybackState::Stopped,
            PlaybackSlot::Loading(_) => {
                unreachable!("loading_track returns a loading slot's track")
            }
            PlaybackSlot::Active(cur) => match &cur.phase {
                TrackPhase::Loading { .. } => {
                    unreachable!("loading_track returns a loading phase's track")
                }
                TrackPhase::Playing => {
                    PlaybackState::Playing { track: PlayingTrack::from_prepared(&cur.prepared) }
                }
                TrackPhase::Paused(pause) => PlaybackState::Paused {
                    track: PlayingTrack::from_prepared(&cur.prepared),
                    reason: pause.to_reason(),
                },
                // A Completed track emits no public state — the machine leaves
                // Completed via AutoAdvance / stop / side-pause, each emitting its
                // own terminal state. This arm is the assertion that nothing calls
                // `emit_state` while Completed.
                TrackPhase::Completed => {
                    unreachable!("Completed is never emitted as a public state")
                }
            },
        }
    }

    /// The ONLY place a `StateChanged` is emitted. Every transition mutates the
    /// slot (and syncs the atomic), then calls this. Emitting while the current
    /// track is Completed is a bug — `playback_state` treats it as unreachable.
    pub(super) fn emit_state(&self) {
        let state = self.playback_state();
        if matches!(state, PlaybackState::Stopped) {
            self.file_buffers.clear_playing();
        }
        emit_progress(&self.progress_tx, PlaybackProgress::StateChanged { state });
    }

    /// While playback loads a track, emit the state again, so the state says
    /// whether the load waits on storage now.
    pub(super) fn show_storage_wait(&self) {
        if self.loading_track().is_some() {
            self.emit_state();
        }
    }

    /// Write the shared `AudioState` atomic as a projection of the slot. The
    /// atomic is the realtime plane the audio callback reads lock-free every
    /// buffer; the slot is the truth. Call after every slot/phase mutation.
    pub(super) fn sync_audio_state(&self) {
        use crate::audio_output::AudioState;
        let projected = match &self.slot {
            PlaybackSlot::Stopped => AudioState::Stopped,
            // A load is in flight. The output stream persists across the
            // transition, so its callback keeps running — project silence until
            // the load's track attaches and install runs this again with the
            // resolved intent. This is what keeps the old ring from leaking audio
            // during play_track's swap and seek's rebuild.
            PlaybackSlot::Loading(_) => AudioState::Stopped,
            // A track loading toward playing stays silent until it is ready:
            // its first samples would otherwise sound, and run out, while the
            // next window of its file is still on its way.
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Loading { .. }) => {
                AudioState::Paused
            }
            PlaybackSlot::Active(cur) => match cur.phase.intent() {
                PlayIntent::Playing => AudioState::Playing,
                PlayIntent::Paused => AudioState::Paused,
                PlayIntent::Stopped => AudioState::Stopped,
            },
        };
        self.audio_output.set_state(projected);
    }

    /// The play/pause intent to carry to a track we switch to (Next / Previous /
    /// restart). A side-pause is meaningless for a different track, so it
    /// collapses to a plain manual pause; Completed carries Playing.
    pub(super) fn current_play_target(&self) -> PlayTarget {
        match &self.slot {
            PlaybackSlot::Active(cur) => match cur.phase.target() {
                PlayTarget::Playing => PlayTarget::Playing,
                PlayTarget::Paused(_) => PlayTarget::Paused(PausePhase::Manual),
            },
            _ => PlayTarget::Playing,
        }
    }

    /// Whether the current track is paused at a physical-side boundary.
    pub(super) fn is_side_paused(&self) -> bool {
        matches!(
            &self.slot,
            PlaybackSlot::Active(cur)
                if matches!(cur.phase, TrackPhase::Paused(PausePhase::SideEnded(_)))
        )
    }

    /// Resolve a load's `TrackReady`: if it matches the current Loading phase's
    /// generation, advance the phase to that load's target (Playing/Paused) and
    /// emit. A stale generation (a superseded load, or a pause/preview that
    /// collapsed the Loading phase) is dropped.
    pub(super) async fn resolve_track_ready(
        &mut self,
        track_id: String,
        generation: LoadGeneration,
    ) {
        let resolved = match &mut self.slot {
            PlaybackSlot::Active(cur) => match &cur.phase {
                TrackPhase::Loading { generation: live, .. } if *live == generation => {
                    if let TrackPhase::Loading { target, .. } =
                        std::mem::replace(&mut cur.phase, TrackPhase::Playing)
                    {
                        cur.phase = target.into_track_phase();
                    }
                    true
                }
                _ => false,
            },
            _ => false,
        };
        if resolved {
            self.end_silence();
            self.renderer.reanchor_airplay();
            if !self.begin_listening().await {
                self.stop().await;
                return;
            }
            // This load reached Playing: if it's the one we timed, ship the
            // time-to-first-audio and clear the measurement.
            if self.first_audio_pending.as_ref().is_some_and(|m| m.generation == generation) {
                let measurement = self.first_audio_pending.take().expect("just checked Some");
                self.record_telemetry(TelemetryEvent::FirstAudio {
                    track_id: LocalId(measurement.track_id),
                    wait: measurement.started_at.elapsed(),
                });
            }
            self.sync_audio_state();
            self.emit_state();
        } else {
            debug!(track_id, "ignoring stale TrackReady from an abandoned load");
        }
    }

    /// Read what the tables hold for a service to take up. A failed read is
    /// told as a playback error and leaves the volume and the repeat mode
    /// unread: the output stays as it opened, and [`Self::play_track`] reads
    /// them again before anything plays.
    async fn read_start(&mut self) -> Option<PlaybackStart> {
        match crate::tables::playback_start(&self.store).await {
            Ok(start) => Some(start),
            Err(e) => {
                self.level_unread = true;
                self.repeat_unread = true;
                self.report_unread("read the saved playback state", e);
                None
            }
        }
    }

    /// Tell that a read playback needs couldn't be made.
    fn report_unread(&self, reading: &str, error: bae_store::DbError) {
        error!("couldn't {reading}: {error}");
        self.telemetry_playback_failed(PlaybackOperation::LoadContext);
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::PlaybackError { reason: PlaybackError::from(error).ui_reason() },
        );
    }

    /// Take up how the table says the queue repeats.
    fn take_up_repeat(&mut self, repeat: RepeatMode) {
        self.playback_queue.take_up_repeat(repeat);
        self.repeat_unread = false;
    }

    /// Take up the volume and mute `playback_level` kept; whether they could be
    /// read. A level that couldn't is told as a playback error and stays
    /// unread.
    fn take_up_level(&mut self, level: Result<(crate::Volume, bool), bae_store::DbError>) -> bool {
        let (volume, is_muted) = match level {
            Ok(level) => level,
            Err(e) => {
                self.level_unread = true;
                self.report_unread("read the volume to resume", e);
                return false;
            }
        };
        self.level_unread = false;
        // The saved level is what the UI shows even when the session was muted —
        // that is the level unmuting puts back — so `VolumeChanged` carries it
        // either way. The mute is announced, muted or not: after a service
        // ended, the row says that service's mute, which a full disk can have
        // left out of the kept level.
        self.volume.restore(volume, is_muted, &self.audio_output);
        emit_progress(&self.progress_tx, PlaybackProgress::VolumeChanged { volume: volume.get() });
        emit_progress(&self.progress_tx, PlaybackProgress::MuteChanged { is_muted });
        true
    }

    /// Read again what a failed read left unread of the repeat mode and the
    /// volume; whether nothing is left unread. A level the person set since
    /// stays.
    pub(super) async fn take_up_unread_settings(&mut self) -> bool {
        let Some(start) = self.read_start().await else {
            return false;
        };
        self.take_up_repeat(start.repeat);
        !self.level_unread || self.take_up_level(start.level)
    }

    /// Take up what the tables and rows hold, as the library opens or after
    /// another service ended: the repeat mode and the volume, which outlive a
    /// stop, and the entry the resume row holds, loaded paused at its saved
    /// position over the queue the tables hold. A deleted track left no entry
    /// to resume. When the row or the volume can't be read, nothing resumes,
    /// the person is told why, and the row stays as it is.
    pub(super) async fn restore_saved_playback(&mut self) {
        let Some(start) = self.read_start().await else {
            self.resume_unread = true;
            return;
        };
        self.take_up_repeat(start.repeat);
        let level_taken_up = self.take_up_level(start.level);
        let resume = match start.resume {
            Ok(Some(resume)) => resume,
            Ok(None) => return,
            Err(e) => {
                self.resume_unread = true;
                self.report_unread("read the saved playback state", e);
                return;
            }
        };
        if !level_taken_up {
            self.resume_unread = true;
            return;
        }

        info!("Restoring playback state: entry={:?}", resume.current);
        self.playback_queue.take_up_current(resume.current);
        // Start the current track paused at the saved position, or at its start
        // without one; loading it paused shows that position.
        if let Some(track_id) = self.playback_queue.current_track_id().map(str::to_string) {
            let track_start = resume
                .position_ms
                .map(|position| TrackStart::Position(StreamPosition::from_millis(position)))
                .unwrap_or(TrackStart::Direct);
            // Paused target: `play_track` ships no `TrackStarted`, so the
            // transition here is unused — a manual restore into pause.
            self.play_track(
                &track_id,
                track_start,
                PlayTarget::Paused(PausePhase::Manual),
                TrackTransition::Manual,
            )
            .await;
        }

        // A resume with nothing left to play clears the row now rather than
        // leaving it until the next change.
        self.persist_playback_state().await;

        info!("Playback state restored");
        let context_tracks =
            usize::try_from(start.context_tracks).expect("the context lane's rows fit a usize");
        self.telemetry_playback_started(PlaybackStartSource::Restored, context_tracks);
    }

    /// Build the device-local `playback_state` row from the entry playing and
    /// where it stands, and save it — or clear it when playback has stopped.
    /// The queue itself is in its own tables; none of this syncs.
    ///
    pub(super) async fn write_playback_state(&mut self) -> Result<(), bae_store::DbError> {
        // Every call writes (or clears) the row, so it resets what the per-tick
        // save in `handle_position_event` counts from — including the persist a
        // track change already does, which is why a new track's first periodic
        // write waits until it has played a second rather than firing at once.
        // Nothing to resume: the slot is Stopped, or the track drained naturally
        // (Completed). A Loading or playing/paused Active track writes the row.
        // A resume point that was never taken up stays until playback saves
        // one of its own.
        self.catch_up_position();
        if self.resume_unread && matches!(&self.slot, PlaybackSlot::Stopped) {
            return Ok(());
        }
        let nothing_to_resume = matches!(&self.slot, PlaybackSlot::Stopped)
            || matches!(
                &self.slot,
                PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Completed)
            );
        if nothing_to_resume {
            self.persisted_position = None;
            return self.playback_queue.clear_playback_state().await;
        }
        self.persisted_position = match &self.slot {
            PlaybackSlot::Active(cur) => Some(cur.position),
            _ => None,
        };
        self.resume_unread = false;
        let position_ms = self.persisted_position.map(StreamPosition::as_millis);
        self.playback_queue.save_playback_state(position_ms).await
    }

    pub(super) async fn persist_playback_state(&mut self) {
        if let Err(error) = self.write_playback_state().await {
            self.report_playback_state_save_failure(&error);
        }
    }

    pub(super) fn report_playback_state_save_failure(&self, error: &bae_store::DbError) {
        self.diagnostics.report_failure("save the playback state", error);
        self.telemetry_anomaly(AnomalyKind::ResumePersistFailed);
    }

    /// Set the output volume. While playing remotely, the device's volume is set
    /// too so it stays in step and survives the handoff back to local. Unmutes on
    /// a non-zero level, and always emits `VolumeChanged`.
    pub(super) fn set_volume(&mut self, volume: crate::Volume) {
        self.set_volume_live(volume);
        emit_progress(&self.progress_tx, PlaybackProgress::VolumeChanged { volume: volume.get() });
    }

    /// Move the output to `volume` while a slider is dragged, the device too
    /// while playing remotely. The level is announced, and so stored, once, by
    /// the `set_volume` the drag ends with; lifting a mute is announced here,
    /// since the screens show it at once.
    pub(super) fn set_volume_live(&mut self, volume: crate::Volume) {
        // A level the person sets is the level.
        self.level_unread = false;
        let lifted_mute = self.volume.set(volume, &self.audio_output);
        self.renderer.set_remote_volume(volume);
        if lifted_mute {
            emit_progress(&self.progress_tx, PlaybackProgress::MuteChanged { is_muted: false });
        }
    }

    /// Mute or unmute. Already in that state means nothing changes and nothing
    /// emits. Otherwise the new audible level comes back — zero on mute, the
    /// level from before the mute on unmute. Receiver mute is flaky across
    /// devices, so the remote device follows that level rather than a mute
    /// command of its own. The level the person set is unchanged, and is what
    /// screens show beside the mute.
    pub(super) fn set_muted(&mut self, muted: bool) {
        if let Some(level) = self.volume.set_muted(muted, &self.audio_output) {
            self.renderer.set_remote_volume(level);
            emit_progress(&self.progress_tx, PlaybackProgress::MuteChanged { is_muted: muted });
        }
    }

    pub(super) async fn pause(&mut self) {
        // Apply what the output reported before this pause first, so no
        // earlier position follows the one the pause reports.
        self.drain_current_audio_events().await;
        // While playing remotely, the device holds playback: pause it too.
        self.renderer.pause_remote();
        // On AirPlay, decode is local: `sync_audio_state` below stops the sink
        // pulling, and a FLUSH drops the receiver's buffered audio so resume
        // starts clean rather than replaying the ~2 s already sent.
        // Pausing during a load collapses the Loading phase to Paused, so the
        // pending TrackReady no longer matches and is ignored. A Stopped or
        // still-resolving slot is a no-op (nothing is playing to pause).
        self.pause_current_track();
        self.discard_buffered_listening();
        self.renderer.flush_airplay();
    }

    pub(super) async fn resume(&mut self) {
        // An explicit resume of the main player dismisses any preview.
        if self.preview.is_active() {
            self.stop_preview_for_main_playback();
        }

        if self.is_side_paused() {
            self.resume_from_side_pause().await;
            return;
        }

        // Pausing at a drained track flushed its receiver tail. Resume advances
        // that completed track instead of restarting an exhausted decoder.
        if let Some(completion) = self.audible_completion.take() {
            let track_id = completion.fmt.track_id.clone();
            self.publish_completion(completion.fmt, completion.errors, completion.samples);
            self.handle_auto_advance(track_id).await;
            return;
        }
        // Ask the system before anything plays. A refusal leaves the track
        // where it is and tells every UI, which may have shown it playing.
        if matches!(self.slot, PlaybackSlot::Active(_)) && !self.audio_focus_granted() {
            self.emit_state();
            return;
        }
        // A track that loaded paused has no stream on the device yet.
        if !self.open_stream_to_resume() {
            return;
        }
        if self.current_read_failed() {
            self.play_afresh().await;
            return;
        }
        // A receiver's last status is from before this resume.
        self.renderer.forget_remote_status();
        // Capture the listener before allowing the renderer to consume more audio.
        self.play_on();
        if !self.begin_listening().await {
            self.stop().await;
            return;
        }
        self.renderer.play_remote();
        // On AirPlay, re-anchor the pacing after the FLUSH so the resumed stream
        // starts fresh rather than bursting to catch a clock that ran during the
        // pause. Asked before the state goes Playing: the sender wakes on that
        // change and must find the re-anchor already there.
        self.renderer.reanchor_airplay();
        if matches!(&self.slot, PlaybackSlot::Active(_)) {
            self.sync_audio_state();
            self.emit_state();
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
