//! The `playback_now` row and the failure's: what each change puts, what the
//! screens' read makes of it, and what clears a failure.

use super::*;
use crate::renderer::RendererKind;
use crate::tables::failure::failure_row;
use crate::tables::tests::*;
use crate::{AudioOutputProblem, PlaybackErrorReason};
use crate::{
    LoadingTrack, PlaybackChange, PlaybackPauseReason, PlaybackSideCountdown,
    PlaybackSidePausePrompt, PlaybackState, PlayingTrack, PreviewState, RemotePlayback,
};
use bae_track_audio::PreviewTarget;

async fn now(db: &Store) -> crate::NowPlayingValues {
    now_playing(db).await.unwrap()
}

/// The writer over `db`, which puts the row as playback starts.
async fn writer(db: &Store) -> PlaybackNowRow {
    PlaybackNowRow::new(db.clone()).await.unwrap()
}

/// Fail on a row `writer` puts that `playback_now`'s own table refuses.
fn assert_the_row_is_accepted(writer: &PlaybackNowRow) {
    let row = now_row(writer.values()).unwrap();
    assert_the_table_accepts(include_str!("now.sql"), "playback_now", row);
}

/// Each change reads back as playback put it, in a row the table's CHECKs
/// accept.
#[tokio::test]
async fn each_change_reads_back_as_written() {
    let (db, _tmp, tracks) = release_db(1).await;
    let mut row = writer(&db).await;
    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) };
    let unknown_length = PlayingTrack { duration_ms: None, ..track.clone() };
    let resumes_at = bae_util::timestamp::from_unix_timestamp_millis(1_800_000_000_000).unwrap();
    for state in [
        PlaybackState::Loading {
            track: LoadingTrack::Unprepared(tracks[0].clone()),
            waits_on_storage: false,
        },
        PlaybackState::Loading {
            track: LoadingTrack::Prepared(track.clone()),
            waits_on_storage: true,
        },
        PlaybackState::Playing { track: unknown_length },
        PlaybackState::Paused { track: track.clone(), reason: PlaybackPauseReason::Manual },
        PlaybackState::Paused {
            track: track.clone(),
            reason: PlaybackPauseReason::SideEnded(PlaybackSidePausePrompt {
                id: "side-a".to_string(),
                ended: bae_types::mediums::SideHeading::Disc { disc: 1 },
                countdown: Some(PlaybackSideCountdown { resumes_at }),
            }),
        },
        PlaybackState::Stopped,
    ] {
        row.apply(&PlaybackChange::State(state.clone())).await.unwrap();
        assert_the_row_is_accepted(&row);
        assert_eq!(now(&db).await.state, state);
    }

    // Each kind reads back as the one written.
    let device = |kind| CastReceiver {
        id: "speaker-1".to_string(),
        name: "Kitchen".to_string(),
        kind,
        model: Some("Audio Pro".to_string()),
        address: "192.168.1.9".to_string(),
        takes_volume: true,
    };
    for remote in [
        RemotePlayback::On(device(RendererKind::Cast)),
        RemotePlayback::On(device(RendererKind::Dlna)),
        RemotePlayback::On(device(RendererKind::AirPlay)),
        RemotePlayback::Ended {
            device: device(RendererKind::AirPlay),
            detail: "the receiver stopped".to_string(),
        },
        RemotePlayback::Local,
    ] {
        row.apply(&PlaybackChange::Remote(remote.clone())).await.unwrap();
        assert_the_row_is_accepted(&row);
        assert_eq!(now(&db).await.remote, remote);
    }

    let target = PreviewTarget::sample_range("/music/clip.flac".into(), 44_100, Some(88_200));
    for preview in [
        PreviewState::Playing { target: target.clone(), duration_ms: 1_000 },
        PreviewState::Paused {
            target: PreviewTarget::whole_file("/music/whole.flac".into()),
            duration_ms: 2_000,
        },
        PreviewState::Idle,
    ] {
        row.apply(&PlaybackChange::Preview(preview.clone())).await.unwrap();
        assert_the_row_is_accepted(&row);
        assert_eq!(preview_now(&db).await.unwrap(), preview);
    }

    row.apply(&PlaybackChange::Volume(0.25)).await.unwrap();
    row.apply(&PlaybackChange::Muted(true)).await.unwrap();
    let read = now(&db).await;
    assert_eq!((read.volume, read.is_muted), (0.25, true));

    for reason in [
        PlaybackErrorReason::SyncDisconnected,
        PlaybackErrorReason::OnOtherDevice(bae_store::OtherDevice::Active {
            name: "Device A".to_string(),
        }),
        PlaybackErrorReason::OnOtherDevice(bae_store::OtherDevice::Former {
            name: "Device B".to_string(),
            state: bae_store::FormerDeviceState::Removed,
        }),
        PlaybackErrorReason::OnOtherDevice(bae_store::OtherDevice::Former {
            name: "Device C".to_string(),
            state: bae_store::FormerDeviceState::Replaced,
        }),
        PlaybackErrorReason::ComputerNotReached { computer: "Device D".to_string() },
        PlaybackErrorReason::OriginalMissing,
        PlaybackErrorReason::OriginalUnavailable {
            track: "Track One".to_string(),
            computer: "Device D".to_string(),
            problem: coven::OriginalProblem::Changed,
        },
        PlaybackErrorReason::AudioOutput { problem: AudioOutputProblem::DeviceUnavailable },
        PlaybackErrorReason::AudioOutput { problem: AudioOutputProblem::UnsupportedFormat },
        PlaybackErrorReason::AudioOutput { problem: AudioOutputProblem::AirPlayRefused },
        PlaybackErrorReason::AudioOutput {
            problem: AudioOutputProblem::AirPlayPairingLost {
                receiver: CastReceiver {
                    id: "58:55:CA:1A:2B:3C".to_string(),
                    name: "Kitchen".to_string(),
                    kind: RendererKind::AirPlay,
                    model: Some("AudioAccessory5,1".to_string()),
                    address: "192.168.1.9".to_string(),
                    takes_volume: true,
                },
            },
        },
        PlaybackErrorReason::AudioOutput {
            problem: AudioOutputProblem::AirPlayPairingLost {
                receiver: CastReceiver {
                    id: "AA01".to_string(),
                    name: "Office".to_string(),
                    kind: RendererKind::AirPlay,
                    model: None,
                    address: "192.168.1.10".to_string(),
                    takes_volume: false,
                },
            },
        },
        PlaybackErrorReason::internal("decode failed"),
        PlaybackErrorReason::storage_unreachable("a minute with no byte"),
        PlaybackErrorReason::renderer("LOAD refused"),
    ] {
        row.apply(&PlaybackChange::Failed(reason.clone())).await.unwrap();
        assert_the_table_accepts(
            include_str!("failure.sql"),
            "playback_failure",
            failure_row(&reason),
        );
        assert_eq!(now(&db).await.failure, Some(reason));
    }
}

#[tokio::test]
async fn a_full_disk_failure_reads_back_as_written() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await;
    let mut row = writer(&db).await;
    let reason = PlaybackErrorReason::of_error(
        &std::io::Error::from_raw_os_error(bae_diagnostics::FULL_DISK_SYSTEM_ERROR),
        "write what playback is doing",
    );
    row.apply(&PlaybackChange::Failed(reason.clone())).await.unwrap();
    assert_the_table_accepts(include_str!("failure.sql"), "playback_failure", failure_row(&reason));
    assert_eq!(now(&db).await.failure, Some(reason));
}

/// A new writer puts a stopped row, at the volume and mute kept for the next
/// start.
#[tokio::test]
async fn a_new_writer_puts_a_stopped_row_at_the_kept_level() {
    let (db, _tmp, tracks) = release_db(1).await;
    let mut row = writer(&db).await;
    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: None };
    row.apply(&PlaybackChange::Volume(0.5)).await.unwrap();
    row.apply(&PlaybackChange::Muted(true)).await.unwrap();
    row.keep_level().await.unwrap();
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track })).await.unwrap();

    let row = writer(&db).await;

    assert_the_row_is_accepted(&row);
    let read = now(&db).await;
    assert_eq!(read.state, PlaybackState::Stopped);
    assert_eq!((read.volume, read.is_muted), (0.5, true));
}

/// A failure shows until the person dismisses it, and a failure after the
/// dismissal shows again, even one with the same reason as the dismissed one.
#[tokio::test]
async fn a_dismissed_failure_clears_and_the_next_one_shows() {
    let (db, _tmp, _tracks) = release_db(1).await;
    let mut row = writer(&db).await;
    let failed = PlaybackChange::Failed(PlaybackErrorReason::OriginalMissing);

    row.apply(&failed).await.unwrap();
    assert_eq!(now(&db).await.failure, Some(PlaybackErrorReason::OriginalMissing));

    dismiss_playback_failure(&db).await.unwrap();
    assert_eq!(now(&db).await.failure, None, "dismissing clears the failure");

    row.apply(&failed).await.unwrap();
    assert_eq!(
        now(&db).await.failure,
        Some(PlaybackErrorReason::OriginalMissing),
        "the next failure shows"
    );
}

/// A later failure replaces the one the row holds. A pause leaves the failure
/// in the row, and playing again clears it.
#[tokio::test]
async fn a_later_failure_replaces_the_last_and_playing_clears_it() {
    let (db, _tmp, tracks) = release_db(1).await;
    let mut row = writer(&db).await;

    row.apply(&PlaybackChange::Failed(PlaybackErrorReason::OriginalMissing)).await.unwrap();
    row.apply(&PlaybackChange::Failed(PlaybackErrorReason::SyncDisconnected)).await.unwrap();
    assert_eq!(now(&db).await.failure, Some(PlaybackErrorReason::SyncDisconnected));

    row.apply(&PlaybackChange::State(PlaybackState::Paused {
        track: PlayingTrack { track_id: tracks[0].clone(), duration_ms: None },
        reason: PlaybackPauseReason::Manual,
    }))
    .await
    .unwrap();
    assert!(now(&db).await.failure.is_some(), "a pause leaves the failure");

    row.apply(&PlaybackChange::State(PlaybackState::Playing {
        track: PlayingTrack { track_id: tracks[0].clone(), duration_ms: None },
    }))
    .await
    .unwrap();
    assert_eq!(now(&db).await.failure, None, "playing clears it");
}

/// A load's wait on storage is in the row while it lasts: the load that
/// starts waiting writes it, the load that stops waiting clears it, and the
/// track playing leaves no wait.
#[tokio::test]
async fn the_row_holds_a_loads_wait_on_storage_while_it_lasts() {
    let (db, _tmp, tracks) = release_db(1).await;
    let mut row = writer(&db).await;
    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) };
    let loading = |waits_on_storage| {
        PlaybackChange::State(PlaybackState::Loading {
            track: LoadingTrack::Prepared(track.clone()),
            waits_on_storage,
        })
    };
    let waits = |state: PlaybackState| match state {
        PlaybackState::Loading { waits_on_storage, .. } => Some(waits_on_storage),
        _ => None,
    };

    row.apply(&loading(false)).await.unwrap();
    assert_eq!(waits(now(&db).await.state), Some(false));
    row.apply(&loading(true)).await.unwrap();
    assert_eq!(waits(now(&db).await.state), Some(true), "the wait started");
    row.apply(&loading(false)).await.unwrap();
    assert_eq!(waits(now(&db).await.state), Some(false), "the wait ended");

    row.apply(&loading(true)).await.unwrap();
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track: track.clone() }))
        .await
        .unwrap();
    assert_eq!(waits(now(&db).await.state), None, "a playing track waits on nothing");
    let column = db.read_row(NowWaitsOnStorageParams {}).await.unwrap().waits_on_storage;
    assert_eq!(column, None, "playing clears the wait");
}

async fn preview_now(store: &Store) -> Result<PreviewState, DbError> {
    let rows = store.read_rows(PreviewNowParams {}).await?;
    bae_store::at_most_one::<PreviewNowParams, _>(rows)?
        .map_or(Ok(PreviewState::Idle), |row| row.previewed.into_state())
}

async fn current(db: &Store) -> Option<(String, CurrentTrackState)> {
    let rows = db.read_rows(CurrentTrackNowParams {}).await.unwrap();
    assert!(rows.len() <= 1, "one row names one current track");
    rows.into_iter().next().map(|row| (row.current.current_track_id, row.current.current_state))
}

/// What the fragment names once playback applies the state that `state`
/// makes of the library's two tracks.
async fn current_after(
    state: impl FnOnce(&[String]) -> PlaybackState,
) -> (Vec<String>, Option<(String, CurrentTrackState)>) {
    let (db, _tmp, tracks) = release_db(2).await;
    let mut row = writer(&db).await;
    row.apply(&PlaybackChange::State(state(&tracks))).await.unwrap();
    let current = current(&db).await;
    (tracks, current)
}

fn playing(track_id: &str) -> PlayingTrack {
    PlayingTrack { track_id: track_id.to_string(), duration_ms: None }
}

/// A library opens stopped, and the fragment names no track.
#[tokio::test]
async fn names_no_track_when_the_library_opens() {
    let (db, _tmp, _tracks) = release_db(1).await;
    writer(&db).await;
    assert_eq!(current(&db).await, None);
}

/// The fragment names the track that loads, as loading.
#[tokio::test]
async fn names_the_loading_track_as_loading() {
    let (tracks, current) = current_after(|tracks| PlaybackState::Loading {
        track: LoadingTrack::Unprepared(tracks[0].clone()),
        waits_on_storage: false,
    })
    .await;
    assert_eq!(current, Some((tracks[0].clone(), CurrentTrackState::Loading)));
}

/// The fragment names the track that plays, as playing.
#[tokio::test]
async fn names_the_playing_track_as_playing() {
    let (tracks, current) =
        current_after(|tracks| PlaybackState::Playing { track: playing(&tracks[1]) }).await;
    assert_eq!(current, Some((tracks[1].clone(), CurrentTrackState::Playing)));
}

/// The fragment names the paused track, as paused.
#[tokio::test]
async fn names_the_paused_track_as_paused() {
    let (tracks, current) = current_after(|tracks| PlaybackState::Paused {
        track: playing(&tracks[1]),
        reason: PlaybackPauseReason::Manual,
    })
    .await;
    assert_eq!(current, Some((tracks[1].clone(), CurrentTrackState::Paused)));
}

/// Once playback stops, the fragment names no track.
#[tokio::test]
async fn names_no_track_once_playback_stops() {
    let (db, _tmp, tracks) = release_db(1).await;
    let mut row = writer(&db).await;
    let state = PlaybackState::Playing { track: playing(&tracks[0]) };
    row.apply(&PlaybackChange::State(state)).await.unwrap();
    row.apply(&PlaybackChange::State(PlaybackState::Stopped)).await.unwrap();
    assert_eq!(current(&db).await, None);
}
