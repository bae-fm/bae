use std::{future::Future, sync::Arc};

use bae_bridge_playback::{BridgePlayback, BridgePlaybackValueState, BridgeRepeatMode};
use bae_bridge_shared::{BridgePlayOutcome, BridgePreviewTarget, BridgeTrackList};
use bae_gpui_bae_kit::{AppHandle, BridgeError, BridgeLoudness, BridgeSidePauseCountdown};

use crate::{media_session::MediaTransport, Library, PlayPause};

#[derive(Debug)]
pub enum TransportCommand {
    Pause,
    Resume,
    NextTrack,
    PreviousTrack,
    SeekByRatio(f64),
    SetVolumeLive(f32),
    SetMuted(bool),
    CancelSidePauseCountdown,
}

#[derive(Debug)]
pub enum PreviewCommand {
    Play(BridgePreviewTarget),
    SetPaused(bool),
    SeekByRatio(f64),
    Stop,
}

#[derive(Debug)]
pub enum PlaybackWrite {
    SetVolume(f32),
    SetRepeatMode(BridgeRepeatMode),
    SetShuffle(bool),
    SetLoudness(BridgeLoudness),
    SetShowRemainingTime(bool),
    SetPauseBetweenSides(bool),
    SetSidePauseCountdown(BridgeSidePauseCountdown),
    DismissFailure,
}

#[derive(Debug)]
pub enum PlayRequest {
    Release { id: String, start_track: Option<String>, shuffle: bool },
    Releases(Vec<String>),
    LibraryShuffled,
    Playlist { id: String, start_position: Option<String>, shuffle: bool },
    Picked { list: BridgeTrackList, tracks: Vec<String> },
}

pub trait PlaybackCommands: Sync {
    fn transport(&self, command: TransportCommand);
    fn preview(&self, command: PreviewCommand) -> Result<(), BridgeError>;
    fn write_playback(
        &self,
        command: PlaybackWrite,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn play(
        &self,
        request: PlayRequest,
    ) -> impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + Send;

    fn play_pause(&self, state: &BridgePlaybackValueState) {
        if let Some(action) = PlayPause::for_state(state) {
            self.transport(match action {
                PlayPause::Pause => TransportCommand::Pause,
                PlayPause::Resume => TransportCommand::Resume,
            });
        }
    }

    fn answer_side_pause(
        &self,
        keep_pausing: bool,
        play: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send {
        async move {
            let write = if keep_pausing {
                Ok(())
            } else {
                self.write_playback(PlaybackWrite::SetPauseBetweenSides(false)).await
            };
            self.transport(if play {
                TransportCommand::Resume
            } else {
                TransportCommand::CancelSidePauseCountdown
            });
            write
        }
    }
}

impl PlaybackCommands for Library<AppHandle> {
    fn transport(&self, command: TransportCommand) {
        send_transport(&self.handle.playback(), command);
    }

    fn preview(&self, command: PreviewCommand) -> Result<(), BridgeError> {
        send_preview(&self.handle.playback(), command)
    }

    async fn write_playback(&self, command: PlaybackWrite) -> Result<(), BridgeError> {
        match command {
            PlaybackWrite::SetVolume(volume) => self.handle.playback().set_volume(volume).await,
            PlaybackWrite::SetRepeatMode(mode) => {
                self.handle.playback().set_repeat_mode(mode).await
            }
            PlaybackWrite::SetShuffle(shuffled) => {
                self.handle.playback().set_shuffle(shuffled).await
            }
            PlaybackWrite::SetLoudness(mode) => self.settings.clone().set_loudness(mode).await,
            PlaybackWrite::SetShowRemainingTime(enabled) => {
                self.settings.clone().set_show_remaining_time(enabled).await
            }
            PlaybackWrite::SetPauseBetweenSides(enabled) => {
                self.settings.clone().set_pause_between_sides(enabled).await
            }
            PlaybackWrite::SetSidePauseCountdown(countdown) => {
                self.settings.clone().set_side_pause_countdown(countdown).await
            }
            PlaybackWrite::DismissFailure => {
                self.handle.playback().dismiss_playback_failure().await
            }
        }
    }

    async fn play(&self, request: PlayRequest) -> Result<BridgePlayOutcome, BridgeError> {
        match request {
            PlayRequest::Release { id, start_track, shuffle } => {
                self.handle.playback().play_release(id, start_track, shuffle).await
            }
            PlayRequest::Releases(ids) => self.handle.playback().play_releases(ids).await,
            PlayRequest::LibraryShuffled => self.handle.playback().play_library_shuffled().await,
            PlayRequest::Playlist { id, start_position, shuffle } => {
                self.handle.playlists().play_playlist(id, start_position, shuffle).await
            }
            PlayRequest::Picked { list, tracks } => {
                self.handle.playback().play_picked_tracks(list, tracks).await
            }
        }
    }
}

impl MediaTransport for Arc<BridgePlayback> {
    fn media_transport(&self, command: TransportCommand) {
        send_transport(self, command);
    }

    fn media_preview(&self, command: PreviewCommand) -> Result<(), BridgeError> {
        send_preview(self, command)
    }
}

fn send_transport(playback: &BridgePlayback, command: TransportCommand) {
    match command {
        TransportCommand::Pause => playback.pause(),
        TransportCommand::Resume => playback.resume(),
        TransportCommand::NextTrack => playback.next_track(),
        TransportCommand::PreviousTrack => playback.previous_track(),
        TransportCommand::SeekByRatio(ratio) => playback.seek_by_ratio(ratio),
        TransportCommand::SetVolumeLive(volume) => playback.set_volume_live(volume),
        TransportCommand::SetMuted(muted) => playback.set_muted(muted),
        TransportCommand::CancelSidePauseCountdown => playback.cancel_side_pause_countdown(),
    }
}

fn send_preview(playback: &BridgePlayback, command: PreviewCommand) -> Result<(), BridgeError> {
    match command {
        PreviewCommand::Play(target) => return playback.preview_play(target),
        PreviewCommand::SetPaused(paused) => playback.preview_set_paused(paused),
        PreviewCommand::SeekByRatio(ratio) => playback.preview_seek_by_ratio(ratio),
        PreviewCommand::Stop => playback.preview_stop(),
    }
    Ok(())
}
