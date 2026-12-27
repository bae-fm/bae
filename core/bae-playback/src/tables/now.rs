//! Facts of the device's `playback_now` row and the writer that puts it.

use super::failure;
#[cfg(any(test, feature = "test-utils"))]
use super::failure::PlaybackFailure;
use super::level;
use super::preview_target::preview_target_values;
use super::*;
use crate::progress::PlaybackValues;
use crate::renderer::picker::kind_column;
use crate::renderer::{CastReceiver, RendererKind};
#[cfg(any(test, feature = "test-utils"))]
use crate::NowPlayingValues;
use crate::{
    LoadingTrack, PlaybackChange, PlaybackPauseReason, PlaybackSideCountdown,
    PlaybackSidePausePrompt, PlaybackState, PlayingTrack, PreviewState, RemotePlayback,
};
use bae_track_audio::PreviewTarget;
use bae_types::mediums::SideHeading;
use bae_util::timestamp::StoredTimestamp as _;
use rusqlite::types::Value;

/// Follow the changes that playback has stored.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_now_playing(
    store: &Store,
) -> coven::LiveQuery<NowPlayingValues, bae_store::DbError> {
    store.subscribe_row(PlayingNowParams {}).process(now_playing_of)
}

/// What playback is doing now, as `subscribe_now_playing` reads it.
#[cfg(any(test, feature = "test-utils"))]
pub async fn now_playing(store: &Store) -> Result<NowPlayingValues, DbError> {
    now_playing_of(store.read_row(PlayingNowParams {}).await?)
}

// The volume and mute playback uses now.
coven::fragment!(
    LevelInUse complete { volume: f32, is_muted: bool },
    r#"
    SELECT now.volume, now.is_muted
    FROM playback_now AS now
"#
);

coven::fragment!(
    Casting complete {
        cast_receiver_id: sql,
        cast_receiver_name: sql,
        cast_receiver_kind: sql,
        cast_receiver_address: sql,
        cast_receiver_takes_volume: sql,
        cast_receiver_model: sql
    },
    r#"
    SELECT now.cast_receiver_id, now.cast_receiver_name, now.cast_receiver_kind,
           now.cast_receiver_model, now.cast_receiver_address, now.cast_receiver_takes_volume
    FROM playback_now AS now
    WHERE now.remote = 'on'
"#
);

/// The receiver a picker row names, from its columns: every one but the model
/// is present, as playback puts a row that casts.
pub fn picker_receiver(
    id: Option<String>,
    name: Option<String>,
    kind: Option<RendererKind>,
    model: Option<String>,
    address: Option<String>,
    takes_volume: Option<bool>,
) -> Result<CastReceiver, DbError> {
    StoredReceiver { id, name, kind, model, address, takes_volume }.read(&CAST_RECEIVER)
}

coven::fragment!(
    PreviewedWindow complete {
        previewed_state: String,
        previewed_path: Option<Vec<u8>>,
        previewed_start_sample: Option<u64>,
        previewed_end_sample: Option<u64>,
        previewed_duration_ms: Option<u64>
    },
    r#"
    SELECT now.preview AS previewed_state, now.preview_path AS previewed_path,
           now.preview_start_sample AS previewed_start_sample,
           now.preview_end_sample AS previewed_end_sample,
           now.preview_duration_ms AS previewed_duration_ms
    FROM playback_now AS now
    WHERE now.preview <> 'idle'
"#
);

impl PreviewedWindow {
    /// What the preview player holds, playing or paused: the stretch of a file
    /// and how long it plays. A row that previews holds its path, its start
    /// and its duration.
    pub fn into_state(self) -> Result<PreviewState, DbError> {
        let duration_ms = required(self.previewed_duration_ms, "playback_now.preview_duration_ms")?;
        let state = self.previewed_state.clone();
        let target = self.target()?;
        Ok(match state.as_str() {
            "playing" => PreviewState::Playing { target, duration_ms },
            "paused" => PreviewState::Paused { target, duration_ms },
            other => return Err(unknown("playback_now.preview", other)),
        })
    }

    /// The stretch of a file the preview player holds, playing or paused.
    /// A row that previews holds its path and its start.
    pub fn target(self) -> Result<PreviewTarget, DbError> {
        read_preview_target(
            required(self.previewed_path, "playback_now.preview_path")?,
            required(self.previewed_start_sample, "playback_now.preview_start_sample")?,
            self.previewed_end_sample,
        )
    }
}

/// The `playback_now` table, whose one row [`PlaybackNowRow`] puts.
const TABLE: &str = "playback_now";

/// The writer of the `playback_now` row, and with it of the failure's row
/// (`failure.sql`) and the kept level's (`level.sql`).
pub struct PlaybackNowRow {
    store: Store,
    /// What the row says, as this writer last put it.
    values: PlaybackValues,
}

impl PlaybackNowRow {
    /// The writer over `store`, which puts the row playback starts with:
    /// stopped, on this device's output, previewing nothing, at the kept
    /// volume and mute.
    pub async fn new(store: Store) -> Result<Self, DbError> {
        let (volume, is_muted) = level::playback_level(&store).await?;
        let values = PlaybackValues { volume: volume.get(), is_muted, ..PlaybackValues::initial() };
        let row = now_row(&values)?;
        store
            .change_host_tables(move |rows| {
                rows.put(TABLE, row);
            })
            .await?;
        Ok(Self { store, values })
    }

    /// What the row says.
    pub(crate) fn values(&self) -> &PlaybackValues {
        &self.values
    }

    /// Put `change`: a value into the row, which a state that plays does in
    /// the edit that deletes the last failure, or a failure over the one
    /// before it. A change that fails to be put leaves the values as they
    /// were.
    pub async fn apply(&mut self, change: &PlaybackChange) -> Result<(), DbError> {
        let mut next = self.values.clone();
        match change {
            PlaybackChange::State(state) => next.state = state.clone(),
            PlaybackChange::Volume(volume) => next.volume = *volume,
            PlaybackChange::Muted(is_muted) => next.is_muted = *is_muted,
            PlaybackChange::Remote(remote) => next.remote = remote.clone(),
            PlaybackChange::Preview(preview) => next.preview = preview.clone(),
            PlaybackChange::Failed(reason) => {
                return failure::put_failure(&self.store, reason).await;
            }
        }
        let plays = matches!(change, PlaybackChange::State(PlaybackState::Playing { .. }));
        let row = now_row(&next)?;
        self.store
            .change_host_tables(move |rows| {
                rows.put(TABLE, row);
                if plays {
                    failure::delete_failure_row(rows);
                }
            })
            .await?;
        self.values = next;
        Ok(())
    }

    /// Keep the row's volume and mute for the next start.
    pub(crate) async fn keep_level(&self) -> Result<(), DbError> {
        level::keep_level(&self.store, self.values.volume, self.values.is_muted).await
    }
}

/// The row that says `values`, in the order the table declares its columns.
fn now_row(values: &PlaybackValues) -> Result<Vec<Value>, DbError> {
    let state = StateColumns::of(&values.state);
    let (remote, device, end_detail) = match &values.remote {
        RemotePlayback::Local => ("local", None, None),
        RemotePlayback::On(device) => ("on", Some(device), None),
        RemotePlayback::Ended { device, detail } => ("ended", Some(device), Some(detail.clone())),
    };
    let device = ReceiverValues::of(device);
    let (preview, clip) = match &values.preview {
        PreviewState::Idle => ("idle", None),
        PreviewState::Playing { target, duration_ms } => ("playing", Some((target, duration_ms))),
        PreviewState::Paused { target, duration_ms } => ("paused", Some((target, duration_ms))),
    };
    let clip = clip.map(|(target, duration_ms)| {
        let (path, start_sample, end_sample) = preview_target_values(target);
        (path, start_sample, end_sample, *duration_ms)
    });
    let mut row = vec![
        SINGLETON,
        state.state.to_owned().into(),
        state.track_id.map(str::to_owned).into(),
        state.prepared.into(),
        state.waits_on_storage.into(),
        integer_or_null(state.duration_ms, "duration_ms")?,
        state.pause_reason.map(str::to_owned).into(),
        state.side_boundary_id.map(str::to_owned).into(),
        state.ended_side_kind.map(str::to_owned).into(),
        state.ended_side.into(),
        state.side_resumes_at.into(),
        f64::from(values.volume).into(),
        values.is_muted.into(),
        remote.to_owned().into(),
    ];
    row.extend(device.into_columns());
    row.extend([
        end_detail.into(),
        preview.to_owned().into(),
        clip.as_ref().map(|clip| clip.0.clone()).into(),
        integer_or_null(clip.as_ref().map(|clip| clip.1), "preview_start_sample")?,
        integer_or_null(clip.as_ref().and_then(|clip| clip.2), "preview_end_sample")?,
        integer_or_null(clip.as_ref().map(|clip| clip.3), "preview_duration_ms")?,
    ]);
    Ok(row)
}

/// A state as the row's state columns hold it.
struct StateColumns<'a> {
    state: &'static str,
    track_id: Option<&'a str>,
    prepared: Option<bool>,
    waits_on_storage: Option<bool>,
    duration_ms: Option<u64>,
    pause_reason: Option<&'static str>,
    side_boundary_id: Option<&'a str>,
    ended_side_kind: Option<&'static str>,
    ended_side: Option<String>,
    side_resumes_at: Option<i64>,
}

impl<'a> StateColumns<'a> {
    fn of(state: &'a PlaybackState) -> Self {
        let mut columns = Self {
            state: "stopped",
            track_id: None,
            prepared: None,
            waits_on_storage: None,
            duration_ms: None,
            pause_reason: None,
            side_boundary_id: None,
            ended_side_kind: None,
            ended_side: None,
            side_resumes_at: None,
        };
        let prepared_track = |columns: &mut Self, track: &'a PlayingTrack| {
            columns.track_id = Some(&track.track_id);
            columns.duration_ms = track.duration_ms;
        };
        match state {
            PlaybackState::Stopped => {}
            PlaybackState::Loading { track, waits_on_storage } => {
                columns.state = "loading";
                columns.waits_on_storage = Some(*waits_on_storage);
                match track {
                    LoadingTrack::Unprepared(track_id) => {
                        columns.track_id = Some(track_id);
                        columns.prepared = Some(false);
                    }
                    LoadingTrack::Prepared(track) => {
                        prepared_track(&mut columns, track);
                        columns.prepared = Some(true);
                    }
                }
            }
            PlaybackState::Playing { track } => {
                columns.state = "playing";
                prepared_track(&mut columns, track);
            }
            PlaybackState::Paused { track, reason } => {
                columns.state = "paused";
                prepared_track(&mut columns, track);
                match reason {
                    PlaybackPauseReason::Manual => columns.pause_reason = Some("manual"),
                    PlaybackPauseReason::SideEnded(prompt) => {
                        columns.pause_reason = Some("side_ended");
                        columns.side_boundary_id = Some(&prompt.id);
                        let (kind, ended) = match &prompt.ended {
                            SideHeading::Sided { side_letter } => ("sided", side_letter.clone()),
                            SideHeading::Disc { disc } => ("disc", disc.to_string()),
                        };
                        columns.ended_side_kind = Some(kind);
                        columns.ended_side = Some(ended);
                        columns.side_resumes_at = prompt
                            .countdown
                            .as_ref()
                            .map(|countdown| countdown.resumes_at.unix_timestamp_millis());
                    }
                }
            }
        }
        columns
    }
}

/// A receiver's values in the order a row's receiver columns hold them (id,
/// name, kind, model, address, whether it takes a volume), all NULL for none.
pub(super) struct ReceiverValues<'a> {
    id: Option<&'a str>,
    name: Option<&'a str>,
    kind: Option<&'static str>,
    model: Option<&'a str>,
    address: Option<&'a str>,
    takes_volume: Option<bool>,
}

impl<'a> ReceiverValues<'a> {
    pub(super) fn of(receiver: Option<&'a CastReceiver>) -> Self {
        ReceiverValues {
            id: receiver.map(|receiver| receiver.id.as_str()),
            name: receiver.map(|receiver| receiver.name.as_str()),
            kind: receiver.map(|receiver| kind_column(receiver.kind)),
            model: receiver.and_then(|receiver| receiver.model.as_deref()),
            address: receiver.map(|receiver| receiver.address.as_str()),
            takes_volume: receiver.map(|receiver| receiver.takes_volume),
        }
    }

    /// The six values, in that order, as a host table's row takes them.
    pub(super) fn into_columns(self) -> [Value; 6] {
        let text = |value: Option<&str>| Value::from(value.map(str::to_owned));
        [
            text(self.id),
            text(self.name),
            text(self.kind),
            text(self.model),
            text(self.address),
            self.takes_volume.into(),
        ]
    }
}

/// The columns a row names a receiver in: the one playback is on, or the one
/// a failure names.
pub(super) struct ReceiverColumns {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) kind: &'static str,
    pub(super) address: &'static str,
    pub(super) takes_volume: &'static str,
}

/// The receiver playback is on, or lost the link to.
const CAST_RECEIVER: ReceiverColumns = ReceiverColumns {
    id: "playback_now.cast_receiver_id",
    name: "playback_now.cast_receiver_name",
    kind: "playback_now.cast_receiver_kind",
    address: "playback_now.cast_receiver_address",
    takes_volume: "playback_now.cast_receiver_takes_volume",
};

/// A value the table's CHECKs rule out of `column`: the row is one nothing
/// here put.
pub(super) fn unknown(column: &str, value: &str) -> DbError {
    DbError::unreadable(column, value)
}

/// `value`, which the table's CHECKs say the row holds in `column`.
pub(super) fn required<T>(value: Option<T>, column: &str) -> Result<T, DbError> {
    value.ok_or_else(|| DbError::unreadable(column, None::<String>))
}

/// A receiver as the columns that name one hold it.
pub(super) struct StoredReceiver {
    pub(super) id: Option<String>,
    pub(super) name: Option<String>,
    pub(super) kind: Option<RendererKind>,
    pub(super) model: Option<String>,
    pub(super) address: Option<String>,
    pub(super) takes_volume: Option<bool>,
}

impl StoredReceiver {
    /// The receiver these values name, from the row's `columns`; every one
    /// but the model is present.
    pub(super) fn read(self, columns: &ReceiverColumns) -> Result<CastReceiver, DbError> {
        Ok(CastReceiver {
            id: required(self.id, columns.id)?,
            name: required(self.name, columns.name)?,
            kind: required(self.kind, columns.kind)?,
            model: self.model,
            address: required(self.address, columns.address)?,
            takes_volume: required(self.takes_volume, columns.takes_volume)?,
        })
    }
}

// Which track playback names and its phase, including a pause at a side or disc.
coven::fragment!(
    PlaybackTransport complete {
        prepared: Option<bool>,
        waits_on_storage: Option<bool>,
        duration_ms: Option<u64>,
        side_resumes_at: Option<i64>,
    },
    r#"
    SELECT now.state, now.track_id, now.prepared, now.waits_on_storage,
           now.duration_ms, now.pause_reason, now.side_boundary_id,
           now.ended_side_kind, now.ended_side, now.side_resumes_at
    FROM playback_now AS now
"#
);

/// What playback does with the track it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurrentTrackState {
    /// Playback prepares the track or waits on its audio.
    Loading,
    Playing,
    Paused,
}

impl rusqlite::types::FromSql for CurrentTrackState {
    /// The state a `playback_now.state` column holds while it names a track.
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "loading" => Ok(Self::Loading),
            "playing" => Ok(Self::Playing),
            "paused" => Ok(Self::Paused),
            other => Err(rusqlite::types::FromSqlError::Other(
                format!("playback state {other} names no current track").into(),
            )),
        }
    }
}

// The track playback names, while it names one, and whether it loads, plays or
// is paused.
coven::fragment!(
    CurrentTrack complete { current_track_id: String, current_state: CurrentTrackState },
    r#"
    SELECT now.track_id AS current_track_id, now.state AS current_state
    FROM playback_now AS now
    WHERE now.track_id IS NOT NULL
"#
);

// The receiver playback is on or lost its link to, if any.
coven::fragment!(
    PlaybackRemote complete {
        cast_receiver_kind: Option<crate::renderer::RendererKind>,
        cast_receiver_takes_volume: Option<bool>,
    },
    r#"
    SELECT now.remote, now.cast_receiver_id, now.cast_receiver_name,
           now.cast_receiver_kind, now.cast_receiver_model, now.cast_receiver_address,
           now.cast_receiver_takes_volume, now.remote_end_detail
    FROM playback_now AS now
"#
);

#[cfg(test)]
coven::read!(
    CurrentTrackNow,
    r#"
    SELECT current.*
    FROM @crate::tables::now::CurrentTrack AS current
"#
);

#[cfg(test)]
coven::read!(
    PreviewNow,
    r#"
    SELECT previewed.*
    FROM @crate::tables::now::PreviewedWindow AS previewed
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    PlayingNow,
    r#"
    SELECT playing.*, remote.*, failure.*, level.*
    FROM @crate::tables::now::PlaybackTransport AS playing
    JOIN @crate::tables::now::PlaybackRemote AS remote ON 1
    LEFT JOIN @crate::tables::failure::PlaybackFailure AS failure ON 1
    JOIN @crate::tables::now::LevelInUse AS level ON 1
"#
);

impl PlaybackTransport {
    /// The row's track state, apart from the track's display.
    pub fn state(&self) -> Result<PlaybackState, DbError> {
        if self.state == "stopped" {
            return Ok(PlaybackState::Stopped);
        }
        let track_id = required(self.track_id.clone(), "playback_now.track_id")?;
        let track = PlayingTrack { track_id, duration_ms: self.duration_ms };
        Ok(match self.state.as_str() {
            "loading" => PlaybackState::Loading {
                track: if required(self.prepared, "playback_now.prepared")? {
                    LoadingTrack::Prepared(track)
                } else {
                    LoadingTrack::Unprepared(track.track_id)
                },
                waits_on_storage: required(self.waits_on_storage, "playback_now.waits_on_storage")?,
            },
            "playing" => PlaybackState::Playing { track },
            "paused" => PlaybackState::Paused { track, reason: self.pause_reason()? },
            other => return Err(unknown("playback_now.state", other)),
        })
    }

    /// Why the paused row is paused.
    fn pause_reason(&self) -> Result<PlaybackPauseReason, DbError> {
        let reason = required(self.pause_reason.as_deref(), "playback_now.pause_reason")?;
        Ok(match reason {
            "manual" => PlaybackPauseReason::Manual,
            "side_ended" => {
                let kind =
                    required(self.ended_side_kind.as_deref(), "playback_now.ended_side_kind")?;
                let ended = required(self.ended_side.clone(), "playback_now.ended_side")?;
                PlaybackPauseReason::SideEnded(PlaybackSidePausePrompt {
                    id: required(self.side_boundary_id.clone(), "playback_now.side_boundary_id")?,
                    ended: match kind {
                        "sided" => SideHeading::Sided { side_letter: ended },
                        "disc" => SideHeading::Disc {
                            disc: ended.parse().map_err(|_not_a_number| {
                                unknown("playback_now.ended_side", &ended)
                            })?,
                        },
                        other => return Err(unknown("playback_now.ended_side_kind", other)),
                    },
                    countdown: self
                        .side_resumes_at
                        .map(|millis| {
                            bae_util::timestamp::from_unix_timestamp_millis(millis)
                                .map(|resumes_at| PlaybackSideCountdown { resumes_at })
                                .map_err(|_out_of_range| {
                                    unknown("playback_now.side_resumes_at", &millis.to_string())
                                })
                        })
                        .transpose()?,
                })
            }
            other => return Err(unknown("playback_now.pause_reason", other)),
        })
    }
}

impl PlaybackRemote {
    /// Where playback goes.
    pub fn remote(&self) -> Result<RemotePlayback, DbError> {
        if self.remote == "local" {
            return Ok(RemotePlayback::Local);
        }
        let device = StoredReceiver {
            id: self.cast_receiver_id.clone(),
            name: self.cast_receiver_name.clone(),
            kind: self.cast_receiver_kind,
            model: self.cast_receiver_model.clone(),
            address: self.cast_receiver_address.clone(),
            takes_volume: self.cast_receiver_takes_volume,
        }
        .read(&CAST_RECEIVER)?;
        Ok(match self.remote.as_str() {
            "on" => RemotePlayback::On(device),
            "ended" => RemotePlayback::Ended {
                device,
                detail: required(self.remote_end_detail.clone(), "playback_now.remote_end_detail")?,
            },
            other => return Err(unknown("playback_now.remote", other)),
        })
    }
}

/// What playback put as its state, remote, failure and level.
#[cfg(any(test, feature = "test-utils"))]
fn now_playing_of(row: PlayingNowRow) -> Result<NowPlayingValues, DbError> {
    Ok(NowPlayingValues {
        state: row.playing.state()?,
        volume: row.level.volume,
        is_muted: row.level.is_muted,
        remote: row.remote.remote()?,
        failure: row.failure.map(PlaybackFailure::reason).transpose()?,
    })
}

// Whether playback waits on storage, as the row holds it.
#[cfg(test)]
coven::read!(
    NowWaitsOnStorage { waits_on_storage: Option<bool> },
    r#"SELECT now.waits_on_storage FROM playback_now AS now"#
);

#[cfg(test)]
#[path = "now_tests.rs"]
mod tests;
