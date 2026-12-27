//! The main player's persistent output stream.
//!
//! One output lives per `(sample_rate, channels)` for as long as playback
//! continues in that format. Its device stream opens when a track of it starts
//! to play: a load that lands paused opens none, so a computer with no sound
//! output says so when the person asks to play. Track transitions — a fresh
//! play, a seek, a manual next, a preload promotion — swap what the audio
//! callback reads via `PlaybackSource::replace`; they don't rebuild the device
//! stream. The output is torn down only on a format change, `stop()` or a
//! stream error, and its stream is opened again on the device's report that the
//! stream can't go on (`follow_output_device`). The in-callback gapless
//! crossing (`PlaybackSource::pull_samples`) swaps in place and never touches
//! this.

use super::*;
use crate::audio_output::{audio_event_channel, AudioError, AudioFault};
use bae_diagnostics::ErrorFields;

impl PlaybackService {
    /// Attach `track_stream` to the output: if there is an output in this
    /// format, swap its source in place (`PlaybackSource::replace`) and, when
    /// its stream is open, notify the sink so a capture sink starts a new
    /// stream; otherwise drop the old output (releasing the device / stopping
    /// the old capture thread) and make one for this format, with no stream
    /// yet ([`Self::open_stream_to_play`]).
    pub(super) fn attach_track(
        &mut self,
        track_stream: TrackStream,
        fmt: TrackFmt,
        sample_rate: u32,
        channels: u32,
        staged_next: StagedNextOnReplace,
    ) {
        if let Some(out) = &mut self.output {
            if out.sample_rate == sample_rate && out.channels == channels {
                // Swap the source and flush the receiver under the same lock every
                // audio-event push takes, so the two are atomic: everything queued
                // at that instant belongs to the outgoing track and is dropped (a
                // stale `Completion` would otherwise stamp the incoming track
                // `Completed` and mute it), and everything pushed after belongs to
                // the new one.
                {
                    let mut source = out.source.lock().unwrap();
                    match staged_next {
                        StagedNextOnReplace::Discard => source.replace(track_stream, fmt),
                        StagedNextOnReplace::Preserve => {
                            source.replace_preserving_staged_next(track_stream, fmt)
                        }
                    }
                    if let Some(open) = &mut out.open {
                        while open.audio_events.pop().is_some() {}
                    }
                }
                // A same-format swap keeps the one device stream; tell the sink so
                // a capture sink starts a new stream, preserving "one stream per
                // non-gapless transition" for the test capture sinks (a no-op on
                // real devices).
                if out.open.is_some() {
                    self.audio_output.on_source_replaced();
                }
                return;
            }
        }

        // Cancel the old output's source before dropping it: a format change
        // discards the outgoing track's source, whose decoder
        // `teardown_local_playback` stopped only via its AVIO token — and a
        // decoder parked writing a full ring unparks only on the sink's cancel
        // flag, so without this it would park forever.
        self.discard_output();
        let source = Arc::new(Mutex::new(
            source::PlaybackSource::new(track_stream, fmt).following(self.replay_gain_mode.clone()),
        ));
        self.output = Some(OutputStream { source, sample_rate, channels, open: None });
    }

    /// Open the output's stream when the load now on it, in `phase`, is headed
    /// for Playing. A load whose stream won't open has failed: the output is
    /// dropped and its source cancelled, so a decoder filling its ring exits.
    pub(super) fn open_stream_to_play(&mut self, phase: &TrackPhase) -> Result<(), PlaybackError> {
        if phase.intent() != PlayIntent::Playing {
            return Ok(());
        }
        let opened = self.open_stream(Vec::new());
        if opened.is_err() {
            self.discard_output();
        }
        opened
    }

    /// Open the output's stream before a paused track plays on. When it won't
    /// open, the track stays paused where it is, for the next press to try
    /// again: give the speaker back and tell the person why. Whether the track
    /// can play.
    pub(super) fn open_stream_to_resume(&mut self) -> bool {
        let Err(error) = self.open_stream(Vec::new()) else {
            return true;
        };
        self.audio_focus.release();
        self.telemetry_playback_failed(PlaybackOperation::AudioOutputInit);
        let reason = output_start_failed(
            &self.diagnostics,
            "Start the audio output to resume a paused track",
            self.current_track_id(),
            &error,
        );
        self.emit_state();
        emit_progress(&self.progress_tx, PlaybackProgress::ResumeFailed { reason });
        false
    }

    /// Open a stream over the output's source on the current default device,
    /// when there is an output and it has none. `carry_events` are events
    /// already queued for this source that the new stream's channel must hold.
    /// A failure leaves the output as it was, with no stream.
    pub(super) fn open_stream(
        &mut self,
        carry_events: Vec<AudioEvent>,
    ) -> Result<(), PlaybackError> {
        let Some(out) = &mut self.output else {
            return Ok(());
        };
        if out.open.is_some() {
            return Ok(());
        }
        let (mut audio_event_tx, audio_events) =
            audio_event_channel(&self.diagnostics).map_err(|error| {
                let fault = AudioFault::EventRelayThread(Arc::new(error));
                PlaybackError::AudioOutput(AudioError::Unexpected(fault))
            })?;
        for event in carry_events {
            audio_event_tx.push(event);
        }
        let stream = self
            .audio_output
            .create_stream(
                out.source.clone(),
                out.sample_rate,
                out.channels,
                audio_event_tx,
                self.position_update_interval_ms,
            )
            .map_err(PlaybackError::AudioOutput)?;
        stream.play().map_err(PlaybackError::AudioOutput)?;
        out.open = Some(OpenStream { stream, audio_events });
        Ok(())
    }

    /// The output stopped sending partway through a track — a conversion for
    /// the AirPlay receiver failed, or the Android device stream failed or
    /// couldn't be reopened on a new default device. That is bae's own
    /// failure: report it, tell the person, and stop rather than play on with
    /// audio missing.
    pub(super) async fn output_stopped_sending(&mut self, fault: AudioFault) {
        self.diagnostics.report_bug("keep the audio output playing", &fault);
        self.fail_playback(
            PlaybackOperation::OutputStopped,
            crate::PlaybackErrorReason::of_error(&fault, &fault),
        );
        self.stop().await;
    }

    /// Playback needed the output and it didn't start: tell the person why,
    /// report `failure`, and stop. `operation` and `track_id` say in the log
    /// what needed it.
    pub(super) async fn stop_on_output_start_failure(
        &mut self,
        failure: PlaybackOperation,
        operation: &'static str,
        track_id: Option<&str>,
        error: &PlaybackError,
    ) {
        let reason = output_start_failed(&self.diagnostics, operation, track_id, error);
        self.fail_playback(failure, reason);
        self.stop().await;
    }

    /// Promote the stream already staged inside the live source. The source
    /// performs the ownership-preserving swap; this owner synchronizes it with
    /// event draining and output notification exactly like `attach_track`.
    pub(super) fn promote_staged_track(&mut self) -> bool {
        let Some(out) = &mut self.output else {
            return false;
        };
        {
            let mut source = out.source.lock().unwrap();
            if !source.promote_staged_next() {
                return false;
            }
            if let Some(open) = &mut out.open {
                while open.audio_events.pop().is_some() {}
            }
        }
        if out.open.is_some() {
            self.audio_output.on_source_replaced();
        }
        true
    }

    /// Drop the output (if any), cancelling its source so a decoder filling the
    /// source's ring exits. A source a panic poisoned is thrown away with the
    /// output, so it is cancelled all the same: cancelling only tells its
    /// tracks' streams to end.
    pub(super) fn discard_output(&mut self) {
        if let Some(out) = self.output.take() {
            out.source.lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel();
        }
    }

    /// Replace the output's stream, which its device stopped playing — `detail`
    /// is the device's report — with one over the SAME `PlaybackSource`, on the
    /// now-current default device. Playback position and state ride on the
    /// source and the shared atomic, so they survive the swap; a brief glitch at
    /// the switch is acceptable. A reopening that can't get a device fails loud —
    /// emit a `PlaybackError` and stop — rather than leaving a silently dead
    /// stream.
    pub(super) async fn follow_output_device(&mut self, open: OpenStream, detail: &str) {
        let OpenStream { stream, mut audio_events } = open;
        // Release the old device before binding the new one.
        drop(stream);
        // Carry events already queued for this (unchanged) source onto the new
        // channel — the callback pushed them under the source lock before the
        // stream was dropped, and a `Completion` among them can never re-fire.
        let mut pending = Vec::new();
        while let Some(event) = audio_events.pop() {
            pending.push(event);
        }
        info!(
            detail,
            "The output stream can't go on on its device; rebuilding it on the current default"
        );
        if let Err(error) = self.open_stream(pending) {
            self.stop_on_output_start_failure(
                PlaybackOperation::DeviceRebuild,
                "Rebuild the audio output on the current default device",
                None,
                &error,
            )
            .await;
        }
    }
}

/// What the person is told when `operation` couldn't start the audio output:
/// the device's or the speaker's problem by name, or bae's own failure, which
/// goes to `diagnostics`' crash reporter. Either way the log keeps the whole
/// error with its causes.
pub(super) fn output_start_failed(
    diagnostics: &Diagnostics,
    operation: &'static str,
    track_id: Option<&str>,
    error: &PlaybackError,
) -> crate::PlaybackErrorReason {
    let cause = bae_util::error_text::CauseChain(error);
    let detail = match track_id {
        Some(track_id) => format!("Track {track_id}: {cause}"),
        None => cause.to_string(),
    };
    if error.is_bug() {
        diagnostics.report_bug_logged_as(operation, &detail, &ErrorFields::of(error));
    } else {
        warn!("{operation}: the audio output didn't start: {detail}");
    }
    error.ui_reason()
}

#[cfg(test)]
#[path = "output_tests.rs"]
mod tests;
