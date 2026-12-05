use super::*;

impl PlaybackService {
    /// Seek the current track to `time` from its start.
    pub(super) async fn seek_to_track_time(&mut self, time: TrackTime) {
        if let PlaybackSlot::Active(cur) = &self.slot {
            let position = cur.prepared.timeline.stream_position(time);
            self.seek(position).await;
        }
    }

    /// Seek the current track to where a seek bar filled to `ratio` points,
    /// drawn as `TrackTimeline::progress` draws it. A track whose length is
    /// unknown has no position at any fill, so it stays where it is.
    pub(super) async fn seek_by_ratio(&mut self, ratio: f64) {
        let track_id = self.slot.held_track_id().map(str::to_owned);
        if let PlaybackSlot::Active(cur) = &self.slot {
            match cur.prepared.timeline.position_at_progress(ratio) {
                Some(position) => self.seek(position).await,
                None => warn!(
                    track_id = %cur.prepared.track_id,
                    ratio,
                    "seek by ratio ignored: the track's length is unknown"
                ),
            }
        }
        // Whatever the seek came to, playback has taken it, which a seek bar
        // that held the drop's position waits to hear. A seek that failed
        // ended playback, and its position went with it.
        if let Some(track_id) = track_id {
            emit_progress(&self.progress_tx, PlaybackProgress::SeekTaken { track_id });
        }
    }

    /// Seek the current track to `position` in its stream.
    pub(super) async fn seek(&mut self, position: StreamPosition) {
        // While playing remotely, the device owns the timeline: seek it, refresh
        // the position display, and skip the whole local decoder-rebuild path.
        if self.renderer.is_remote() {
            self.reset_remote_listening_position(position);
            self.renderer.seek_remote(position);
            // The device's last status is from before the seek.
            self.renderer.forget_remote_status();
            if let PlaybackSlot::Active(cur) = &mut self.slot {
                cur.position = position;
            }
            self.emit_position_display();
            return;
        }

        // Drain first so a pending gapless crossing is applied before we read the
        // current track — a seek arriving right at a boundary then rebuilds the
        // track the callback already advanced into, not the finishing one.
        self.drain_current_audio_events().await;

        // Seek only operates on an active track: take it out to tear its decoder
        // down and rebuild. A Stopped or still-resolving (Loading) slot has no
        // stream to rebuild and goes back untouched. Nothing observes the Stopped
        // slot in between — no emission, and the serial command loop can't
        // interleave anything until seek returns.
        let cur = match std::mem::replace(&mut self.slot, PlaybackSlot::Stopped) {
            PlaybackSlot::Active(cur) => cur,
            other => {
                self.slot = other;
                error!("Cannot seek: no active track");
                return;
            }
        };
        let track_id = cur.prepared.track_id.clone();

        // Same-position seek (difference < 100ms): put the track back, refresh the
        // display, no rebuild.
        let position_diff = position.abs_diff(cur.position);
        if position_diff < std::time::Duration::from_millis(100) {
            trace!(
                "Seek: Skipping seek to same position (difference: {:?} < 100ms)",
                position_diff
            );
            self.slot = PlaybackSlot::Active(cur);
            self.emit_position_display();
            return;
        }

        // The service has accepted the seek, so it sends the target as the
        // track's position now, before it rebuilds the stream. The `Seeked`
        // below says the rebuild is done.
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::position_update(cur.prepared.timeline, track_id.clone(), position),
        );

        // On AirPlay, decode is local so the rebuild below re-fills the sink at the
        // new position; FLUSH the receiver's stale buffer now and re-anchor once
        // the rebuilt stream is installed.
        self.audible_completion = None;
        self.discard_buffered_listening();
        self.renderer.flush_airplay();

        // Time the rebuild: from here to the rebuilt stream being installed.
        let seek_started_at = std::time::Instant::now();
        let generation = self.next_load_generation();
        let CurrentTrack { prepared, decoder: old_decoder, phase, position: _ } = cur;

        // Where the rebuilt load should land: seek preserves the current
        // play/pause intent. A completed track resumes audibly at the seek
        // target (rather than staying silently frozen with a Stopped atomic).
        let target = match phase {
            TrackPhase::Playing | TrackPhase::Completed => PlayTarget::Playing,
            TrackPhase::Paused(pause) => PlayTarget::Paused(pause),
            TrackPhase::Loading { target, .. } => target,
        };

        let old_buffers: Vec<_> =
            prepared.segments.iter().map(|segment| segment.buffer.clone()).collect();
        // The old decoder's reader closes after the new decoder starts: its
        // chunks stay held until the new one has landed, so the seek reuses them.
        for buffer in &old_buffers {
            buffer.keep_for_seek();
        }

        // The same Loading→ready arc the play path uses: the bar jumps to the seek
        // position via the `Seeked` below, Loading covers the wait for the demanded
        // window, and the ready-watcher confirms the target once audio flows.
        // Projecting Stopped onto the atomic silences the callback while the new
        // decoder fills, so nothing leaks from the old ring before the swap.
        self.slot =
            PlaybackSlot::Loading(LoadingTrack::Prepared(PlayingTrack::from_prepared(&prepared)));
        self.sync_audio_state();
        self.capture_listening_position();
        self.persist_listening().await;
        self.emit_state();

        let decode = prepared.decode_params(position.frames(prepared.sample_rate), true);
        let fmt = prepared.track_fmt(position);
        info!("Seek: position {:?}", position);

        // Spawn the seek's fresh decoder over the same byte buffers and swap it
        // into the persistent source (same format → `replace`). The old decoder is
        // still running against the same buffers; two readers on one sparse buffer
        // is supported, and the new decoder is spawned before the old is joined to
        // minimize the silent window.
        match self
            .start_decoder_and_install(
                prepared,
                decode,
                fmt,
                generation,
                StagedNextOnReplace::Preserve,
                TrackPhase::Loading { generation, target },
                Some((old_decoder, old_buffers)),
            )
            .await
        {
            Ok(()) => {}
            Err(error) => {
                let reason = output::output_start_failed(
                    &self.diagnostics,
                    &format!("restart the audio output for track {track_id} after a seek"),
                    &error,
                );
                self.fail_playback(PlaybackOperation::AudioOutputInit, reason);
                self.stop().await;
                return;
            }
        }

        self.record_telemetry(TelemetryEvent::SeekCompleted {
            track_id: LocalId(track_id.clone()),
            wait: seek_started_at.elapsed(),
        });

        self.emit_position_display();

        self.renderer.reanchor_airplay();
    }
}

#[cfg(test)]
#[path = "seek_tests.rs"]
mod tests;
