use super::{BridgeCastReceiver, BridgeCountdown, BridgeListedTrack};
use bae_bridge_shared::BridgePreviewTarget;

/// The prepared track the playback row names, as the apps' playback screens
/// show it: the playback service's track joined with what the library shows
/// of it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeNowPlayingTrack {
    pub track: BridgePlayingTrack,
    pub display: BridgeNowPlayingDisplay,
}

/// What the apps' playback screens show of the track the playback row
/// names: the track as the library lists it now, or that the library no
/// longer holds it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeNowPlayingDisplay {
    Library {
        track: BridgeListedTrack,
    },
    /// The library no longer holds the track: the person deleted it from the
    /// library, and playback has not yet moved to another track.
    Removed,
}

/// The playing track as the playback service knows it: which track, and the
/// duration its prepared audio plays for — `None` when its length is unknown.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePlayingTrack {
    pub track_id: String,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSidePausePrompt {
    pub id: String,
    /// The heading of the side or disc that ended, which the title names
    /// ("Side A ended") and whose kind words the prompt's other lines (the
    /// next side, or the next disc).
    pub ended: bae_bridge_shared::BridgeSideHeading,
    /// The countdown to the next side starting on its own, or `None` when the
    /// pause waits for Play.
    pub countdown: Option<BridgeCountdown>,
}

impl BridgeSidePausePrompt {
    pub(crate) fn from_core(prompt: bae_playback::PlaybackSidePausePrompt) -> Self {
        let bae_playback::PlaybackSidePausePrompt { id, ended, countdown } = prompt;
        let ended = bae_bridge_shared::BridgeSideHeading::from_core(ended);
        Self {
            id,
            countdown: countdown.map(|bae_playback::PlaybackSideCountdown { resumes_at }| {
                BridgeCountdown { key: side_pause_countdown_key(&ended), until: resumes_at.into() }
            }),
            ended,
        }
    }
}

/// The line counting down to the next side, which takes the whole seconds
/// left, rounded up, as `seconds`.
pub(crate) fn side_pause_countdown_key(ended: &bae_bridge_shared::BridgeSideHeading) -> String {
    match ended {
        bae_bridge_shared::BridgeSideHeading::Sided { .. } => {
            "core.playback.pause.side_ended.countdown"
        }
        bae_bridge_shared::BridgeSideHeading::Disc { .. } => {
            "core.playback.pause.disc_ended.countdown"
        }
    }
    .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaybackPauseReason {
    Manual,
    SideEnded { prompt: BridgeSidePausePrompt },
}

mirror_enum! {
    BridgePlaybackPauseReason = bae_playback::PlaybackPauseReason,
    from_core: pub(crate) fn,
    variants: {
        Manual,
        SideEnded(prompt: (BridgeSidePausePrompt)),
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePreviewState {
    Idle,
    Playing { target: BridgePreviewTarget, duration_ms: u64 },
    Paused { target: BridgePreviewTarget, duration_ms: u64 },
}

/// The parts of the playing track whose bytes this device holds, as its
/// seek bar draws them under the played part: the value its track's key
/// holds in the track buffered `FastValueStream`. Sorted and none touching;
/// none while none are here, one span from 0 to 1 once all are. Mirrors
/// `bae_playback::TrackBuffered`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackBuffered {
    pub ranges: Vec<BridgeTrackSpan>,
}

/// A stretch of a track, as fractions of its length: the unit of
/// [`BridgeTrackBuffered::ranges`]. Mirrors
/// `bae_playback::TrackSpan`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeTrackSpan {
    pub start: f64,
    pub end: f64,
}

mirror_struct! {
    BridgeTrackSpan = bae_playback::TrackSpan,
    from_core: pub(crate) fn,
    fields: { start, end },
}

/// What the operating-system media surface shows.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeMediaControlPlayback {
    /// The library playback, in the state the playing track is in.
    Library {
        state: BridgePlaybackValueState,
    },
    Preview {
        target: BridgePreviewTarget,
        duration_ms: u64,
        is_playing: bool,
    },
}

/// Where playback is going, for the cast surfaces: this device's own output,
/// a remote renderer, or back here after the link to a renderer was lost,
/// with why (untranslated, for a details disclosure). The UI words the ended
/// line itself (`core.cast.ended`, with the device's name). Mirrors
/// `bae_playback::RemotePlayback`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRemotePlayback {
    Local,
    On { device: BridgeCastReceiver },
    Ended { device: BridgeCastReceiver, detail: String },
}

mirror_enum! {
    BridgeRemotePlayback = bae_playback::RemotePlayback,
    from_core: pub(crate) fn,
    variants: {
        Local,
        On(device: (BridgeCastReceiver)),
        Ended { device: (BridgeCastReceiver), detail },
    },
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgePlaybackValueState {
    Stopped,
    /// `waits_on_storage` is true while one of the loading track's reads
    /// fetches from storage, so the person waits on a download.
    Loading {
        track: BridgeLoadingTrack,
        waits_on_storage: bool,
    },
    Playing {
        track: BridgeNowPlayingTrack,
    },
    Paused {
        track: BridgeNowPlayingTrack,
        reason: BridgePlaybackPauseReason,
    },
}

/// The track a load is for: its id and what the library shows of it until
/// core has prepared it, then the prepared track, which carries the id.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeLoadingTrack {
    Unprepared { track_id: String, display: BridgeNowPlayingDisplay },
    Prepared { track: BridgeNowPlayingTrack },
}

mirror_enum! {
    BridgePreviewState = bae_playback::PreviewState,
    from_core: pub(crate) fn,
    variants: {
        Idle,
        Playing { target: (BridgePreviewTarget), duration_ms },
        Paused { target: (BridgePreviewTarget), duration_ms },
    },
}

/// What an add to Up Next or to a playlist names its tracks by: what a drag
/// carries, or what the album grid's menu acts on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackChoice {
    /// Albums picked in the album grid, in no order.
    Albums { album_ids: Vec<String> },
    /// Tracks picked in `list`, in no order.
    Picked { list: bae_bridge_shared::BridgeTrackList, track_ids: Vec<String> },
    /// One track.
    Track { track_id: String },
}
