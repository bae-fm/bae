//! How loud the service plays: the level the library has, or where the slider is
//! while the person drags it, given to this device's output and to a receiver.
//! An output is set to a level as a device is, and nothing reads it back.

use super::*;

impl PlaybackService {
    /// The level playback plays at now: where the slider is during a drag, or
    /// what the library has, silent while it is muted.
    pub(super) async fn level_to_play(&self) -> Result<crate::Volume, bae_store::DbError> {
        match self.dragged_volume {
            Some(volume) => Ok(volume),
            None => Ok(crate::tables::playback_level(&self.store).await?.audible()),
        }
    }

    /// Give this device's output the level playback plays at; whether the
    /// level could be read. A failed read is told as a playback error and
    /// leaves the output as it was.
    pub(super) async fn take_up_level(&mut self) -> bool {
        match self.level_to_play().await {
            Ok(level) => {
                self.audio_output.set_volume(level);
                true
            }
            Err(e) => {
                self.report_unread("read the volume to play at", e);
                false
            }
        }
    }

    /// Play at `level`, on the receiver too while playing remotely. A
    /// receiver's own mute is flaky across devices, so a mute sets it silent
    /// rather than sending a mute command.
    fn play_at(&self, level: crate::Volume) {
        self.audio_output.set_volume(level);
        self.renderer.set_remote_volume(level);
    }

    /// Write `volume`, which the drag of a slider ends with, and play at the
    /// level the library then has. When the write fails, playback goes on at
    /// the level from before the drag.
    pub(super) async fn set_volume(&mut self, volume: crate::Volume) -> Result<(), SetVolumeError> {
        match crate::tables::level::set_volume(&self.store, volume).await {
            Ok(level) => {
                self.dragged_volume = None;
                self.play_at(level.audible());
                Ok(())
            }
            Err(e) => {
                error!("couldn't write the volume: {e}");
                self.end_volume_drag().await;
                Err(SetVolumeError::Level(e))
            }
        }
    }

    /// Play at `volume` while a slider is dragged there. The library gets one
    /// write, the [`Self::set_volume`] the drag ends with, so until then the
    /// slider's row and the mute stay as they were.
    pub(super) fn drag_volume(&mut self, volume: crate::Volume) {
        self.dragged_volume = Some(volume);
        self.play_at(volume);
    }

    /// The drag under way ended and the library has nothing of it: play at the
    /// level the library has. When that can't be read, playback goes on where
    /// the drag left it, and the next play reads the level again.
    pub(super) async fn end_volume_drag(&mut self) {
        if self.dragged_volume.take().is_none() {
            return;
        }
        match self.level_to_play().await {
            Ok(level) => self.play_at(level),
            Err(e) => {
                error!("couldn't read the volume from before the drag: {e}");
                self.telemetry_playback_failed(PlaybackOperation::LoadContext);
            }
        }
    }

    /// Mute or unmute: write it, and play silent or at the volume again.
    /// Already in that state means nothing changes. When the write fails,
    /// playback goes on as it was.
    pub(super) async fn set_muted(&mut self, muted: bool) -> Result<(), SetVolumeError> {
        match crate::tables::level::set_muted(&self.store, muted).await {
            Ok(Some(level)) => {
                self.dragged_volume = None;
                self.play_at(level.audible());
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(e) => {
                error!("couldn't write whether playback is muted: {e}");
                Err(SetVolumeError::Level(e))
            }
        }
    }
}

#[cfg(test)]
#[path = "level_tests.rs"]
mod tests;
