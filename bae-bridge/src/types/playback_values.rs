use super::{
    BridgeCastReceiver, BridgeCountdown, BridgeCreditLine, BridgeImageRef, BridgeRepeatMode,
    BridgeTrackRating,
};

/// One local file range to audition, by sample bounds only: an import
/// candidate has no byte seek positions yet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePreviewTarget {
    /// The file's path as coven's bytes (`coven::path_bytes`), which the app
    /// sends back to play it.
    pub path: Vec<u8>,
    /// The file's name, as the preview shows what it plays. Playing a target
    /// reads only its path and samples.
    pub name: String,
    pub start_sample: u64,
    pub end_sample: Option<u64>,
}

impl BridgePreviewTarget {
    pub(crate) fn from_core(target: bae_track_audio::PreviewTarget) -> Self {
        let name = target.name();
        let (path, start_sample, end_sample) = target.into_sample_range();
        Self { path: coven::path_bytes(&path), name, start_sample, end_sample }
    }

    pub(crate) fn into_core(
        self,
    ) -> Result<bae_track_audio::PreviewTarget, crate::types::BridgeError> {
        Ok(bae_track_audio::PreviewTarget::sample_range(
            crate::from_app::path(self.path)?,
            self.start_sample,
            self.end_sample,
        ))
    }
}

/// The prepared track the playback row names, as the apps' playback screens
/// show it: the playback service's track joined with what the library shows
/// of it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeNowPlayingTrack {
    pub track: BridgePlayingTrack,
    pub display: BridgeNowPlayingDisplay,
}

/// What the apps' playback screens show of the track the playback row
/// names: the library's current display of it, or that the library no
/// longer holds it. Mirrors `bae_playback::NowPlayingDisplay`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeNowPlayingDisplay {
    Library {
        display: BridgeTrackDisplay,
        /// This person's rating of the track under the library's rating
        /// system for tracks.
        rating: BridgeTrackRating,
    },
    /// The library no longer holds the track: the person deleted it from the
    /// library, and playback has not yet moved to another track.
    Removed,
}

mirror_enum! {
    BridgeNowPlayingDisplay = bae_playback::NowPlayingDisplay,
    from_core: fn,
    variants: {
        Library { display: (BridgeTrackDisplay), rating: (BridgeTrackRating) },
        Removed,
    },
}

/// The playing track as the playback service knows it: which track, and the
/// duration its prepared audio plays for — `None` when its length is unknown.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePlayingTrack {
    pub track_id: String,
    pub duration_ms: Option<u64>,
}

/// A track as the now-playing bar, the queue, and the system media controls
/// show it, read from the library's current state.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTrackDisplay {
    pub title: String,
    pub artist_line: BridgeCreditLine,
    pub album_id: String,
    /// The release the track is on, which may be any of its album's releases.
    pub release_id: String,
    pub album_title: String,
    /// The track's own release's cover, versioned so the UI's art cache key
    /// changes with the cover bytes; `None` when that release has no cover.
    pub cover_image: Option<BridgeImageRef>,
}

mirror_struct! {
    BridgeNowPlayingTrack = bae_playback::NowPlayingTrack,
    from_core: fn,
    fields: { track: (BridgePlayingTrack), display: (BridgeNowPlayingDisplay) },
}

mirror_struct! {
    BridgePlayingTrack = bae_playback::PlayingTrack,
    from_core: fn,
    fields: { track_id, duration_ms },
}

mirror_struct! {
    BridgeTrackDisplay = bae_playback::TrackDisplay,
    from_core: pub(crate) fn,
    fields: {
        title,
        artist_line: (BridgeCreditLine),
        album_id,
        release_id,
        album_title,
        cover_image: (opt BridgeImageRef),
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSidePausePrompt {
    pub id: String,
    /// The heading of the side or disc that ended, which the title names
    /// ("Side A ended") and whose kind words the prompt's other lines (the
    /// next side, or the next disc).
    pub ended: crate::types::BridgeSideHeading,
    /// The countdown to the next side starting on its own, or `None` when the
    /// pause waits for Play.
    pub countdown: Option<BridgeCountdown>,
}

impl BridgeSidePausePrompt {
    pub(crate) fn from_core(prompt: bae_playback::PlaybackSidePausePrompt) -> Self {
        let bae_playback::PlaybackSidePausePrompt { id, ended, countdown } = prompt;
        let ended = crate::types::BridgeSideHeading::from_core(ended);
        Self {
            id,
            countdown: countdown.map(|bae_playback::PlaybackSideCountdown { resumes_at }| {
                BridgeCountdown { key: side_pause_countdown_key(&ended), until: resumes_at.into() }
            }),
            ended,
        }
    }
}

/// The prompt's title for the side or disc `ended`, which takes its heading
/// ("Side A", "Disc 2") as `heading`.
#[uniffi::export]
pub fn bridge_side_pause_title_key(ended: crate::types::BridgeSideHeading) -> String {
    match ended {
        crate::types::BridgeSideHeading::Sided { .. } => "core.playback.pause.side_ended.title",
        crate::types::BridgeSideHeading::Disc { .. } => "core.playback.pause.disc_ended.title",
    }
    .to_string()
}

/// The line counting down to the next side, which takes the whole seconds
/// left, rounded up, as `seconds`.
pub(crate) fn side_pause_countdown_key(ended: &crate::types::BridgeSideHeading) -> String {
    match ended {
        crate::types::BridgeSideHeading::Sided { .. } => "core.playback.pause.side_ended.countdown",
        crate::types::BridgeSideHeading::Disc { .. } => "core.playback.pause.disc_ended.countdown",
    }
    .to_string()
}

/// The prompt's checkbox that keeps pausing at boundaries like the one that
/// ended.
#[uniffi::export]
pub fn bridge_side_pause_keep_pausing_key(ended: crate::types::BridgeSideHeading) -> String {
    match ended {
        crate::types::BridgeSideHeading::Sided { .. } => {
            "core.playback.pause.side_ended.keep_pausing"
        }
        crate::types::BridgeSideHeading::Disc { .. } => {
            "core.playback.pause.disc_ended.keep_pausing"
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

/// Where the playing track is, as its seek bar draws it: the value its
/// track's key holds in the playback positions' `KeyedValueStream`, a new one
/// each time the output reports where it has played to. The native view
/// draws the latest one each display frame. Mirrors
/// `bae_playback::PlaybackPosition`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackPosition {
    /// Track-relative: negative while pregap audio plays.
    pub position_ms: i64,
    /// `None` when the track's length is unknown.
    pub duration_ms: Option<u64>,
    /// The seek bar's fill; zero throughout when the length is unknown.
    pub progress: f64,
    /// How many seeks by the seek bar playback has taken of this track: a bar
    /// that holds the position its drop named shows the stream's position
    /// again once this is more than it was at the drop.
    pub seeks: u64,
}

/// The parts of the playing track whose bytes this device holds, as its
/// seek bar draws them under the played part: the value its track's key
/// holds in the track buffered `KeyedValueStream`. Sorted and none touching;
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

/// Where the preview is in its clip, and which clip that is.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePreviewPosition {
    pub target: BridgePreviewTarget,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub progress: f64,
    /// How many seeks by the seek bar the preview player has taken of this
    /// clip: a bar that holds the position its drop named shows the stream's
    /// position again once this is more than it was at the drop.
    pub seeks: u64,
}

/// What the operating-system media surface shows. Mirrors
/// `bae_playback::MediaControlPlayback`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeMediaControlPlayback {
    /// The library playback, whose state is [`BridgePlaybackValues::state`].
    Library,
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

/// What playback is doing, apart from where it is in what it plays; sent
/// only when it changes. Mirrors `bae_playback::NowPlayingValues`, with
/// the media controls' presentation resolved from it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePlaybackValues {
    pub state: BridgePlaybackValueState,
    pub volume: f32,
    pub is_muted: bool,
    pub repeat_mode: BridgeRepeatMode,
    pub remote: BridgeRemotePlayback,
    pub preview: BridgePreviewState,
    pub media_control: BridgeMediaControlPlayback,
    /// Why playback last failed, which the failure notice shows; `None` once
    /// playback plays again or the person dismisses the notice
    /// (`dismiss_playback_failure`).
    pub failure: Option<super::BridgePlaybackErrorReason>,
}

/// Where playback is, for a surface that moves the position on itself: the
/// operating system's media controls and Media3. Sent only as playback
/// leaves the line it holds. Mirrors `bae_playback::PlaybackTimeline`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePlaybackTimeline {
    /// The library track's line, at or after the track's start.
    pub library: Option<BridgeTimelinePoint>,
    pub preview: Option<BridgePreviewTimelinePoint>,
}

/// One track's line: where it was when told, and whether it moves on at the
/// play rate. Mirrors `bae_playback::TimelinePoint`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTimelinePoint {
    pub track_id: String,
    pub position_ms: u64,
    /// `None` when the track's length is unknown.
    pub duration_ms: Option<u64>,
    pub moving: bool,
    /// Playback started this line because it applied a seek, so the
    /// position is the seek's target.
    pub started_at_seek: bool,
}

/// The preview clip's line. Mirrors
/// `bae_playback::PreviewTimelinePoint`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePreviewTimelinePoint {
    pub target: BridgePreviewTarget,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub moving: bool,
}

#[derive(Debug, Clone, uniffi::Enum)]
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

mirror_enum! {
    BridgePlaybackValueState = bae_playback::PlaybackState<
        bae_playback::NowPlayingTrack,
        bae_playback::NowPlayingTrack<String>,
    >,
    from_core: fn,
    variants: {
        Stopped,
        Loading { track: (BridgeLoadingTrack), waits_on_storage },
        Playing { track: (BridgeNowPlayingTrack) },
        Paused { track: (BridgeNowPlayingTrack), reason: (BridgePlaybackPauseReason) },
    },
}

/// The track a load is for: its id and what the library shows of it until
/// core has prepared it, then the prepared track, which carries the id.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeLoadingTrack {
    Unprepared { track_id: String, display: BridgeNowPlayingDisplay },
    Prepared { track: BridgeNowPlayingTrack },
}

impl BridgeLoadingTrack {
    fn from_core(
        track: bae_playback::LoadingTrack<
            bae_playback::NowPlayingTrack,
            bae_playback::NowPlayingTrack<String>,
        >,
    ) -> Self {
        match track {
            bae_playback::LoadingTrack::Unprepared(bae_playback::NowPlayingTrack {
                track: track_id,
                display,
            }) => {
                Self::Unprepared { track_id, display: BridgeNowPlayingDisplay::from_core(display) }
            }
            bae_playback::LoadingTrack::Prepared(track) => {
                Self::Prepared { track: BridgeNowPlayingTrack::from_core(track) }
            }
        }
    }
}

#[cfg(desktop)]
impl BridgePreviewPosition {
    /// The preview's position.
    pub(crate) fn from_core(position: bae_playback::PreviewPosition) -> Self {
        let bae_playback::PreviewPosition { target, duration_ms, position_ms, progress, seeks } =
            position;
        Self {
            target: BridgePreviewTarget::from_core(target),
            duration_ms,
            position_ms,
            progress,
            seeks,
        }
    }
}

mirror_struct! {
    BridgeTimelinePoint = bae_playback::TimelinePoint,
    from_core: fn,
    fields: { track_id, position_ms, duration_ms, moving, started_at_seek },
}

mirror_struct! {
    BridgePreviewTimelinePoint = bae_playback::PreviewTimelinePoint,
    from_core: fn,
    fields: { target: (BridgePreviewTarget), position_ms, duration_ms, moving },
}

mirror_struct! {
    BridgePlaybackTimeline = bae_playback::PlaybackTimeline,
    from_core: pub(crate) fn,
    fields: {
        library: (opt BridgeTimelinePoint),
        preview: (opt BridgePreviewTimelinePoint),
    },
}

impl BridgeTrackPosition {
    /// The track's position, without the track it names, which is the key
    /// the stream holds it under.
    pub(crate) fn from_core(position: bae_playback::PlaybackPosition) -> Self {
        let bae_playback::PlaybackPosition {
            track_id: _,
            position_ms,
            duration_ms,
            progress,
            seeks,
        } = position;
        Self { position_ms, duration_ms, progress, seeks }
    }
}

mirror_enum! {
    BridgePreviewState = bae_playback::PreviewState,
    from_core: fn,
    variants: {
        Idle,
        Playing { target: (BridgePreviewTarget), duration_ms },
        Paused { target: (BridgePreviewTarget), duration_ms },
    },
}

impl BridgePlaybackValues {
    pub(crate) fn from_core(value: bae_playback::NowPlayingValues) -> Self {
        let bae_playback::NowPlayingValues { playback, repeat_mode, failure } = value;
        let media_control = BridgeMediaControlPlayback::from_core(playback.media_control());
        Self {
            state: BridgePlaybackValueState::from_core(playback.state),
            volume: playback.volume,
            is_muted: playback.is_muted,
            repeat_mode: BridgeRepeatMode::from_core(repeat_mode),
            remote: BridgeRemotePlayback::from_core(playback.remote),
            preview: BridgePreviewState::from_core(playback.preview),
            media_control,
            failure: failure.map(super::BridgePlaybackErrorReason::from_core),
        }
    }
}

mirror_enum! {
    BridgeMediaControlPlayback = bae_playback::MediaControlPlayback,
    from_core: fn,
    variants: {
        Library,
        Preview {
            target: (BridgePreviewTarget),
            duration_ms,
            is_playing,
        },
    },
}
