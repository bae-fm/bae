use bae_bridge_playback::{
    BridgeAudioOutputProblem, BridgeCastReceiver, BridgeLoadingTrack, BridgeNowPlayingDisplay,
    BridgeNowPlayingTrack, BridgePlaybackErrorReason, BridgePlaybackPauseReason,
    BridgePlaybackValueState, BridgePlaybackValues, BridgeQueueStatus, BridgeRepeatMode,
    BridgeSidePausePrompt,
};

pub struct CurrentTrack<'a> {
    pub id: &'a str,
    pub display: &'a BridgeNowPlayingDisplay,
}

pub trait NowPlaying {
    fn current_track(&self) -> Option<CurrentTrack<'_>>;
    fn is_playing(&self) -> bool;
    fn waits_for_audio(&self) -> bool;
}

impl NowPlaying for BridgePlaybackValueState {
    fn current_track(&self) -> Option<CurrentTrack<'_>> {
        let BridgeNowPlayingTrack { track, display } = match self {
            Self::Stopped => return None,
            Self::Loading {
                track: BridgeLoadingTrack::Unprepared { track_id, display }, ..
            } => {
                return Some(CurrentTrack { id: track_id, display });
            }
            Self::Loading { track: BridgeLoadingTrack::Prepared { track }, .. }
            | Self::Playing { track }
            | Self::Paused { track, .. } => track,
        };
        Some(CurrentTrack { id: &track.track_id, display })
    }

    fn is_playing(&self) -> bool {
        matches!(self, Self::Loading { .. } | Self::Playing { .. })
    }

    fn waits_for_audio(&self) -> bool {
        matches!(self, Self::Loading { waits_on_storage: true, .. })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackSettings {
    pub volume: f32,
    pub is_muted: bool,
    pub repeat_mode: BridgeRepeatMode,
}

pub enum PlayPause {
    Pause,
    Resume,
}

impl PlayPause {
    pub fn for_state(state: &BridgePlaybackValueState) -> Option<Self> {
        match state {
            BridgePlaybackValueState::Loading { .. } | BridgePlaybackValueState::Playing { .. } => {
                Some(Self::Pause)
            }
            BridgePlaybackValueState::Paused { .. } => Some(Self::Resume),
            BridgePlaybackValueState::Stopped => None,
        }
    }
}

#[derive(Default)]
pub struct PlaybackValueHandler {
    playback: Option<BridgePlaybackValues>,
    repeat_mode: Option<BridgeRepeatMode>,
    dismissed_pause: Option<String>,
}

impl PlaybackValueHandler {
    pub fn apply_playback(&mut self, values: BridgePlaybackValues) {
        self.playback = Some(values);
        if self.side_pause().map(|prompt| &prompt.id) != self.dismissed_pause.as_ref() {
            self.dismissed_pause = None;
        }
    }

    pub fn apply_queue_status(&mut self, status: &BridgeQueueStatus) {
        self.repeat_mode = Some(status.repeat_mode.clone());
    }

    pub fn settings(&self) -> Option<PlaybackSettings> {
        let values = self.playback.as_ref()?;
        Some(PlaybackSettings {
            volume: values.volume,
            is_muted: values.is_muted,
            repeat_mode: self.repeat_mode.clone()?,
        })
    }

    pub fn playback(&self) -> Option<&BridgePlaybackValues> {
        self.playback.as_ref()
    }

    pub fn presented_side_pause(&self) -> Option<&BridgeSidePausePrompt> {
        self.side_pause().filter(|prompt| self.dismissed_pause.as_ref() != Some(&prompt.id))
    }

    pub fn dismiss_side_pause(&mut self, id: &str) {
        if self.side_pause().is_some_and(|prompt| prompt.id == id) {
            self.dismissed_pause = Some(id.into());
        }
    }

    pub fn pair_again(&self) -> Option<&BridgeCastReceiver> {
        match self.playback.as_ref()?.failure.as_ref()? {
            BridgePlaybackErrorReason::AudioOutput {
                problem: BridgeAudioOutputProblem::AirPlayPairingLost { receiver },
            } => Some(receiver),
            _ => None,
        }
    }

    fn side_pause(&self) -> Option<&BridgeSidePausePrompt> {
        match &self.playback.as_ref()?.state {
            BridgePlaybackValueState::Paused {
                reason: BridgePlaybackPauseReason::SideEnded { prompt },
                ..
            } => Some(prompt),
            _ => None,
        }
    }
}
