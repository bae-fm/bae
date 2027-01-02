//! The player, preview and media controls' live reads.

pub mod cast;
pub mod queue;
pub mod timeline;
pub mod upcoming;

use crate::types::{
    BridgeLoadingTrack, BridgeMediaControlPlayback, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePlaybackErrorReason, BridgePlaybackPauseReason, BridgePlaybackValueState,
    BridgePlayingTrack, BridgePreviewState, BridgeRemotePlayback,
};
use bae_bridge_shared::reads::work_rows::ListedTrackRow;
use bae_playback::tables::failure::PlaybackFailure;
use bae_playback::tables::now::{PlaybackRemote, PlaybackTransport};
use bae_playback::{LoadingTrack, PlaybackState, PlayingTrack, PreviewState};
use bae_store::{DbError, Store};

// The player shows the library's current display for the track playback names.
coven::read!(
    PlaybackValues { volume: f32, is_muted: bool }
    record Option<BridgePlaybackValues> {
        state: crate::types::BridgePlaybackValueState =
            crate::reads::state(playing, shown)?,
        volume,
        is_muted,
        remote: crate::types::BridgeRemotePlayback = crate::reads::remote(remote)?,
        failure: Option<crate::types::BridgePlaybackErrorReason> =
            crate::reads::failure(failure)?,
    },
    r#"
    SELECT playing.*, shown.*, level.volume, level.is_muted, remote.*, failure.*
    FROM @bae_playback::tables::now::PlaybackTransport AS playing
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS shown
           ON shown.listed_track_id = playing.track_id
    JOIN @bae_playback::tables::level::VolumeAndMute AS level ON 1
    JOIN @bae_playback::tables::now::PlaybackRemote AS remote ON 1
    LEFT JOIN @bae_playback::tables::failure::PlaybackFailure AS failure ON 1
"#
);

// The preview clip while the preview player holds one.
coven::fragment!(
    ShownPreview,
    r#"
    SELECT clip.*
    FROM @bae_playback::tables::now::PreviewedWindow AS clip
"#
);

coven::read!(
    MediaControl,
    r#"
    SELECT playing.*, shown.*, preview.*
    FROM @bae_playback::tables::now::PlaybackTransport AS playing
    LEFT JOIN @bae_bridge_shared::reads::work_rows::ListedTrackRow AS shown
           ON shown.listed_track_id = playing.track_id
    LEFT JOIN @crate::reads::ShownPreview AS preview ON 1
"#
);

coven::read!(
    Preview,
    r#"
    SELECT preview.*
    FROM @crate::reads::ShownPreview AS preview
"#
);

fn state(
    playing: PlaybackTransport,
    shown: Option<ListedTrackRow>,
) -> Result<BridgePlaybackValueState, DbError> {
    let state = playing.state()?;
    let display = match shown {
        Some(track) => BridgeNowPlayingDisplay::Library { track: track.record()? },
        None => BridgeNowPlayingDisplay::Removed,
    };
    let prepared = |track: PlayingTrack, display| BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: track.track_id, duration_ms: track.duration_ms },
        display,
    };
    Ok(match state {
        PlaybackState::Stopped => BridgePlaybackValueState::Stopped,
        PlaybackState::Playing { track } => {
            BridgePlaybackValueState::Playing { track: prepared(track, display) }
        }
        PlaybackState::Paused { track, reason } => BridgePlaybackValueState::Paused {
            track: prepared(track, display),
            reason: BridgePlaybackPauseReason::from_core(reason),
        },
        PlaybackState::Loading { track, waits_on_storage } => BridgePlaybackValueState::Loading {
            track: match track {
                LoadingTrack::Unprepared(track_id) => {
                    BridgeLoadingTrack::Unprepared { track_id, display }
                }
                LoadingTrack::Prepared(track) => {
                    BridgeLoadingTrack::Prepared { track: prepared(track, display) }
                }
            },
            waits_on_storage,
        },
    })
}

fn remote(value: PlaybackRemote) -> Result<BridgeRemotePlayback, DbError> {
    Ok(BridgeRemotePlayback::from_core(value.remote()?))
}

fn failure(value: Option<PlaybackFailure>) -> Result<Option<BridgePlaybackErrorReason>, DbError> {
    Ok(value.map(PlaybackFailure::reason).transpose()?.map(BridgePlaybackErrorReason::from_core))
}

pub(crate) fn subscribe_playback_values(
    store: &Store,
) -> coven::LiveQuery<BridgePlaybackValues, DbError> {
    store.subscribe(PlaybackValuesParams {}).process(|rows| {
        Ok(PlaybackValuesRow::records(rows)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?)
    })
}

pub(crate) fn subscribe_media_control(
    store: &Store,
) -> coven::LiveQuery<BridgeMediaControlPlayback, DbError> {
    store.subscribe_row(MediaControlParams {}).process(|row| {
        let preview =
            row.preview.map_or(Ok(PreviewState::Idle), |preview| preview.clip.into_state())?;
        let is_playing = matches!(preview, PreviewState::Playing { .. });
        Ok(match preview {
            PreviewState::Idle => {
                BridgeMediaControlPlayback::Library { state: state(row.playing, row.shown)? }
            }
            PreviewState::Playing { target, duration_ms }
            | PreviewState::Paused { target, duration_ms } => BridgeMediaControlPlayback::Preview {
                target: bae_bridge_shared::BridgePreviewTarget::from_core(target),
                duration_ms,
                is_playing,
            },
        })
    })
}

pub(crate) fn subscribe_preview(store: &Store) -> coven::LiveQuery<BridgePreviewState, DbError> {
    store.subscribe_optional(PreviewParams {}).process(|row| {
        let preview = row.map_or(Ok(PreviewState::Idle), |row| row.preview.clip.into_state())?;
        Ok(BridgePreviewState::from_core(preview))
    })
}

#[cfg(test)]
mod tests;
