use super::*;

impl PlaybackService {
    /// Hand the current track's reader fetch priority over a preload's. Called
    /// wherever a track becomes the current one.
    pub(super) fn mark_current_foreground(&self) {
        if let PlaybackSlot::Active(cur) = &self.slot {
            self.file_buffers.mark_foreground(&cur.prepared);
        }
    }

    /// Mint a fresh load generation. Each fresh play or seek gets its own so a
    /// `TrackReady` from an abandoned load can be told from the live one.
    pub(super) fn next_load_generation(&mut self) -> LoadGeneration {
        let generation = LoadGeneration(self.load_generation_counter);
        self.load_generation_counter += 1;
        generation
    }

    pub(super) fn discard_preloaded_source(&mut self, source: PreloadedNextSource) {
        match source {
            PreloadedNextSource::Held(source) => source.cancel(),
            PreloadedNextSource::Staged => {
                if let Some(output) = &self.output {
                    output.source.lock().unwrap().cancel_staged_next();
                }
            }
        }
    }

    pub(super) fn retire_preloaded_track(&mut self) -> bool {
        let Some(preloaded) = self.preloaded_next.take() else {
            return false;
        };
        let PreloadedNext { prepared, source, cancel_token, .. } = preloaded;
        self.discard_preloaded_source(source);
        discard_preloaded_decoder(&prepared, &cancel_token);
        self.file_buffers.retire(prepared);
        true
    }

    pub(super) fn retire_current_track(&mut self) -> bool {
        if self.renderer.is_remote() {
            // A device's play is credited up to this moment while the slot
            // still holds the track the credit is measured on.
            self.capture_listening_position();
        }
        if let PlaybackSlot::Active(current) =
            std::mem::replace(&mut self.slot, PlaybackSlot::Stopped)
        {
            self.audible_completion = None;
            self.sync_audio_state();
            self.discard_buffered_listening();
            self.renderer.flush_airplay();
            self.capture_listening_position();
            current.decoder.cancel_token.store(true, std::sync::atomic::Ordering::Release);
            self.file_buffers.retire(current.prepared);
            true
        } else {
            false
        }
    }

    pub(super) fn discard_current_track(&mut self) {
        self.retire_current_track();
        self.file_buffers.release_retired(&HashSet::new());
    }

    pub(super) async fn start_decoder_and_install(
        &mut self,
        prepared: PlaybackPreparedTrack,
        decode: StreamDecodeParams,
        fmt: TrackFmt,
        generation: LoadGeneration,
        staged_next: StagedNextOnReplace,
        phase: TrackPhase,
        outgoing_decoder: Option<(TrackDecoder, Vec<SharedSparseBuffer>)>,
    ) -> Result<(), PlaybackError> {
        let starts_at = fmt.starts_at;
        let track_id = prepared.track_id.clone();
        let sample_rate = prepared.sample_rate;
        let channels = prepared.channels;

        // A seek replaces the decoder: the old reader's chunks stay held until the
        // new decoder is ready to play, so the seek reuses what the buffers hold.
        let seek_holds: Vec<_> = outgoing_decoder
            .iter()
            .flat_map(|(_, buffers)| buffers)
            .map(|buffer| buffer.keep_for_seek())
            .collect();
        let spawned = spawn_decoder(
            &self.diagnostics,
            DecoderSetup::new(
                decode,
                sample_rate,
                channels,
                "Streaming decode",
                DecodeFailureReport::TellService { commands: self.command_tx.clone() },
            ),
            |track_stream, handle, cancel_token, ready| (track_stream, handle, cancel_token, ready),
        );
        let (track_stream, handle, cancel_token, ready) = match spawned {
            Ok(parts) => parts,
            Err(error) => {
                if let Some((decoder, buffers)) = outgoing_decoder {
                    // The outgoing track is still the source's current one, and
                    // the callback is silenced, so its decoder may be parked on
                    // a full ring that only the sink's cancel frees. The failed
                    // load stops playback, so the staged next goes with it.
                    if let Some(output) = &self.output {
                        output.source.lock().unwrap().cancel();
                    }
                    cancel_and_join_decoder(
                        &self.diagnostics,
                        &decoder.cancel_token,
                        &buffers,
                        decoder.handle,
                    )
                    .await;
                }
                return Err(error);
            }
        };

        self.attach_track(track_stream, fmt, sample_rate, channels, staged_next);
        if let Err(error) = self.open_stream_to_play(&phase) {
            cancel_token.store(true, std::sync::atomic::Ordering::Release);
            for segment in &prepared.segments {
                segment.buffer().wake_readers();
            }
            drop(handle);
            if let Some((decoder, buffers)) = outgoing_decoder {
                cancel_and_join_decoder(
                    &self.diagnostics,
                    &decoder.cancel_token,
                    &buffers,
                    decoder.handle,
                )
                .await;
            }
            return Err(error);
        }

        self.follow_readiness(track_id, generation, ready, seek_holds);

        if let Some((decoder, buffers)) = outgoing_decoder {
            cancel_and_join_decoder(
                &self.diagnostics,
                &decoder.cancel_token,
                &buffers,
                decoder.handle,
            )
            .await;
        }

        self.install_active_track(
            prepared,
            TrackDecoder { handle, cancel_token },
            phase,
            starts_at,
        );
        Ok(())
    }

    /// Tell the loop once `ready` says that the load `generation` of `track_id`
    /// has enough audio to play. `seek_holds` keep what a seek's outgoing
    /// decoder held until then.
    pub(super) fn follow_readiness(
        &self,
        track_id: String,
        generation: LoadGeneration,
        ready: bae_audio::track_stream::ReadyReceiver,
        seek_holds: Vec<bae_audio::sparse_buffer::SeekHold>,
    ) {
        let command_tx = self.command_tx.clone();
        let progress_tx = self.progress_tx.clone();
        let watcher_diagnostics = self.diagnostics.clone();
        self.diagnostics.spawn_reported(
            &self.runtime,
            "wait for the track's first samples",
            async move {
                let _seek_holds = seek_holds;
                match ready.await {
                    Ok(()) => dispatch_command(
                        &command_tx,
                        PlaybackCommand::TrackReady { track_id, generation },
                    ),
                    Err(_) => {
                        debug!("ready watcher dropped before signal for track {track_id}")
                    }
                }
            },
            // The load would wait for its TrackReady forever: stop it with
            // an error instead.
            move |failed| {
                watcher_diagnostics
                    .event(TelemetryEvent::PlaybackFailed { operation: PlaybackOperation::Panic });
                emit_progress(
                    &progress_tx,
                    PlaybackProgress::PlaybackError {
                        reason: crate::PlaybackErrorReason::internal(failed),
                    },
                )
            },
        );
    }

    /// Drive playback down to Stopped after a mid-flight failure surfaced a
    /// `PlaybackError`. The self-handled failure paths in `play_track` emit
    /// `PlaybackError` AND call `stop()` synchronously before returning to
    /// the loop, so by the time this dequeues the slot is already Stopped and a
    /// second `stop()` would emit a duplicate Stopped — no-op there. A genuine
    /// mid-flight failure leaves the slot Active, so the teardown fires. The
    /// serial loop can't interleave a new load between `stop()` finishing and
    /// this running, so the guard is race-free. `stop()` emits no `PlaybackError`,
    /// so this can't feed back into the self-subscription that dispatched it.
    /// It reports no telemetry: it doesn't know which operation failed, and
    /// each failure's own site names it.
    pub(super) async fn halt_on_error(&mut self) {
        if matches!(self.slot, PlaybackSlot::Stopped) {
            debug!("HaltOnError: playback already stopped, nothing to halt");
        } else {
            self.stop().await;
        }
    }

    /// A track buffer's byte fill failed for good. What that breaks depends on
    /// which track the buffer feeds, which is why the fill reports here instead
    /// of straight to the UI:
    /// - the current track's bytes: nothing can play, so surface the error, which
    ///   dispatches `HaltOnError` and tears playback down. A paused track plays
    ///   nothing, so it stays as it is and the person is told nothing: Play loads
    ///   it afresh at its place (`play_afresh`), and reports the failure then if
    ///   it persists;
    /// - a preloaded next track's bytes: the current track is unaffected and keeps
    ///   playing. Discard the preload rather than leave a staged decoder whose
    ///   bytes are gone — its buffer is cancelled by now, so the boundary would
    ///   otherwise cross into a truncated track. The queue reaches that track
    ///   through `play_track` instead, which prepares it afresh and reports the
    ///   failure then if it persists;
    /// - neither: the buffer left the pipeline (released or stopped) before this
    ///   failure surfaced, so there is nothing left to halt.
    pub(super) async fn handle_read_failed(
        &mut self,
        buffer_id: u64,
        error: Arc<bae_track_audio::TrackReadError>,
    ) {
        if let PlaybackSlot::Active(cur) = &mut self.slot {
            if cur.prepared.reads_buffer(buffer_id) {
                if let PlayTarget::Paused(pause) = cur.phase.target() {
                    info!(track_id = %cur.prepared.track_id, "read failed for the paused track: {error}");
                    if matches!(cur.phase, TrackPhase::Loading { .. }) {
                        cur.phase = TrackPhase::Paused(pause);
                        self.emit_state();
                    }
                    self.drop_failed_preload(buffer_id);
                    return;
                }
                error!(
                    track_id = %cur.prepared.track_id,
                    "read failed for the playing track; halting playback"
                );
                let track_id = cur.prepared.track_id.clone();
                self.telemetry_playback_failed(PlaybackOperation::Read);
                let reason = self.why_read_failed(&track_id, &error).await;
                emit_progress(&self.progress_tx, PlaybackProgress::PlaybackError { reason });
                return;
            }
        }

        if !self.drop_failed_preload(buffer_id) {
            debug!("ignoring read failure on a buffer that left the pipeline: {error}");
        }
    }

    /// Why the read of the track `track_id` failed. An original that the
    /// computer that keeps the library can't read is one track's, so its reason
    /// has the track's title.
    async fn why_read_failed(
        &self,
        track_id: &str,
        error: &bae_track_audio::TrackReadError,
    ) -> crate::PlaybackErrorReason {
        if let bae_track_audio::TrackReadError::OriginalUnavailable { computer, problem } = error {
            match crate::tables::track_display(&self.store, track_id).await {
                Ok(Some(display)) => {
                    return crate::PlaybackErrorReason::OriginalUnavailable {
                        track: display.title,
                        computer: computer.clone(),
                        problem: *problem,
                    };
                }
                Ok(None) => warn!("track {track_id}, whose read failed, left the library"),
                Err(error) => warn!("the title of track {track_id} can't be read: {error}"),
            }
        }
        crate::read_failure_reason(error)
    }

    /// Discard the preloaded next track when it reads the buffer whose read
    /// failed; whether it did.
    fn drop_failed_preload(&mut self, buffer_id: u64) -> bool {
        let Some(preloaded) =
            self.preloaded_next.as_ref().filter(|next| next.prepared.reads_buffer(buffer_id))
        else {
            return false;
        };
        warn!(
            track_id = %preloaded.track_id(),
            "read failed for the preloaded next track; discarding the preload"
        );
        self.telemetry_playback_failed(PlaybackOperation::Preload);
        self.clear_next_track_state();
        true
    }

    pub(super) fn record_telemetry(&self, event: TelemetryEvent) {
        self.diagnostics.event(event);
    }

    /// A queue table write or read failed: the queue is as it was before the
    /// command, and the command does nothing more.
    pub(super) fn queue_failed(&self, doing: &'static str, error: &bae_store::DbError) {
        self.diagnostics.report_failure(doing, error);
        self.telemetry_playback_failed(PlaybackOperation::QueueChange);
    }

    /// A queue read or write failed where playback can't go on, because the
    /// queue no longer says what plays: the person is told as a playback
    /// error, which halts playback.
    pub(super) fn queue_failed_halting(&self, doing: &'static str, error: bae_store::DbError) {
        self.queue_failed(doing, &error);
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::PlaybackError { reason: PlaybackError::from(error).ui_reason() },
        );
    }

    /// A play command established a new playing context.
    pub(super) fn telemetry_playback_started(
        &self,
        source: PlaybackStartSource,
        track_count: usize,
    ) {
        self.record_telemetry(TelemetryEvent::PlaybackStarted {
            source,
            track_count: track_count as u32,
        });
    }

    /// A track start was initiated (context established, playback requested).
    pub(super) fn telemetry_track_started(&self, track_id: &str, transition: TrackTransition) {
        self.record_telemetry(TelemetryEvent::TrackStarted {
            track_id: LocalId(track_id.to_string()),
            transition,
        });
    }

    /// A playback operation failed. The free-text cause stays in the local
    /// `error!` next to the call; only the coarse operation ships.
    pub(super) fn telemetry_playback_failed(&self, operation: PlaybackOperation) {
        self.record_telemetry(TelemetryEvent::PlaybackFailed { operation });
    }

    /// Playback failed in `operation`: report that operation, and tell the app
    /// why. Every playback error the service emits goes out through this or
    /// through a report of its own beside it, so each is reported once.
    pub(super) fn fail_playback(
        &self,
        operation: PlaybackOperation,
        reason: crate::PlaybackErrorReason,
    ) {
        self.telemetry_playback_failed(operation);
        emit_progress(&self.progress_tx, PlaybackProgress::PlaybackError { reason });
    }

    /// An impossible-state site fired. The free-text detail stays in the local
    /// `warn!`/`error!` next to the call; only the kind (a count) ships.
    pub(super) fn telemetry_anomaly(&self, kind: AnomalyKind) {
        self.record_telemetry(TelemetryEvent::Anomaly { kind });
    }

    /// Manual skip to the next track (skip pregap). A side-pause forces the next
    /// side to start playing; any other state carries the outgoing track's
    /// play/pause intent forward (a naturally-completed track carries Playing, so
    /// the skip resumes audibly rather than inheriting the Stopped atomic).
    pub(super) async fn handle_next(&mut self) {
        let target =
            if self.is_side_paused() { PlayTarget::Playing } else { self.current_play_target() };
        if let Some(preloaded_track_id) = self.next_track_id().map(|s| s.to_string()) {
            self.advance_and_play_preloaded(&preloaded_track_id, false, target).await;
        } else {
            // Nothing preloaded: let the queue decide what plays next.
            match self.next_entry().await {
                NextEntry::Play(next_track) => {
                    info!("No preloaded track, playing from queue: {}", next_track);
                    self.play_track(
                        &next_track,
                        TrackStart::Direct,
                        target,
                        TrackTransition::Manual,
                    )
                    .await;
                }
                _ => {
                    info!("No next track available, stopping");
                    self.stop().await;
                }
            }
        }
    }

    /// Manual step to the previous track, or restart the current one when it's
    /// played past the restart threshold. Carries the outgoing track's play/pause
    /// intent to the track we land on (a side-pause collapses to a plain manual
    /// pause across the track change).
    pub(super) async fn handle_previous(&mut self) {
        let (Some(current_track_id), Some(track_time)) =
            (self.current_track_id().map(str::to_string), self.current_track_time())
        else {
            debug!("Previous command received with no current track; ignoring");
            return;
        };
        let target = self.current_play_target();

        let action = match self.playback_queue.previous_action(track_time).await {
            Ok(action) => action,
            Err(e) => {
                self.queue_failed_halting("step the queue back", e);
                return;
            }
        };
        match action {
            PreviousAction::PlayPrevious(previous_track_id) => {
                info!("Going to previous track: {}", previous_track_id);
                // previous_action already stepped the context cursor back and made
                // this track current; just play it.
                self.play_track(
                    &previous_track_id,
                    TrackStart::Direct,
                    target,
                    TrackTransition::Manual,
                )
                .await;
            }
            PreviousAction::RestartCurrent => {
                info!("Restarting current track from beginning");
                self.play_track(
                    &current_track_id,
                    TrackStart::Direct,
                    target,
                    TrackTransition::Manual,
                )
                .await;
            }
        }
    }

    /// Advance to the next track after `track_id` completed naturally (pregap
    /// played). Dispatched from the `TrackCompleted` progress event.
    ///
    /// Only advances if `track_id` is still the current track AND still in the
    /// `Completed` phase. `AutoAdvance` rides the command queue behind whatever
    /// the user did, so a `Next` (a different track is now current) or a `Seek`
    /// (the same track, but the seek reset its phase off `Completed`) that reached
    /// the loop first already moved on — advancing again would skip the track
    /// `Next` landed on, or abandon the `Seek`. Either mismatch drops the advance.
    pub(super) async fn handle_auto_advance(&mut self, track_id: String) {
        let still_completed = matches!(
            &self.slot,
            PlaybackSlot::Active(cur)
                if cur.prepared.track_id == track_id
                    && matches!(cur.phase, TrackPhase::Completed)
        );
        if !still_completed {
            debug!(
                track_id,
                "ignoring stale AutoAdvance: the completed track is no longer current-and-Completed"
            );
            return;
        }
        let repeat = match self.playback_queue.repeat_mode().await {
            Ok(repeat) => repeat,
            Err(e) => {
                self.queue_failed_halting("read how the queue repeats", e);
                self.stop().await;
                return;
            }
        };

        // Repeat-track replays the current track, so no side pause falls after
        // it and its preload (the queue's next) is not what plays.
        if repeat != RepeatMode::Track {
            match self.side_pause_for_queue_front().await {
                Ok(Some(decision)) => {
                    self.pause_for_side_end(decision);
                    return;
                }
                Ok(None) => {}
                Err(()) => {
                    self.stop().await;
                    return;
                }
            }
            if let Some(preloaded_track_id) = self.next_track_id().map(|s| s.to_string()) {
                self.advance_and_play_preloaded(&preloaded_track_id, true, PlayTarget::Playing)
                    .await;
                return;
            }
        }

        match self.next_entry().await {
            NextEntry::RepeatCurrent(next_track) => {
                info!("Repeat mode: track, replaying {}", next_track);
                self.play_track(
                    &next_track,
                    TrackStart::Natural,
                    PlayTarget::Playing,
                    TrackTransition::Repeat,
                )
                .await;
            }
            NextEntry::Play(next_track) => {
                info!("Playing from queue: {}", next_track);
                self.play_track(
                    &next_track,
                    TrackStart::Natural,
                    PlayTarget::Playing,
                    TrackTransition::AutoAdvance,
                )
                .await;
            }
            NextEntry::Stop => {
                info!("No next track available, stopping");
                self.stop().await;
            }
        }
    }

    pub(super) async fn handle_position_event(
        &mut self,
        fmt: Arc<TrackFmt>,
        mut position: StreamPosition,
    ) {
        self.audio_flowed();
        position = self.heard(position);
        self.observe_listening_position(fmt.clone(), position);
        self.checkpoint_listening().await;
        let mut motion = PositionMotion::Output;
        if let PlaybackSlot::Active(cur) = &mut self.slot {
            if cur.prepared.track_id == fmt.track_id {
                // An AirPlay receiver plays nothing while it fills its
                // buffer: what is heard stays where it was.
                if self.renderer.airplay_delay().is_some() && position <= cur.position {
                    motion = PositionMotion::Held;
                }
                cur.position = position;
            }
        }
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::position_update(fmt.timeline, fmt.track_id.clone(), position, motion),
        );

        // Persist the resume point once the track has played a second past the
        // one saved, while it is actually advancing (Playing) — that is what
        // keeps `playback_state` crash-safe between the discrete events
        // (load/pause/seek/stop) that persist on their own. A Loading or Paused
        // tick skips it: position isn't moving, and pause/seek already wrote
        // the row.
        let playing = matches!(
            &self.slot,
            PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Playing)
        );
        if playing {
            let due = match self.persisted_position {
                Some(saved) => position.abs_diff(saved) >= std::time::Duration::from_secs(1),
                None => true,
            };
            if due {
                self.persist_playback_state().await;
            }
        }
    }

    pub(super) async fn handle_audio_event(&mut self, event: AudioEvent) {
        // Position/Completion/TrackCrossing carry their own logging (or none);
        // every other kind goes to the diagnostic log both players share.
        if !matches!(
            event,
            AudioEvent::Position(_) | AudioEvent::Completion(_) | AudioEvent::TrackCrossing(_)
        ) {
            log_stream_diagnostic("playback", &event);
        }
        match event {
            AudioEvent::Position((fmt, position)) => {
                self.handle_position_event(fmt, position).await
            }
            AudioEvent::Completion((fmt, error_count, samples_decoded)) => {
                self.handle_completion_event(fmt, error_count, samples_decoded).await;
            }
            AudioEvent::TrackCrossing(crossing) => self.handle_track_crossed(crossing).await,
            AudioEvent::RanDry((fmt, position)) => self.ran_dry(&fmt, position),
            AudioEvent::StarvationEnded { .. } => self.audio_flowed(),
            AudioEvent::OutputFailed { fault } => self.output_stopped_sending(fault).await,
            AudioEvent::Starved { .. }
            | AudioEvent::SourceLockMissed { .. }
            | AudioEvent::SourceLockReacquired { .. } => {}
        }
    }

    /// A stream to the AirPlay receiver reported it failed for good: a
    /// receiver that stopped answering, or a sender thread that panicked and
    /// sends no more. End AirPlay and resume local paused (the shape a
    /// Cast/DLNA end has). The live session's failure is the one that counts:
    /// a report from a session since replaced finds none.
    pub(super) async fn airplay_stream_failed(&mut self) {
        if let Some(cause) = self.renderer.airplay_failure() {
            warn!("airplay stream failed ({cause}); ending AirPlay and resuming local");
            self.end_airplay_and_resume_local(RemoteEnd::Lost(cause)).await;
        }
    }

    /// A stream's device reported the stream can't go on: replace whichever
    /// of the main player's and the preview's streams holds a report. A stream
    /// replaced since took its report with it.
    pub(super) async fn follow_output_devices(&mut self) {
        let invalidated = self.output.as_mut().and_then(|out| {
            let detail = out.open.as_ref()?.stream.take_invalidation()?;
            Some((out.open.take()?, detail))
        });
        if let Some((open, detail)) = invalidated {
            self.follow_output_device(open, &detail).await;
        }
        self.follow_preview_output_device().await;
    }

    pub(super) async fn drain_current_audio_events(&mut self) {
        while let Some(event) =
            self.output.as_mut().and_then(|out| out.open.as_mut()?.audio_events.pop())
        {
            self.handle_audio_event(event).await;
        }

        let dropped_required = self
            .output
            .as_ref()
            .and_then(|out| out.open.as_ref())
            .map(|open| report_dropped_audio_events(&open.audio_events, "playback"))
            .unwrap_or(false);
        if dropped_required {
            self.fail_playback(
                PlaybackOperation::AudioEvents,
                crate::PlaybackErrorReason::internal(
                    "Playback event queue dropped a required audio event".to_string(),
                ),
            );
            self.stop().await;
        }
    }
    /// Playback reads the library's tracks and preferences and streams their
    /// files from `store`, and its tracks' audio from `records`, and writes
    /// its resume row there and its listening history through `people`, each play under an id `ids` mints.
    /// `restore_playback` controls whether startup resumes the saved track and
    /// position over the queue the tables hold; opening the library settled
    /// the tables for it first (`settle_playback_queue`). The crash-safe row
    /// stays current either way: track loads, stops, and queue edits write it
    /// immediately, and active playback writes it at most once a second.
    /// `clock` is the service's time source for side-pause countdowns;
    /// production passes one over the library's wall clock. `audio_focus` is
    /// how the platform shares the speaker, asked before every start. Playback
    /// changes the queue through `queue_tables`, writes what it is doing
    /// and where it is into `now_row` and `timeline_row`, and lets go of a
    /// track it holds once the library no longer holds it. Tracks play by
    /// `replay_gain_mode`, the device's loudness setting as the library holds
    /// it, until the handle sets another.
    pub fn start(
        store: bae_store::Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        ids: coven::IdSourceRef,
        files: coven::FileBudget,
        queue_tables: crate::tables::PlaybackQueueTables,
        now_row: crate::tables::PlaybackNowRow,
        timeline_row: crate::tables::PlaybackTimelineRow,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        position_update_interval_ms: u32,
        restore_playback: bool,
        clock: crate::PlaybackClockRef,
        audio_focus: crate::AudioFocus,
        replay_gain_mode: bae_preferences::ReplayGainMode,
    ) -> PlaybackHandle {
        #[cfg(target_os = "android")]
        let output_diagnostics = diagnostics.clone();
        Self::start_inner(
            store,
            records,
            profiles,
            ids,
            files,
            queue_tables,
            now_row,
            timeline_row,
            diagnostics,
            runtime_handle,
            position_update_interval_ms,
            restore_playback,
            Box::new(move |report| {
                Arc::new(SystemAudioOutputDevice::new(
                    report,
                    #[cfg(target_os = "android")]
                    output_diagnostics.clone(),
                ))
            }),
            clock,
            audio_focus,
            replay_gain_mode,
            bae_track_audio::data_source::FILL_WINDOW_SIZE,
        )
    }

    /// Start over a caller-supplied audio device, for tests that capture samples
    /// — both the main player's output and any preview's come from it, so a test
    /// touches no audio hardware.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn start_with_audio_device(
        store: bae_store::Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        ids: coven::IdSourceRef,
        files: coven::FileBudget,
        queue_tables: crate::tables::PlaybackQueueTables,
        now_row: crate::tables::PlaybackNowRow,
        timeline_row: crate::tables::PlaybackTimelineRow,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        position_update_interval_ms: u32,
        restore_playback: bool,
        audio_device: Box<dyn AudioOutputDevice>,
        clock: crate::PlaybackClockRef,
        replay_gain_mode: bae_preferences::ReplayGainMode,
    ) -> PlaybackHandle {
        Self::start_with_audio_device_fetching(
            store,
            records,
            profiles,
            ids,
            files,
            queue_tables,
            now_row,
            timeline_row,
            diagnostics,
            runtime_handle,
            position_update_interval_ms,
            restore_playback,
            audio_device,
            clock,
            replay_gain_mode,
            bae_track_audio::data_source::FILL_WINDOW_SIZE,
        )
    }

    /// [`Self::start_with_audio_device`] whose readers fetch `fetch_window`
    /// bytes at a time, where the app's fetch
    /// [`FILL_WINDOW_SIZE`](bae_track_audio::data_source::FILL_WINDOW_SIZE): a test that
    /// streams a file larger than a window uses a file a few windows long,
    /// however small.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn start_with_audio_device_fetching(
        store: bae_store::Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        ids: coven::IdSourceRef,
        files: coven::FileBudget,
        queue_tables: crate::tables::PlaybackQueueTables,
        now_row: crate::tables::PlaybackNowRow,
        timeline_row: crate::tables::PlaybackTimelineRow,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        position_update_interval_ms: u32,
        restore_playback: bool,
        audio_device: Box<dyn AudioOutputDevice>,
        clock: crate::PlaybackClockRef,
        replay_gain_mode: bae_preferences::ReplayGainMode,
        fetch_window: u64,
    ) -> PlaybackHandle {
        let audio_device: Arc<dyn AudioOutputDevice> = Arc::from(audio_device);
        let handle = Self::start_inner(
            store,
            records,
            profiles,
            ids,
            files,
            queue_tables,
            now_row,
            timeline_row,
            diagnostics,
            runtime_handle,
            position_update_interval_ms,
            restore_playback,
            Box::new(move |_report| audio_device.clone()),
            clock,
            // These tests play on the desktop, where nothing shares the speaker.
            crate::AudioFocus::Unshared,
            replay_gain_mode,
            fetch_window,
        );
        // These tests have no app to tell a time zone.
        handle.set_local_zone(Arc::new(crate::UtcZone));
        handle
    }
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
