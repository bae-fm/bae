//! The `playback_now` row: what each change writes, what the screens' read
//! makes of it, and what clears a failure.

use super::*;
use crate::renderer::RendererKind;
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

/// The next value the live query `values` returns.
async fn next_value(
    values: &mut coven::LiveQuery<crate::NowPlayingValues, DbError>,
) -> crate::NowPlayingValues {
    values.next_inline().await.expect("the read runs").unwrap()
}

/// The title `state` shows for its track, `None` for a removed track, or a
/// panic when it names none.
fn shown_title(
    state: &PlaybackState<crate::NowPlayingTrack, crate::NowPlayingTrack<String>>,
) -> Option<String> {
    let display = match state {
        PlaybackState::Playing { track } | PlaybackState::Paused { track, .. } => &track.display,
        PlaybackState::Loading { track: LoadingTrack::Prepared(track), .. } => &track.display,
        PlaybackState::Loading { track: LoadingTrack::Unprepared(track), .. } => &track.display,
        PlaybackState::Stopped => panic!("a stopped state shows no track"),
    };
    match display {
        NowPlayingDisplay::Library { track: listed } => Some(listed.display.title.clone()),
        NowPlayingDisplay::Removed => None,
    }
}

/// One statement reads what playback is doing, the playing track's display
/// and the queue's repeat mode, and joins the track's display to the row.
#[tokio::test]
async fn now_playing_is_read_in_one_statement() {
    let (db, _tmp, tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) };
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track })).await.unwrap();
    let log = db.record_statements_for_test().await.unwrap();
    assert!(matches!(now(&db).await.state, PlaybackState::Playing { .. }));
    let statements = log.take();
    assert_eq!(
        statements.len(),
        1,
        "one statement reads the row and the track's display, not: {statements:#?}"
    );
}

/// Each change reads back as it was written, the playing track joined with
/// its display.
#[tokio::test]
async fn each_change_reads_back_as_written() {
    let (db, _tmp, tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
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
        let read = now(&db).await.state;
        if read != PlaybackState::Stopped {
            assert_eq!(shown_title(&read).as_deref(), Some("Track Title 0"), "{state:?}");
        }
        let shown = read.clone().map_tracks(|shown| shown.track, |shown| shown.track);
        assert_eq!(shown, state, "read back as {read:?}");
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
        assert_eq!(preview_now(&db).await.unwrap(), preview);
    }

    row.apply(&PlaybackChange::Volume(0.25)).await.unwrap();
    row.apply(&PlaybackChange::Muted(true)).await.unwrap();
    let read = now(&db).await;
    assert_eq!((read.volume, read.is_muted), (0.25, true));

    for reason in [
        PlaybackErrorReason::SyncDisconnected,
        PlaybackErrorReason::OnOtherDevice(bae_records::OtherDevice::Active {
            name: "Device A".to_string(),
        }),
        PlaybackErrorReason::OnOtherDevice(bae_records::OtherDevice::Former {
            name: "Device B".to_string(),
            state: bae_store::FormerDeviceState::Removed,
        }),
        PlaybackErrorReason::OnOtherDevice(bae_records::OtherDevice::Former {
            name: "Device C".to_string(),
            state: bae_store::FormerDeviceState::Replaced,
        }),
        PlaybackErrorReason::OriginalMissing,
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
        PlaybackErrorReason::renderer("LOAD refused"),
    ] {
        row.apply(&PlaybackChange::Failed(reason.clone())).await.unwrap();
        assert_eq!(now(&db).await.failure, Some(reason));
    }
}

/// A failure shows until the person dismisses it, and a failure after the
/// dismissal shows again, even one with the same reason as the dismissed one.
#[tokio::test]
async fn a_dismissed_failure_clears_and_the_next_one_shows() {
    let (db, _tmp, _tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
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
    let row = PlaybackNowRow::new(db.clone());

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

/// Deleting the playing track changes the value at once: the row names the
/// track until playback moves off it, and the value shows it removed.
#[tokio::test]
async fn a_deleted_playing_track_shows_as_removed_at_once() {
    let (db, _tmp, tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
    let playing = PlaybackState::Playing {
        track: PlayingTrack { track_id: tracks[0].clone(), duration_ms: None },
    };
    row.apply(&PlaybackChange::State(playing.clone())).await.unwrap();
    let mut values = subscribe_now_playing(&db);
    let first = next_value(&mut values).await.state;
    assert_eq!(shown_title(&first).as_deref(), Some("Track Title 0"));

    delete_release_of(&db, &tracks[0]).await;
    let removed = next_value(&mut values).await.state;
    assert_eq!(shown_title(&removed), None, "the next value shows the track removed");
    assert_eq!(removed.map_tracks(|shown| shown.track, |shown| shown.track), playing);

    row.apply(&PlaybackChange::State(PlaybackState::Stopped)).await.unwrap();
    assert_eq!(next_value(&mut values).await.state, PlaybackState::Stopped);
}

/// While playback loads the next track, before it prepares the track, the
/// value already holds that track's display, so no value during a track
/// change lacks a display.
#[tokio::test]
async fn a_track_change_shows_the_next_track_before_it_is_prepared() {
    let (db, _tmp, tracks) = release_db(2).await;
    let row = PlaybackNowRow::new(db.clone());
    row.apply(&PlaybackChange::State(PlaybackState::Playing {
        track: PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) },
    }))
    .await
    .unwrap();
    let mut values = subscribe_now_playing(&db);
    let first = next_value(&mut values).await.state;
    assert_eq!(shown_title(&first).as_deref(), Some("Track Title 0"));

    row.apply(&PlaybackChange::State(PlaybackState::Loading {
        track: LoadingTrack::Unprepared(tracks[1].clone()),
        waits_on_storage: false,
    }))
    .await
    .unwrap();
    let loading = next_value(&mut values).await.state;
    assert!(
        matches!(&loading, PlaybackState::Loading { track: LoadingTrack::Unprepared(track), .. }
            if track.track == tracks[1]),
        "the next value loads the next track: {loading:?}"
    );
    assert_eq!(shown_title(&loading).as_deref(), Some("Track Title 1"));
}

/// A load's wait on storage is in the row while it lasts: the load that
/// starts waiting writes it, the load that stops waiting clears it, and the
/// track playing leaves no wait.
#[tokio::test]
async fn the_row_holds_a_loads_wait_on_storage_while_it_lasts() {
    let (db, _tmp, tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) };
    let loading = |waits_on_storage| {
        PlaybackChange::State(PlaybackState::Loading {
            track: LoadingTrack::Prepared(track.clone()),
            waits_on_storage,
        })
    };
    let waits = |state: PlaybackState<crate::NowPlayingTrack, crate::NowPlayingTrack<String>>| {
        match state {
            PlaybackState::Loading { waits_on_storage, .. } => Some(waits_on_storage),
            _ => None,
        }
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

/// The schema refuses a wait on storage unless playback is loading a track.
#[tokio::test]
async fn the_schema_holds_a_wait_on_storage_only_while_loading() {
    let (db, _tmp, tracks) = release_db(1).await;
    let track = tracks[0].clone();
    assert!(refuses(&db, PlayingWaitingOnStorageParams { track: track.clone() }).await);
    assert!(refuses(&db, LoadingWithoutWaitParams { track }).await);
    assert!(refuses(&db, StoppedWaitingOnStorageParams {}).await);
}

/// The schema holds a receiver in the failure exactly when the failure is an
/// AirPlay receiver that no longer accepts this device, and holds both its id
/// and its name.
#[tokio::test]
async fn the_schema_names_a_receiver_only_for_a_lost_pairing() {
    let (db, _tmp, _tracks) = release_db(1).await;
    assert!(refuses(&db, PairingLostWithoutReceiverParams {}).await);
    assert!(refuses(&db, PairingLostWithReceiverIdOnlyParams {}).await);
    assert!(refuses(&db, PairingLostWithReceiverNameOnlyParams {}).await);
    assert!(refuses(&db, PairingLostWithoutTakesVolumeParams {}).await);
    assert!(refuses(&db, RefusedNamingReceiverParams {}).await);
    assert!(refuses(&db, RefusedNamingModelParams {}).await);
}

/// The media controls show the library's playing track until the preview
/// player holds a file, then the file, and the library again once it lets go.
#[tokio::test]
async fn the_media_controls_show_the_preview_only_while_it_is_held() {
    let (db, _tmp, tracks) = release_db(1).await;
    let row = PlaybackNowRow::new(db.clone());
    assert!(matches!(
        media_control_now(&db).await.unwrap(),
        crate::MediaControlPlayback::Library { state: PlaybackState::Stopped }
    ));

    let track = PlayingTrack { track_id: tracks[0].clone(), duration_ms: Some(1_000) };
    row.apply(&PlaybackChange::State(PlaybackState::Playing { track })).await.unwrap();
    let target = PreviewTarget::whole_file("/music/clip.flac".into());
    let preview = PreviewState::Paused { target: target.clone(), duration_ms: 2_000 };
    row.apply(&PlaybackChange::Preview(preview)).await.unwrap();
    assert_eq!(
        media_control_now(&db).await.unwrap(),
        crate::MediaControlPlayback::Preview { target, duration_ms: 2_000, is_playing: false }
    );

    row.apply(&PlaybackChange::Preview(PreviewState::Idle)).await.unwrap();
    assert!(matches!(
        media_control_now(&db).await.unwrap(),
        crate::MediaControlPlayback::Library { state: PlaybackState::Playing { .. } }
    ));
}
