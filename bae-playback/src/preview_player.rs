//! # Preview Player
//!
//! A self-contained second audio player for auditioning a local file before
//! import. It opens its own audio output — a second one from the same device the
//! service opened the main player's from — and runs one shared `StreamPipeline`
//! at a time, entirely separate from the main playback pipeline. The only point
//! of contact with the main player is that previewing pauses it and ending the
//! preview resumes it: this player remembers whether it did the pausing, and
//! `PlaybackService` — which owns the main player — carries out the pause and the
//! resume it asks for.
//!
//! Preview has only Idle/Playing/Paused — no Loading/Buffering state — so it
//! emits Playing/Paused immediately and drops the pipeline's ready receiver (the
//! main player uses it to arm a ready-watcher). The demand-driven local fill
//! keeps the ring fed; the audio callback outputs silence until the first
//! samples land.

use crate::audio_output::{
    AudioEvent, AudioEventReceiver, AudioOutputControls, AudioOutputDevice, AudioState,
    PlayerOutput,
};
use crate::progress::{emit_progress, PlaybackProgress, PositionMotion, PreviewState};
use crate::service::{dispatch_command, OwnCommands, PlaybackCommand};
use crate::source::TrackFmt;
use crate::stream_pipeline::{
    log_stream_diagnostic, report_dropped_audio_events, start_stream_pipeline, DecodeFailureReport,
    DecoderSetup, StreamPipeline,
};
use crate::timeline::{StreamPosition, TrackTimeline};
use bae_audio::sparse_buffer::{create_sparse_buffer, SharedSparseBuffer};
use bae_diagnostics::{Diagnostics, ReportedTask};
use bae_track_audio::data_source::{AudioDataReader, LocalReader};
use bae_track_audio::{PreviewTarget, SegmentDecodeParams, StreamDecodeParams};
use bae_util::task_failure::TaskFailed;
use coven::{FileBudget, FileLease};
use std::path::Path;
use std::time::Duration;
use tokio::sync::mpsc as tokio_mpsc;
use tracing::{error, info, warn};

/// A started preview failed: tell the screens why and end the preview. It is
/// a preview's failure, not playback's, so nothing here halts the main player;
/// ending the preview hands the main player back any resume it owed.
fn preview_failed(
    progress_tx: &tokio_mpsc::UnboundedSender<PlaybackProgress>,
    command_tx: &OwnCommands,
    reason: crate::PlaybackErrorReason,
) {
    emit_progress(progress_tx, PlaybackProgress::PreviewFailed { reason });
    dispatch_command(command_tx, PlaybackCommand::PreviewStop);
}

/// The preview shape of a fill-error handler: the audition has one file and one
/// buffer, so a failed byte fill can only mean this preview is unplayable — it
/// ends with the failure. (The fill has already failed the buffer with the
/// same error, unblocking the decoder.)
fn preview_fill_error_handler(
    progress_tx: tokio_mpsc::UnboundedSender<PlaybackProgress>,
    command_tx: OwnCommands,
) -> bae_track_audio::data_source::FillErrorHandler {
    Box::new(move |error| {
        preview_failed(&progress_tx, &command_tx, crate::read_failure_reason(&error));
    })
}

/// The outcome of a preview [`PreviewPlayer::play`] attempt. `Started` is the
/// success; the two failures name which stage failed, with why, so the service
/// reports the right `playback_failed` operation and tells the screens — the
/// file couldn't be prepared (stat/probe) vs. the audio output stream couldn't
/// be built and started.
pub(crate) enum PreviewPlayOutcome {
    Started,
    SetupFailed(crate::PlaybackErrorReason),
    StreamStartFailed(crate::PlaybackErrorReason),
}

#[cfg(test)]
impl PreviewPlayOutcome {
    fn started(&self) -> bool {
        matches!(self, Self::Started)
    }
}

/// What ending a preview asks of the main player. A preview that paused the main
/// player owes it a resume when it ends; one started while the main player was
/// already paused or stopped owes nothing.
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AfterPreview {
    ResumeMain,
    LeaveMain,
}

/// A second audio player dedicated to previewing a local file. Holds all preview
/// state; the main player coordinates pause/resume around it but never reaches
/// into these fields.
pub(crate) struct PreviewPlayer {
    /// The runtime the service runs on, which the event listener runs on.
    runtime: tokio::runtime::Handle,
    /// Progress sink, cloned from the service so preview emits the same
    /// `PlaybackProgress` stream the UI already subscribes to.
    progress_tx: tokio_mpsc::UnboundedSender<PlaybackProgress>,
    /// Command sink, used by the event listener to post `PreviewCompleted`
    /// back to the service's command loop.
    command_tx: OwnCommands,
    /// How often (ms) the audio callback emits position updates to the UI.
    position_update_interval_ms: u32,
    /// Separate audio output for preview, opened from the service's audio device
    /// on first play and retained across plays. Preview's play/pause authority is
    /// this output's state atomic — its own truth, distinct from the main
    /// player's slot.
    audio_output: Option<PlayerOutput>,
    /// The currently-loaded preview, if any.
    active: Option<ActivePreview>,
    /// Set when starting a preview paused the main player, so ending the preview
    /// resumes it. Switching to another preview keeps it — the main player stays
    /// paused across the switch and is still owed its resume.
    paused_main_player: bool,
    /// Where the preview's probe, fill, decoder and event listener report a
    /// panic.
    diagnostics: Diagnostics,
    /// The installation's places for open files: each preview takes one for
    /// its probe and its fill, which holds it while the preview plays.
    files: FileBudget,
    /// Every preview's fill, which holds its file open until it ends, for a
    /// test to wait on.
    #[cfg(test)]
    fills: Vec<bae_track_audio::data_source::FillTask>,
}

/// What is being previewed: the source window, how long it plays for, the PCM
/// format it decodes to, and the buffer its bytes stream through. A seek
/// rebuilds the pipeline over exactly this — the buffer included, so the reader
/// is not restarted.
#[derive(Clone)]
struct PreviewSource {
    target: PreviewTarget,
    duration: Duration,
    sample_rate: u32,
    channels: u32,
    /// Sparse buffer for the current preview, retained across seeks; the owner
    /// cancels it on stop.
    buffer: SharedSparseBuffer,
}

impl PreviewSource {
    /// The window's timeline: a preview has no pregap, so its stream and its
    /// track start together.
    fn timeline(&self) -> TrackTimeline {
        TrackTimeline::new(Some(self.duration), Duration::ZERO)
    }
}

/// One loaded preview: what it plays, the event-listener task, and the live
/// streaming pipeline.
struct ActivePreview {
    source: PreviewSource,
    /// The preview event-listener task (aborted on stop/seek).
    listener_handle: ReportedTask,
    pipeline: StreamPipeline,
}

impl PreviewPlayer {
    pub(crate) fn new(
        runtime: tokio::runtime::Handle,
        progress_tx: tokio_mpsc::UnboundedSender<PlaybackProgress>,
        command_tx: OwnCommands,
        position_update_interval_ms: u32,
        diagnostics: Diagnostics,
        files: FileBudget,
    ) -> Self {
        Self {
            runtime,
            progress_tx,
            command_tx,
            position_update_interval_ms,
            audio_output: None,
            active: None,
            paused_main_player: false,
            diagnostics,
            files,
            #[cfg(test)]
            fills: Vec::new(),
        }
    }

    /// Record that starting this preview paused the main player. The caller owns
    /// the main player and does the pausing; ending the preview hands the resume
    /// back to it.
    pub(crate) fn main_player_paused(&mut self) {
        self.paused_main_player = true;
    }

    /// Exact source window currently being previewed, if any.
    pub(crate) fn current_target(&self) -> Option<&PreviewTarget> {
        self.active.as_ref().map(|active| &active.source.target)
    }

    /// Whether a preview file is loaded (playing or paused).
    pub(crate) fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Start a fresh preview of `target`. Switches off any currently-loaded
    /// preview first. The outcome distinguishes a clean start from a setup
    /// failure (stat/probe) and a stream-start failure, so the service reports
    /// the matching `playback_failed` operation.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: plays a local file before its import, before coven records it"
    )]
    pub(crate) async fn play(
        &mut self,
        target: PreviewTarget,
        audio_device: &dyn AudioOutputDevice,
    ) -> PreviewPlayOutcome {
        // Tear the active preview down without clearing the main-player marker —
        // the new preview keeps main paused and still owes it a resume.
        if self.active.is_some() {
            self.tear_down();
        }

        let source_size = match tokio::fs::metadata(target.path()).await {
            Ok(metadata) => metadata.len(),
            Err(e) => {
                error!("Failed to stat preview file {}: {}", target.path().display(), e);
                return PreviewPlayOutcome::SetupFailed(crate::PlaybackErrorReason::internal(
                    format!("the file to preview couldn't be read: {e}"),
                ));
            }
        };

        // The preview holds one place: the probe opens the file in it, and
        // once the probe closes it the fill opens the file in it and holds it
        // while the preview plays. play takes the lease here, while it holds
        // no other place.
        let lease = bae_store::lease_one(&self.files).await;
        let Some(probe) = probe_preview_audio(&self.diagnostics, target.path(), &lease).await
        else {
            return PreviewPlayOutcome::SetupFailed(crate::PlaybackErrorReason::internal(
                "the file to preview couldn't be probed",
            ));
        };
        let Some(duration) = target.duration(probe.duration, probe.sample_rate.get()) else {
            error!(
                path = %target.path().display(),
                start_sample = target.span().start_sample,
                end_sample = target.span().end_sample,
                "Preview target has an empty or reversed sample window"
            );
            return PreviewPlayOutcome::SetupFailed(crate::PlaybackErrorReason::internal(
                "the window to preview is empty or reversed",
            ));
        };

        let buffer = create_sparse_buffer(source_size);
        let opened = lease.place().await.open_async(target.path()).await;
        let reader: Box<dyn AudioDataReader> =
            Box::new(LocalReader::new(opened, target.path(), self.diagnostics.clone()));
        let fill = reader.start_reading(
            buffer.clone(),
            preview_fill_error_handler(self.progress_tx.clone(), self.command_tx.clone()),
        );
        #[cfg(test)]
        self.fills.push(fill);
        #[cfg(not(test))]
        drop(fill);

        let started = self
            .start_streaming(
                PreviewSource {
                    target: target.clone(),
                    duration,
                    sample_rate: probe.sample_rate.get(),
                    channels: probe.channels.get(),
                    buffer,
                },
                None,
                false,
                audio_device,
            )
            .await;
        if started {
            info!("Preview started: {}", target.path().display());
            PreviewPlayOutcome::Started
        } else {
            PreviewPlayOutcome::StreamStartFailed(crate::PlaybackErrorReason::internal(
                "the preview's audio stream couldn't start",
            ))
        }
    }

    /// Seek by slider ratio (0.0–1.0) within the active preview window.
    pub(crate) async fn seek_by_ratio(&mut self, ratio: f64, audio_device: &dyn AudioOutputDevice) {
        let Some(active) = self.active.as_ref() else {
            return;
        };
        let position = active
            .source
            .timeline()
            .position_at_progress(ratio)
            .expect("a preview window has a length");
        self.seek(position, audio_device).await;
        // The player has taken the seek, whatever it came to, which a seek
        // bar that held the drop's position waits to hear. A seek that ended
        // the preview left it no position, and the count goes with it.
        emit_progress(&self.progress_tx, PlaybackProgress::PreviewSeekTaken);
    }

    /// Seek within the active preview. Tears down the current pipeline (retaining
    /// the buffer) and rebuilds a fresh one seeked to `position`.
    pub(crate) async fn seek(
        &mut self,
        position: StreamPosition,
        audio_device: &dyn AudioOutputDevice,
    ) {
        let Some(active) = self.active.as_ref() else {
            return;
        };
        if active.source.duration.is_zero() {
            return;
        }

        let source = active.source.clone();
        let buffer = source.buffer.clone();

        // The player has accepted the seek, so it sends the target as the
        // preview's position now; a bar draws it at once and shows no earlier
        // position while the player rebuilds the stream.
        emit_progress(
            &self.progress_tx,
            PlaybackProgress::preview_position(position, PositionMotion::Held),
        );

        let was_paused = self
            .audio_output
            .as_ref()
            .map(|o| o.get_state() == AudioState::Paused)
            .unwrap_or(false);

        // Shut the old pipeline down — cancelling the decoder and joining it —
        // so the fresh decoder can reuse the retained buffer.
        let active = self.active.take().unwrap();
        // The old reader's chunks stay held until the new decoder is ready.
        let seek_hold = buffer.keep_for_seek();
        active.listener_handle.abort();
        active.pipeline.shutdown_for_seek(&self.diagnostics, std::slice::from_ref(&buffer)).await;

        let started = self
            .start_streaming(source, Some((position, seek_hold)), was_paused, audio_device)
            .await;

        // The rebuild failed: the old pipeline is torn down and `start_streaming`
        // cancelled the buffer, so the preview is gone (no zombie). Surface Idle
        // so the UI stops showing a preview that no longer exists rather than
        // freezing on the pre-seek state.
        if !started {
            if let Some(preview_output) = &self.audio_output {
                preview_output.set_state(AudioState::Stopped);
            }
            self.end_output_playback();
            emit_progress(
                &self.progress_tx,
                PlaybackProgress::PreviewStateChanged(PreviewState::Idle),
            );
            preview_failed(
                &self.progress_tx,
                &self.command_tx,
                crate::PlaybackErrorReason::internal("the preview's audio stream couldn't restart"),
            );
            return;
        }

        // The new stream plays from the target, so the player sends the
        // position. A paused preview's listener sends no progress update with
        // the position, and a playing preview's listener keeps sending
        // updates from the new position.
        emit_progress(&self.progress_tx, PlaybackProgress::preview_seeked(position));
    }

    /// The active preview's output stream's report, if its device made one,
    /// that the stream can't go on as built: the system routed audio somewhere
    /// it doesn't follow, or its device went away.
    pub(crate) fn take_output_invalidation(&self) -> Option<String> {
        self.active.as_ref()?.pipeline.take_invalidation()
    }

    /// Start the active preview again from where its stream got to, on the
    /// current default device, after the device reported that the stream can't
    /// go on. It restarts as a seek does, so a paused preview stays paused, and
    /// a start that fails leaves no preview.
    pub(crate) async fn restart_on_current_device(&mut self, audio_device: &dyn AudioOutputDevice) {
        let position = self
            .active
            .as_ref()
            .expect("the preview whose stream reported it can't go on")
            .pipeline
            .position();
        self.seek(position, audio_device).await;
    }

    /// Toggle pause/resume on the active preview.
    pub(crate) fn toggle_pause(&mut self) {
        let Some(preview_output) = &self.audio_output else {
            return;
        };
        match preview_output.get_state() {
            AudioState::Playing => self.set_paused(true),
            AudioState::Paused => self.set_paused(false),
            _ => {}
        }
    }

    /// Pause the active preview, or play it on: a preview already in the
    /// state asked for stays as it is, so a pause never starts a paused
    /// preview.
    pub(crate) fn set_paused(&self, paused: bool) {
        let Some(active) = self.active.as_ref() else {
            return;
        };
        let target = active.source.target.clone();
        let duration_ms = active.source.duration.as_millis() as u64;

        let Some(preview_output) = &self.audio_output else {
            return;
        };

        match (preview_output.get_state(), paused) {
            (AudioState::Playing, true) => {
                preview_output.set_state(AudioState::Paused);
                // Where the clip stopped, which the output reported up to a
                // report interval ago.
                emit_progress(
                    &self.progress_tx,
                    PlaybackProgress::preview_position(
                        active.pipeline.position(),
                        PositionMotion::Held,
                    ),
                );
                emit_progress(
                    &self.progress_tx,
                    PlaybackProgress::PreviewStateChanged(PreviewState::Paused {
                        target,
                        duration_ms,
                    }),
                );
            }
            (AudioState::Paused, false) => {
                preview_output.set_state(AudioState::Playing);
                emit_progress(
                    &self.progress_tx,
                    PlaybackProgress::PreviewStateChanged(PreviewState::Playing {
                        target,
                        duration_ms,
                    }),
                );
            }
            _ => {}
        }
    }

    /// End preview playback and tear its pipeline down. Does not touch the main
    /// player — the caller owns it, and the returned [`AfterPreview`] says
    /// whether this preview owes it a resume.
    pub(crate) fn stop(&mut self) -> AfterPreview {
        self.tear_down();
        self.end_output_playback();
        if std::mem::take(&mut self.paused_main_player) {
            AfterPreview::ResumeMain
        } else {
            AfterPreview::LeaveMain
        }
    }

    /// The output's playback ended with the preview's. Switching to another
    /// preview doesn't end it, so the device switches straight from one
    /// preview's rate to the next's.
    fn end_output_playback(&mut self) {
        if let Some(preview_output) = &mut self.audio_output {
            preview_output.playback_ended();
        }
    }

    /// Tear the loaded preview down and park its output. Leaves the main-player
    /// marker standing: switching previews reuses this, and the main player stays
    /// paused across the switch.
    fn tear_down(&mut self) {
        let was_previewing = self.active.is_some();
        if let Some(active) = self.active.take() {
            active.listener_handle.abort();
            // Cancelling the buffer after the pipeline stops the local reader and
            // unblocks a decoder parked on a read.
            active.pipeline.cancel();
            active.source.buffer.cancel();
        }

        if let Some(preview_output) = &self.audio_output {
            preview_output.set_state(AudioState::Stopped);
        }

        if was_previewing {
            info!("Preview stopped");
            emit_progress(
                &self.progress_tx,
                PlaybackProgress::PreviewStateChanged(PreviewState::Idle),
            );
        }
    }

    /// Build and start the shared streaming pipeline for a preview. Shared by
    /// `play` (`seek=None`) and `seek`, which carries its position and the hold on the old decoder's chunks. On success installs the `ActivePreview`
    /// and returns true; on failure cancels the buffer and returns false.
    async fn start_streaming(
        &mut self,
        source: PreviewSource,
        seek: Option<(StreamPosition, bae_audio::sparse_buffer::SeekHold)>,
        paused: bool,
        audio_device: &dyn AudioOutputDevice,
    ) -> bool {
        if self.audio_output.is_none() {
            match audio_device.open_output() {
                Ok(output) => {
                    self.audio_output = Some(PlayerOutput::new(
                        output,
                        AudioOutputControls::new(crate::Volume::FULL),
                    ))
                }
                Err(e) => {
                    error!("Failed to open the preview audio output: {:?}", e);
                    source.buffer.cancel();
                    return false;
                }
            }
        }

        // The offset is relative to the selected source window. No recorded
        // landing byte exists for an unimported file, so the decoder sample-seeks.
        let starts_at = seek.as_ref().map_or(StreamPosition::START, |(position, _)| *position);
        let start_offset = starts_at.frames(source.sample_rate);
        let decode = StreamDecodeParams::new(
            vec![SegmentDecodeParams::new(
                source.buffer.clone(),
                source.target.span(),
                start_offset,
            )],
            true,
            0,
            0,
        );

        // Preview never chains, and plays an unimported file (no stored loudness
        // measurements) at unity gain. The listener reads position off this fmt,
        // carried on the event stream.
        let fmt = TrackFmt {
            track_id: coven::path_text(source.target.path()),
            timeline: source.timeline(),
            starts_at,
            loudness: crate::TrackLoudness::unmeasured(),
        };

        let progress_tx = self.progress_tx.clone();
        let command_tx = self.command_tx.clone();
        let target = source.target.clone();
        let duration = source.duration;
        let buffer = source.buffer.clone();
        let setup = DecoderSetup::new(
            decode,
            source.sample_rate,
            source.channels,
            "Preview decode",
            DecodeFailureReport::LogOnly,
        );
        let diagnostics = self.diagnostics.clone();
        let runtime = self.runtime.clone();
        let active = match start_stream_pipeline(
            &self.diagnostics,
            self.audio_output.as_mut().unwrap(),
            setup,
            fmt,
            self.position_update_interval_ms,
            move |pipeline, audio_events, ready| {
                // A seek's kept chunks are released once the new decoder is
                // ready to play, or gone.
                if let Some((_, seek_hold)) = seek {
                    diagnostics.spawn_reported(
                        &runtime,
                        "release a preview seek's kept chunks",
                        async move {
                            drop(ready.await);
                            drop(seek_hold);
                        },
                        |_| {},
                    );
                }
                ActivePreview {
                    source,
                    listener_handle: spawn_preview_listener(
                        &runtime,
                        &diagnostics,
                        progress_tx,
                        command_tx,
                        audio_events,
                    ),
                    pipeline,
                }
            },
        )
        .await
        {
            Ok(start) => start,
            Err(e) => {
                error!("Failed to start preview stream: {:?}", e);
                buffer.cancel();
                return false;
            }
        };

        // Preview's play/pause authority is its own audio-output state atomic.
        let preview_output = self.audio_output.as_ref().unwrap();
        preview_output.set_state(if paused { AudioState::Paused } else { AudioState::Playing });

        let dur_ms = duration.as_millis() as u64;
        let preview_state = if paused {
            PreviewState::Paused { target: target.clone(), duration_ms: dur_ms }
        } else {
            PreviewState::Playing { target: target.clone(), duration_ms: dur_ms }
        };
        emit_progress(&self.progress_tx, PlaybackProgress::PreviewStateChanged(preview_state));

        self.active = Some(active);
        true
    }
}

/// Spawn the preview event-listener task. Keeps the preview-specific arms
/// (Position → `PreviewPositionUpdate`, Completion → `PreviewCompleted`) and
/// delegates the diagnostics and dropped-event accounting to the shared unit.
/// A listener that panics is reported, and the preview ends with an error
/// rather than sit at its last position.
fn spawn_preview_listener(
    runtime: &tokio::runtime::Handle,
    diagnostics: &Diagnostics,
    progress_tx: tokio_mpsc::UnboundedSender<PlaybackProgress>,
    command_tx: OwnCommands,
    audio_events: AudioEventReceiver,
) -> ReportedTask {
    let on_panic_progress = progress_tx.clone();
    let on_panic_command = command_tx.clone();
    diagnostics.spawn_reported(
        runtime,
        "follow the preview's audio events",
        listen_to_preview(diagnostics.clone(), progress_tx, command_tx, audio_events),
        move |failed| {
            preview_failed(
                &on_panic_progress,
                &on_panic_command,
                crate::PlaybackErrorReason::internal(failed),
            );
        },
    )
}

/// The preview event listener's work: turn the preview output's audio events
/// into preview progress until the preview completes or fails.
async fn listen_to_preview(
    diagnostics: Diagnostics,
    progress_tx: tokio_mpsc::UnboundedSender<PlaybackProgress>,
    command_tx: OwnCommands,
    mut audio_events: AudioEventReceiver,
) {
    loop {
        audio_events.ready().await;
        let mut completed = false;
        while let Some(event) = audio_events.pop() {
            match event {
                AudioEvent::Position((_, position)) => {
                    emit_progress(
                        &progress_tx,
                        PlaybackProgress::preview_position(position, PositionMotion::Output),
                    );
                }
                // The clip stands where its output ran dry until audio flows
                // again.
                AudioEvent::Starved { position, producer_finished: false, .. } => {
                    emit_progress(
                        &progress_tx,
                        PlaybackProgress::preview_position(position, PositionMotion::Held),
                    );
                }
                AudioEvent::Completion(_) => {
                    // The event's decode stats are dropped: a preview is
                    // not a library track, so there's nothing to record
                    // them against.
                    dispatch_command(&command_tx, PlaybackCommand::PreviewCompleted);
                    completed = true;
                }
                // The output stopped sending partway (on Android, its
                // device stream failed or couldn't be reopened on a new
                // default device; anywhere, a pull from the source
                // panicked): bae's own failure, reported, and the preview
                // ends with the reason rather than going quiet.
                AudioEvent::OutputFailed { detail } => {
                    diagnostics.report_bug("keep the preview's audio output playing", &detail);
                    preview_failed(
                        &progress_tx,
                        &command_tx,
                        crate::PlaybackErrorReason::internal(detail),
                    );
                    break;
                }
                // Diagnostics (and the never-relevant TrackCrossing) go to
                // the shared logger.
                other => {
                    log_stream_diagnostic("preview", &other);
                }
            }
            if completed {
                break;
            }
        }
        if report_dropped_audio_events(&audio_events, "preview") {
            preview_failed(
                &progress_tx,
                &command_tx,
                crate::PlaybackErrorReason::internal(
                    "Preview event queue dropped a required audio event",
                ),
            );
            break;
        }
        if completed {
            break;
        }
    }
}

async fn probe_preview_audio(
    diagnostics: &Diagnostics,
    path: &Path,
    lease: &FileLease,
) -> Option<bae_audio::ProbeResult> {
    let probe_path = path.to_path_buf();
    let lease = lease.clone();
    let result = diagnostics
        .blocking("probe the file to preview", move || {
            probe_preview_file(&probe_path, lease.place_blocking())
        })
        .await;
    resolve_preview_probe(path, result)
}

/// The probe of the file at `path`, which opens in `place` and closes when
/// the probe ends.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: probes a local file before its import, before coven records it"
)]
fn probe_preview_file(
    path: &Path,
    place: coven::LeasePlace,
) -> Result<bae_audio::ProbeResult, bae_audio::ProbeError> {
    let file = place.open(path).map_err(bae_audio::ProbeError::Io)?;
    bae_audio::probe_audio(file, path)
}

fn resolve_preview_probe(
    path: &Path,
    result: Result<Result<bae_audio::ProbeResult, bae_audio::ProbeError>, TaskFailed>,
) -> Option<bae_audio::ProbeResult> {
    let path = path.display();
    match result {
        Ok(Ok(probe)) => Some(probe),
        Ok(Err(e)) => {
            warn!("Failed to probe preview file {}: {}", path, e);
            None
        }
        Err(e) => {
            error!("Preview probe task failed for {}: {}", path, e);
            None
        }
    }
}

#[cfg(test)]
impl PreviewPlayer {
    /// Inject an active preview over a caller-built pipeline so service-level
    /// tests can exercise the completion/stop teardown seam without real audio.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub(crate) fn set_active_for_test(
        &mut self,
        path: std::path::PathBuf,
        pipeline: StreamPipeline,
        buffer: SharedSparseBuffer,
    ) {
        self.active = Some(ActivePreview {
            source: PreviewSource {
                target: PreviewTarget::whole_file(path),
                duration: Duration::from_secs(1),
                sample_rate: 44_100,
                channels: 2,
                buffer,
            },
            listener_handle: Diagnostics::noop().spawn_reported(
                &tokio::runtime::Handle::current(),
                "follow the preview's audio events",
                async {},
                |_| {},
            ),
            pipeline,
        });
    }
}

#[cfg(test)]
#[path = "preview_player_tests.rs"]
mod tests;
