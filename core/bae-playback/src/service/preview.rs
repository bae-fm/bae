use super::*;
use crate::preview_player::AfterPreview;

/// Preview coordination. The preview mechanics live in `PreviewPlayer` — which
/// also records whether starting a preview paused the main player — and the
/// service owns the main player, so these handlers do the pausing and the resume
/// the preview asks for when it ends.
impl PlaybackService {
    /// Pause main player for preview. Called after a preview successfully starts
    /// so that a failed preview start doesn't leave the main player paused.
    async fn pause_main_for_preview(&mut self) {
        // Apply what the output reported before this pause first, so no
        // earlier position follows the one the pause reports.
        self.drain_current_audio_events().await;
        // Pause the main player only if it is actually playing (a load still
        // filling counts as playing intent). A paused/stopped main player is left
        // alone, and the preview is told nothing, so its end doesn't spuriously
        // resume it.
        let playing = matches!(
            &self.slot,
            PlaybackSlot::Active(cur) if cur.phase.intent() == PlayIntent::Playing
        );
        if playing {
            self.preview.main_player_paused();
            self.pause_current_track();
        }
    }

    /// Resume the main player the ended preview had paused, unless the system
    /// refuses the speaker or the output won't open, which leaves it paused.
    async fn resume_main_player(&mut self) {
        if !matches!(self.slot, PlaybackSlot::Active(_)) || !self.audio_focus_granted() {
            return;
        }
        // A track loaded paused while the preview played has no stream yet.
        if !self.open_stream_to_resume() {
            return;
        }
        if self.current_read_failed() {
            self.play_afresh().await;
            return;
        }
        self.play_on();
        self.sync_audio_state();
        self.emit_state();
    }

    /// Stop preview because main playback is taking over. Main starts itself, so
    /// the resume the preview hands back is dropped rather than acted on.
    pub(super) fn stop_preview_for_main_playback(&mut self) {
        drop(self.preview.stop());
    }

    /// Preview a local source window. The same target toggles off (and resumes
    /// main); a different target switches and pauses the main player.
    pub(super) async fn preview_play(&mut self, target: bae_track_audio::PreviewTarget) {
        if self.preview.current_target() == Some(&target) {
            self.preview_stop().await;
            return;
        }
        // A preview plays sound of its own: ask the system first.
        if !self.audio_focus_granted() {
            return;
        }

        // Pause the main player only once the preview has actually started, so a
        // failed preview start never leaves the main player paused. A failure
        // ships the matching operation: the file couldn't be prepared, or the
        // audio stream couldn't be built.
        use crate::preview_player::PreviewPlayOutcome;
        match self.preview.play(target, self.audio_device.as_ref()).await {
            PreviewPlayOutcome::Started => self.pause_main_for_preview().await,
            PreviewPlayOutcome::SetupFailed(reason) => {
                self.telemetry_playback_failed(PlaybackOperation::Preview);
                self.preview_failed(reason).await;
            }
            PreviewPlayOutcome::StreamStartFailed(reason) => {
                self.telemetry_playback_failed(PlaybackOperation::StreamStart);
                self.preview_failed(reason).await;
            }
        }
    }

    /// A preview that could not start: tell the screens why. It is the
    /// preview's failure alone, so the main player plays on, or gets back the
    /// resume an earlier preview, which this one replaced, owed it.
    async fn preview_failed(&mut self, reason: crate::PlaybackErrorReason) {
        emit_progress(&self.progress_tx, PlaybackProgress::PreviewFailed { reason });
        self.preview_stop().await;
    }

    /// Stop any active preview and resume the main player if it was paused for it.
    pub(super) async fn preview_stop(&mut self) {
        if self.preview.stop() == AfterPreview::ResumeMain {
            self.resume_main_player().await;
        }
    }

    /// Natural preview completion: stop the preview and resume the main player.
    pub(super) async fn preview_completed(&mut self) {
        info!("Preview finished");
        self.preview_stop().await;
    }

    /// Start the preview again on the current default device when its stream's
    /// device reported that the stream can't go on, as the main player's stream
    /// is rebuilt (`follow_output_device`). A preview that can't start again
    /// ends, handing the main player back the resume it is owed.
    pub(super) async fn follow_preview_output_device(&mut self) {
        let Some(detail) = self.preview.take_output_invalidation() else {
            return;
        };
        info!(
            detail,
            "The preview's output stream can't go on on its device; starting it again on the current default"
        );
        self.preview.restart_on_current_device(self.audio_device.as_ref()).await;
        if !self.preview.is_active() {
            self.preview_stop().await;
        }
    }
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
