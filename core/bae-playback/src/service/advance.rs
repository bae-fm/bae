use super::*;

/// A follow of the facts of the tracks it is pointed at, which the library
/// still holds, reading nothing until it is pointed at some. `operation` names the read
/// in the log and the bug report.
pub(super) fn track_infos_follow(
    store: &bae_store::Store,
    operation: &'static str,
    diagnostics: &Diagnostics,
) -> LibraryFollow<Vec<String>, Vec<PlaybackTrackInfo>> {
    LibraryFollow::new(
        crate::tables::subscribe_playback_track_infos(store, Vec::new()),
        Vec::new(),
        operation,
        diagnostics,
        store.undelivered_changes(),
    )
}

impl PlaybackService {
    pub(super) fn next_track_id(&self) -> Option<&str> {
        self.preloaded_next.as_ref().map(PreloadedNext::track_id)
    }

    /// The tracks playback holds: the queue's entry playing and the preloaded
    /// next track, the ones whose deletion moves playback on.
    fn held_tracks(&self) -> Vec<String> {
        self.playback_queue
            .current_track_id()
            .into_iter()
            .chain(self.next_track_id())
            .map(str::to_string)
            .collect()
    }

    /// Point the held-tracks follow at the tracks playback holds now.
    pub(super) fn follow_held_tracks(&mut self) {
        let held = self.held_tracks();
        self.held_tracks.follow(held);
    }

    /// The library holds `infos` of the tracks `held` names: those it no
    /// longer holds were deleted, here or on another device.
    pub(super) async fn handle_held_tracks(
        &mut self,
        held: Vec<String>,
        infos: Vec<PlaybackTrackInfo>,
    ) {
        let still_held: HashSet<&str> = infos.iter().map(|info| info.track_id.as_str()).collect();
        let deleted: HashSet<String> =
            held.into_iter().filter(|track_id| !still_held.contains(track_id.as_str())).collect();
        if !deleted.is_empty() {
            self.handle_tracks_deleted(deleted).await;
        }
    }

    /// The library deleted `ids`. Their queue rows left with them; the entry
    /// playing may be one of them.
    async fn handle_tracks_deleted(&mut self, ids: HashSet<String>) {
        if self.playback_queue.forget_deleted_current(&ids) {
            self.stop().await;

            // Play on from what's left of the queue, or stay stopped.
            let next = match self.playback_queue.advance_to_front().await {
                Ok(next) => next,
                Err(e) => {
                    self.queue_failed_halting("move the queue past a deleted track", e);
                    None
                }
            };
            if let Some(next_id) = next {
                self.play_track(
                    &next_id,
                    TrackStart::Direct,
                    PlayTarget::Playing,
                    TrackTransition::AutoAdvance,
                )
                .await;
            }
        } else {
            // The current track survives, but the preload may have been deleted.
            if let Some(preloaded) = &self.preloaded_next {
                if ids.contains(preloaded.track_id()) {
                    self.clear_next_track_state();
                }
            }
        }
    }

    pub(super) async fn preload_queue_front(&mut self) {
        match self.playback_queue.front().await {
            Ok(Some(next_id)) => self.preload_next_track(&next_id).await,
            Ok(None) => {}
            Err(e) => {
                error!("couldn't read the queue's next track to preload: {e}");
                self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
            }
        }
    }

    /// Preload the next track for gapless playback: start its decoder now, so its
    /// samples are already buffered when the current track ends.
    pub(super) async fn preload_next_track(&mut self, track_id: &str) {
        self.clear_next_track_state();

        // A track that repeats replays in place of crossing to this one.
        let repeats_track = match self.playback_queue.repeat_mode().await {
            Ok(repeat) => repeat == RepeatMode::Track,
            Err(e) => {
                error!("Failed to read how the queue repeats to preload track {track_id}: {e}");
                self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
                return;
            }
        };

        // Whether a side or disc pause falls between the current track and this
        // one, read before preparing it: a crossing that pauses is held for the
        // rebuild path rather than staged gapless.
        let hold_for_side_pause = match self.current_track_id().map(str::to_string) {
            Some(current_id) => match self.side_boundary_between(&current_id, track_id).await {
                Ok(boundary) => boundary.is_some(),
                Err(e) => {
                    error!("Failed to read the sides to preload track {track_id}: {e}");
                    self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
                    return;
                }
            },
            None => false,
        };

        // A preload is a natural transition, so no pregap is skipped: decode from
        // the track's first sample to its end.
        let prepared = prepare_track_for_playback(
            &self.records,
            &self.diagnostics,
            track_id,
            TrackStart::Natural,
            &mut self.file_buffers,
            &self.command_tx,
        )
        .await;
        let (prepared, decode) = match prepared {
            Ok(p) => p,
            Err(e) => {
                error!("Failed to preload track {}: {}", track_id, e);
                self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
                return;
            }
        };

        // A preload has no stream yet. `spawn_decoder` mints the decoder's cancel
        // token, carried in `PreloadedNext` so promotion hands it to whatever
        // adopts this decoder. LogOnly: a preload decode failure is logged, never
        // surfaced as a PlaybackError — the promotion path re-decodes through
        // play_track if the preload turns out unusable.
        let spawned = spawn_decoder(
            &self.diagnostics,
            DecoderSetup::new(
                decode,
                prepared.sample_rate,
                prepared.channels,
                "Preload streaming decode",
                DecodeFailureReport::LogOnly,
            ),
            // No Loading state observes a preload; the ready signal goes unused.
            |track_stream, decoder_handle, cancel_token, _ready| {
                (track_stream, decoder_handle, cancel_token)
            },
        );
        let (track_stream, decoder_handle, cancel_token) = match spawned {
            Ok(parts) => parts,
            Err(e) => {
                error!("Failed to preload track {track_id}: {e}");
                self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
                return;
            }
        };

        // Same format as the live stream: stage it into the `PlaybackSource` so
        // the audio callback crosses the boundary in place (true gapless).
        // Otherwise hold it for the rebuild path — a format change, no live stream
        // yet, repeat-track (the current track replays instead), or a side pause —
        // which the completion → AutoAdvance flow handles.
        let stage_source: Option<Arc<Mutex<source::PlaybackSource>>> = match &self.slot {
            PlaybackSlot::Active(cur)
                if cur.prepared.sample_rate == prepared.sample_rate
                    && cur.prepared.channels == prepared.channels
                    && !repeats_track
                    && !hold_for_side_pause =>
            {
                self.output.as_ref().map(|o| o.source.clone())
            }
            _ => None,
        };
        if let Some(gapless) = stage_source {
            info!("Preload: staged next track into gapless chain: {}", track_id);
            gapless
                .lock()
                .unwrap()
                .stage_next(track_stream, prepared.track_fmt(StreamPosition::START));
            self.preloaded_next = Some(PreloadedNext {
                prepared,
                decoder_handle,
                cancel_token,
                source: PreloadedNextSource::Staged,
            });
        } else {
            info!("Preload: holding next track for stream-rebuild path: {}", track_id);
            self.preloaded_next = Some(PreloadedNext {
                prepared,
                decoder_handle,
                cancel_token,
                source: PreloadedNextSource::Held(track_stream),
            });
        }

        info!("Preloaded next track (streaming): {}", track_id);
    }

    /// The side or disc pause due as the current track ends and the queue
    /// moves on, `None` when playback goes straight on. A track that repeats
    /// doesn't move the queue on, so its end asks for no pause.
    pub(super) async fn side_pause_for_queue_front(
        &mut self,
    ) -> Result<Option<SidePauseDecision>, ()> {
        let enabled = self.pauses_between_sides().await.map_err(|error| {
            error!("failed to read whether playback pauses between sides: {error}");
        })?;
        if !enabled {
            return Ok(None);
        }

        let Some(current_id) = self.current_track_id().map(str::to_string) else {
            error!("side-pause decision requested without a current track");
            self.telemetry_anomaly(AnomalyKind::SidePauseDesync);
            return Err(());
        };

        let next_track_id = match self.playback_queue.next_sequential_context_track().await {
            Ok(Some(next_track_id)) => next_track_id,
            Ok(None) => return Ok(None),
            Err(error) => {
                error!(
                    "failed to read the queue's next track for the side-pause decision: {error}"
                );
                return Err(());
            }
        };

        let boundary =
            self.side_boundary_between(&current_id, &next_track_id).await.map_err(|error| {
                error!(
                    "failed to read the sides for the side-pause decision between \
                     {current_id} and {next_track_id}: {error}"
                );
            })?;
        let Some(boundary) = boundary else {
            return Ok(None);
        };
        let resumes_at = self.side_pause_countdown_from_now().await.map_err(|error| {
            error!("failed to read how long a side pause lasts: {error}");
        })?;
        Ok(Some(SidePauseDecision { track_id: next_track_id, boundary, resumes_at }))
    }

    /// When a side pause starting now ends on its own, per the countdown
    /// setting — `None` when it waits for Play.
    async fn side_pause_countdown_from_now(
        &self,
    ) -> Result<Option<time::UtcDateTime>, bae_store::DbError> {
        let Some(length) =
            bae_preferences::preferences(&self.store).await?.side_pause_countdown.duration()
        else {
            return Ok(None);
        };
        let length =
            time::Duration::try_from(length).expect("a side-pause countdown fits a duration");
        Ok(Some(self.clock.now() + length))
    }

    /// The side or disc boundary playback pauses at between `current_id` and
    /// `next_id`, as the library holds their sides now; `None` when it plays
    /// straight on. While the current track repeats, playback doesn't reach
    /// `next_id`, which the caller checks.
    pub(super) async fn side_boundary_between(
        &self,
        current_id: &str,
        next_id: &str,
    ) -> Result<Option<SideBoundary>, PlaybackError> {
        if !self.pauses_between_sides().await? {
            return Ok(None);
        }
        let [current, next] = PlaybackTrackInfo::read_pair(&self.records, [current_id, next_id])
            .await?
            .map_err(|missing| PlaybackError::not_found("Track", missing))?;
        Ok(side_boundary_between(&current, &next))
    }

    async fn pauses_between_sides(&self) -> Result<bool, bae_store::DbError> {
        Ok(bae_preferences::preferences(&self.store).await?.pause_between_sides)
    }

    /// The staged crossing that a side or disc pause can still hold back.
    /// `None` when no crossing is staged, and while the current track repeats,
    /// which leaves a crossing staged before the repeat as it is.
    async fn staged_crossing_to_hold(&self) -> Option<[String; 2]> {
        let crossing = self.staged_crossing()?;
        match self.playback_queue.repeat_mode().await {
            Ok(RepeatMode::Track) => None,
            Ok(RepeatMode::Off | RepeatMode::Context) => Some(crossing),
            Err(e) => {
                self.queue_failed("read how the queue repeats for the staged crossing", &e);
                None
            }
        }
    }

    /// Re-run the staging decision for the preloaded next track after
    /// `pause_between_sides` turns on mid-track. `preload_next_track` reads the
    /// config once, at preload time, so a track already staged into the gapless
    /// chain would otherwise keep crossing its boundary without a pause. A
    /// `Held` preload needs nothing (`side_pause_for_queue_front` re-reads the
    /// config and the sides at drain time), and neither does no active track /
    /// no preload. If the boundary was already crossed by the time this reaches
    /// the command loop, the current track IS the next side, so no pause is due
    /// and this does nothing — the toggle simply came too late for that
    /// boundary.
    pub(super) async fn reevaluate_side_pause_staging(&mut self) {
        let Some([current_id, next_id]) = self.staged_crossing_to_hold().await else {
            return;
        };
        match self.side_boundary_between(&current_id, &next_id).await {
            Ok(boundary) => self.hold_staged_crossing_for(boundary).await,
            Err(e) => error!(
                "failed to read the sides of the staged crossing {current_id} -> {next_id}: {e}"
            ),
        }
    }

    /// The library changed the sides of the staged crossing's tracks: a
    /// crossing that now ends a side or disc is taken back and held, as when
    /// `pause_between_sides` turns on. `infos` answers [`Self::staged_crossing`];
    /// one that no longer does is stale, and one missing a track answers a
    /// deletion, which moves playback off it.
    pub(super) async fn handle_staged_crossing_sides(&mut self, infos: Vec<PlaybackTrackInfo>) {
        let Some(crossing) = self.staged_crossing_to_hold().await else {
            return;
        };
        let [current, next] = infos.as_slice() else {
            debug!("the staged crossing {crossing:?} lost a track; its deletion moves playback on");
            return;
        };
        if [&current.track_id, &next.track_id] != [&crossing[0], &crossing[1]] {
            return;
        }
        let boundary = match self.pauses_between_sides().await {
            Ok(true) => side_boundary_between(current, next),
            Ok(false) => None,
            Err(error) => {
                error!("failed to read whether playback pauses between sides: {error}");
                return;
            }
        };
        self.hold_staged_crossing_for(boundary).await;
    }

    /// Point the staged-sides follow at the staged crossing's tracks, or at
    /// none when no crossing is staged.
    pub(super) fn follow_staged_sides(&mut self) {
        let crossing = self.staged_crossing().map(Vec::from).unwrap_or_default();
        self.staged_sides.follow(crossing);
    }

    /// The current track and the preloaded next one staged into the gapless
    /// chain behind it, or `None` when no crossing is staged.
    pub(super) fn staged_crossing(&self) -> Option<[String; 2]> {
        match (&self.slot, &self.preloaded_next) {
            (PlaybackSlot::Active(cur), Some(preloaded))
                if matches!(preloaded.source, PreloadedNextSource::Staged) =>
            {
                Some([cur.prepared.track_id.clone(), preloaded.track_id().to_string()])
            }
            _ => None,
        }
    }

    /// Take the staged next track back and preload it again held, when
    /// `boundary` says playback pauses before it.
    async fn hold_staged_crossing_for(&mut self, boundary: Option<SideBoundary>) {
        if boundary.is_none() {
            return;
        }
        let Some([_, track_id]) = self.staged_crossing() else {
            return;
        };
        info!("unstaging preloaded {track_id} to hold it for the side pause before it");
        self.clear_next_track_state();
        self.preload_next_track(&track_id).await;
    }

    pub(super) fn pause_for_side_end(&mut self, decision: SidePauseDecision) {
        // The current track drained (phase Completed): fold the side-pause into
        // the phase, carrying the track it resumes into.
        if let PlaybackSlot::Active(cur) = &mut self.slot {
            cur.phase = TrackPhase::Paused(PausePhase::SideEnded(decision));
        }
        self.sync_audio_state();
        self.emit_state();
    }

    pub(super) async fn resume_from_side_pause(&mut self) {
        let Some(pending_track_id) = self.side_pause_resume_track_id() else {
            warn!("side-pause resume requested without pending side-pause state");
            self.telemetry_anomaly(AnomalyKind::SidePauseDesync);
            return;
        };

        if self.next_track_id() == Some(pending_track_id.as_str()) {
            self.advance_and_play_preloaded(&pending_track_id, true, PlayTarget::Playing).await;
            return;
        }

        let front = match self.playback_queue.front().await {
            Ok(front) => front,
            Err(e) => {
                self.queue_failed_halting("read the queue's next track", e);
                self.abandon_side_pause();
                return;
            }
        };
        let Some(front) = front else {
            error!("side-pause resume expected {pending_track_id}, but the queue is empty");
            self.telemetry_anomaly(AnomalyKind::SidePauseDesync);
            self.abandon_side_pause();
            return;
        };
        if front != pending_track_id {
            error!("side-pause resume expected {pending_track_id}, but queue front is {front}");
            self.telemetry_anomaly(AnomalyKind::SidePauseDesync);
            self.abandon_side_pause();
            return;
        }
        match self.next_entry().await {
            NextEntry::Play(track_id) => {
                self.play_track(
                    &track_id,
                    TrackStart::Natural,
                    PlayTarget::Playing,
                    TrackTransition::AutoAdvance,
                )
                .await;
            }
            other => {
                error!("side-pause resume expected Play for {pending_track_id}, got {other:?}");
                self.telemetry_anomaly(AnomalyKind::SidePauseDesync);
                self.abandon_side_pause();
            }
        }
    }

    /// When the running side-pause countdown ends, or `None` when no countdown
    /// runs (not side-paused, or a pause that waits for Play). Read from the
    /// phase every time, so anything that leaves the side pause ends the
    /// countdown with it.
    pub(super) fn side_pause_countdown_deadline(&self) -> Option<time::UtcDateTime> {
        match &self.slot {
            PlaybackSlot::Active(cur) => match &cur.phase {
                TrackPhase::Paused(PausePhase::SideEnded(decision)) => decision.resumes_at,
                _ => None,
            },
            _ => None,
        }
    }

    /// Stop a running side-pause countdown, keeping playback paused at the
    /// boundary, and emit so every UI stops counting. A no-op — no emission —
    /// when no countdown runs.
    pub(super) fn cancel_side_pause_countdown(&mut self) {
        let PlaybackSlot::Active(cur) = &mut self.slot else {
            return;
        };
        let TrackPhase::Paused(PausePhase::SideEnded(decision)) = &mut cur.phase else {
            return;
        };
        if decision.resumes_at.take().is_some() {
            info!("side-pause countdown cancelled; waiting for Play");
            self.emit_state();
        }
    }

    /// The countdown that ends at `deadline` ran out: start the next side the
    /// way Play does. Dropped when that countdown is no longer the one running
    /// — the run loop re-arms its wait from the phase before each command, so
    /// this is the guard against one that ended in the same turn.
    pub(super) async fn side_pause_countdown_elapsed(&mut self, deadline: time::UtcDateTime) {
        if self.side_pause_countdown_deadline() != Some(deadline) {
            debug!("ignoring a side-pause countdown that is no longer running");
            return;
        }
        info!("side-pause countdown ran out; starting the next side");
        self.resume().await;
    }

    /// The track a side-pause resumes into, if the current phase is a side-pause.
    fn side_pause_resume_track_id(&self) -> Option<String> {
        match &self.slot {
            PlaybackSlot::Active(cur) => match &cur.phase {
                TrackPhase::Paused(PausePhase::SideEnded(decision)) => {
                    Some(decision.track_id.clone())
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// Demote a side-pause to a plain manual pause without emitting. Used when a
    /// queue mutation invalidates the pending next side — the UI keeps showing
    /// the last emitted state (still paused) while the machine forgets the
    /// side-pause. A countdown the pause carried was already cancelled, and
    /// announced, before the mutation ran (`cancels_side_pause_countdown`).
    pub(super) fn demote_side_pause_to_manual(&mut self) {
        if let PlaybackSlot::Active(cur) = &mut self.slot {
            if matches!(cur.phase, TrackPhase::Paused(PausePhase::SideEnded(_))) {
                cur.phase = TrackPhase::Paused(PausePhase::Manual);
            }
        }
    }

    /// A side-pause resume that can no longer find its target: demote to a
    /// plain manual pause and say so. Unlike a queue edit's silent demotion,
    /// this emits — the resume may have come from a countdown running out, and
    /// a UI still showing that countdown would sit at zero with nothing coming.
    fn abandon_side_pause(&mut self) {
        self.demote_side_pause_to_manual();
        self.emit_state();
    }

    /// If the preloaded track is no longer the queue front (a mutation inserted
    /// ahead of it), discard it and preload the new front.
    pub(super) async fn refresh_preload_for_queue_front(&mut self) {
        let preloaded_id = match self.next_track_id() {
            Some(id) => id.to_string(),
            None => return,
        };
        let queue_front = match self.playback_queue.front().await {
            Ok(Some(id)) => id,
            Ok(None) => {
                self.clear_next_track_state();
                return;
            }
            // Which track follows is unknown, so no preload is known to be it.
            Err(e) => {
                error!("couldn't read the queue's next track to check the preload: {e}");
                self.telemetry_playback_failed(bae_diagnostics::PlaybackOperation::Preload);
                self.clear_next_track_state();
                return;
            }
        };
        if preloaded_id != queue_front {
            self.clear_next_track_state();
            self.preload_next_track(&queue_front).await;
        }
    }

    pub(super) fn clear_next_track_state(&mut self) {
        if !self.retire_preloaded_track() {
            return;
        }
        // Release the preload's buffers; files the current track still plays
        // stay cached and alive.
        let retained_file_ids = match &self.slot {
            PlaybackSlot::Active(cur) => cur.prepared.file_ids(),
            _ => HashSet::new(),
        };
        self.file_buffers.release_retired(&retained_file_ids);
    }

    /// Whether a preloaded next-track source is available.
    pub(super) fn has_preloaded_next(&self) -> bool {
        let Some(preloaded) = &self.preloaded_next else {
            return false;
        };
        match &preloaded.source {
            PreloadedNextSource::Held(_) => true,
            PreloadedNextSource::Staged => {
                self.output.as_ref().is_some_and(|output| output.source.lock().unwrap().has_next())
            }
        }
    }

    /// Promote the track bookkeeping after the audio callback crossed a gapless
    /// boundary. The `PlaybackSource` already advanced to the staged next track
    /// within the same stream; this reports the finishing track's decode stats,
    /// updates service state to match, and preloads the following track. No stream
    /// rebuild, no UI gap.
    ///
    /// Reads only the `TrackCrossing` payload — both track ids and the finishing
    /// stats come from the event, not from a shared cell.
    pub(super) async fn handle_track_crossed(&mut self, crossing: TrackCrossing) {
        self.finish_listening_audio(crossing.finished_fmt.clone(), crossing.samples_decoded);
        self.finish_listening().await;
        // A gaplessly-advanced track never reaches the completion path, so this is
        // the completion log + stats for every track except an album's last.
        info!(
            "Track completed (gapless): {} ({} decode errors, {} samples)",
            crossing.finished_fmt.track_id, crossing.decode_error_count, crossing.samples_decoded
        );
        self.record_telemetry(TelemetryEvent::TrackCompleted {
            track_id: LocalId(crossing.finished_fmt.track_id.clone()),
            decode_errors: crossing.decode_error_count as u64,
        });
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::DecodeStats {
                track_id: crossing.finished_fmt.track_id.clone(),
                error_count: crossing.decode_error_count,
                samples_decoded: crossing.samples_decoded,
            },
        );

        let preloaded = match self.preloaded_next.take() {
            Some(preloaded) => preloaded,
            None => {
                warn!(
                    track_id = %crossing.incoming_fmt.track_id,
                    "Gapless boundary fired with no preloaded track; ignoring"
                );
                self.telemetry_anomaly(AnomalyKind::GaplessBoundaryDesync);
                return;
            }
        };
        let PreloadedNext { prepared: next_prepared, decoder_handle, cancel_token, .. } = preloaded;
        let track_id = crossing.incoming_fmt.track_id.clone();
        info!("Gapless boundary: now playing {}", track_id);
        self.telemetry_track_started(&track_id, TrackTransition::Gapless);

        // Swap the finishing track's prepared + decoder for the incoming one in
        // place. The phase is Playing here: a load still pending when the
        // crossing came was resolved above.
        let Some(cur) = (match &mut self.slot {
            PlaybackSlot::Active(cur) => Some(cur),
            _ => None,
        }) else {
            warn!(
                track_id = %crossing.incoming_fmt.track_id,
                "Gapless boundary fired with no active track; ignoring"
            );
            self.telemetry_anomaly(AnomalyKind::GaplessBoundaryDesync);
            return;
        };
        // Release the previous track's buffers (files shared with the new one
        // stay cached and alive).
        self.file_buffers.release(&cur.prepared, &next_prepared.file_ids());
        cur.prepared = next_prepared;
        // The finished track's silence is no part of this one's.
        self.silence = None;
        // Swap in the crossed-into decoder. The finishing track's already exited
        // (that is what fired the crossing), so dropping its handle detaches
        // nothing live.
        cur.decoder = TrackDecoder { handle: decoder_handle, cancel_token };
        // A natural transition starts at the stream's start (pregap included).
        cur.position = StreamPosition::START;

        // The crossed-into track is playing: hand its reader fetch priority over
        // the track preloaded below.
        self.mark_current_foreground();

        if !self.advance_to_preloaded().await {
            self.stop().await;
            return;
        }
        if !self.begin_listening().await {
            self.stop().await;
            return;
        }

        self.sync_audio_state();
        self.emit_state();

        self.preload_queue_front().await;

        // This boundary advanced the current track without play_track.
        self.persist_playback_state().await;
    }

    /// Advance the queue's current pointer past the finished track to the front.
    /// Used by `Next`, `AutoAdvance` (preloaded path), and the gapless boundary
    /// handler. The front IS the track being played: the preload refreshes
    /// whenever the queue mutates, so the front we advance to and the track these
    /// callers go on to play are the same one. `false` when the queue's write
    /// failed: the queue no longer says what is playing, so the caller stops.
    pub(super) async fn advance_to_preloaded(&mut self) -> bool {
        match self.playback_queue.advance_to_front().await {
            Ok(Some(_)) => true,
            Ok(None) => {
                warn!("advance_to_preloaded: queue had no front to advance to");
                self.telemetry_anomaly(AnomalyKind::PreloadStateMissing);
                true
            }
            Err(e) => {
                self.queue_failed_halting("advance the queue to the preloaded track", e);
                false
            }
        }
    }

    /// Advance the queue to the preloaded next track, then start its buffered
    /// stream if it's ready, or play it fresh otherwise. `natural` (pregap
    /// included) and `target` pass through to the player. Shared by `Next` and
    /// `AutoAdvance`, which differ only in those two.
    pub(super) async fn advance_and_play_preloaded(
        &mut self,
        preloaded_track_id: &str,
        natural: bool,
        target: PlayTarget,
    ) {
        // The shared `natural` bool is exactly the manual-skip vs auto-advance
        // distinction — the same one `Next`/`AutoAdvance` pass in. Each branch's
        // sink reports the start itself (gated on a Playing target): the
        // streaming path inside `play_preloaded_track`, the rebuild path inside
        // `play_track`.
        let transition =
            if natural { TrackTransition::AutoAdvance } else { TrackTransition::Manual };
        if !self.advance_to_preloaded().await {
            self.stop().await;
            return;
        }
        if self.has_preloaded_next() {
            info!("Using preloaded track: {}", preloaded_track_id);
            self.play_preloaded_track(natural, target, transition).await;
        } else {
            // A preload started but has no stream yet. `play_track` discards the
            // half-ready preload itself and keeps its file buffers — it is about
            // to play the same track.
            self.play_track(
                preloaded_track_id,
                TrackStart::from_natural_transition(natural),
                target,
                transition,
            )
            .await;
        }
    }

    /// Play the preloaded next track, whose decoder is already running from
    /// `preload_next_track`: attach its stream to the persistent output, tear the
    /// outgoing track down, and install it as current.
    /// - `is_natural_transition`: play from INDEX 00 (pregap included) rather
    ///   than skipping the pregap.
    /// - `target`: where it lands once audio is ready (Playing, or Paused with a
    ///   reason). Computed absolutely by the caller; a Playing target the system
    ///   refuses the speaker lands paused.
    pub(super) async fn play_preloaded_track(
        &mut self,
        is_natural_transition: bool,
        target: PlayTarget,
        transition: TrackTransition,
    ) {
        // Ask the system first: a start it refuses lands paused.
        let target = self.admit(target);
        let preloaded = match self.preloaded_next.take() {
            Some(preloaded) => preloaded,
            None => {
                error!("play_preloaded_track called without preloaded state");
                self.telemetry_anomaly(AnomalyKind::PreloadStateMissing);
                return;
            }
        };
        let PreloadedNext {
            prepared: next_prepared,
            decoder_handle,
            cancel_token,
            source: preloaded_source,
        } = preloaded;

        let track_id = next_prepared.track_id.clone();

        // The preload decoded from the track's first sample (pregap included), so
        // a direct selection that skips the pregap can't use it: discard its
        // decoder and re-decode through play_track, which seeks past the pregap.
        if !is_natural_transition && next_prepared.timeline.track_start() > StreamPosition::START {
            info!("Pregap skip needed for preloaded track - falling back to play_track");
            self.discard_preloaded_source(preloaded_source);
            discard_preloaded_decoder(&next_prepared, &cancel_token);
            self.play_track(
                &track_id,
                TrackStart::from_natural_transition(is_natural_transition),
                target,
                transition,
            )
            .await;
            return;
        }

        // The streaming path below swaps the buffered decoder in place without
        // reaching `play_track`, so report the start here (gated on a Playing
        // target — a paused load isn't a start). The pregap-skip fallback above
        // is covered by `play_track`.
        if matches!(target, PlayTarget::Playing) {
            self.telemetry_track_started(&track_id, transition);
        }

        self.retire_current_track();
        self.finish_listening().await;
        let sample_rate = next_prepared.sample_rate;
        let channels = next_prepared.channels;

        // A staged stream stays inside the live source and is promoted there.
        // A held stream is attached through the format-aware output path.
        let attached = match preloaded_source {
            PreloadedNextSource::Staged => {
                if self.promote_staged_track() {
                    Ok(())
                } else {
                    Err(PlaybackError::internal(
                        "the staged next track was no longer in the live source",
                    ))
                }
            }
            PreloadedNextSource::Held(track_stream) => {
                self.attach_track(
                    track_stream,
                    next_prepared.track_fmt(StreamPosition::START),
                    sample_rate,
                    channels,
                    StagedNextOnReplace::Discard,
                );
                Ok(())
            }
        };
        let opened =
            attached.and_then(|()| self.open_stream_to_play(&target.clone().into_track_phase()));
        if let Err(error) = opened {
            cancel_token.store(true, std::sync::atomic::Ordering::Release);
            for segment in &next_prepared.segments {
                segment.buffer().wake_readers();
            }
            drop(decoder_handle);
            self.stop_on_output_start_failure(
                PlaybackOperation::AudioOutputInit,
                "Start the audio output for the next track",
                Some(&next_prepared.track_id),
                &error,
            )
            .await;
            return;
        }

        // The incoming source is live; tear the OUTGOING decoder down and release
        // its buffers now that the incoming track's files are known — files they
        // share stay cached and alive. The incoming decoder's own token
        // (`cancel_token`) is untouched by that teardown.
        self.file_buffers.release_retired(&next_prepared.file_ids());

        self.install_active_track(
            next_prepared,
            TrackDecoder { handle: decoder_handle, cancel_token },
            TrackPhase::Paused(PausePhase::Manual),
            StreamPosition::START,
        );
        if let PlaybackSlot::Active(cur) = &mut self.slot {
            cur.phase = target.into_track_phase();
        }
        self.renderer.reanchor_airplay();
        if !self.begin_listening().await {
            self.stop().await;
            return;
        }
        self.sync_audio_state();
        self.emit_state();
        self.show_paused_load_position();

        self.preload_queue_front().await;

        // This advance bypasses play_track, so persist the now-playing track here.
        self.persist_playback_state().await;
    }
}

#[cfg(test)]
#[path = "advance_tests.rs"]
mod tests;
