use super::*;

/// `event`'s change, taken by the row, as the fan-out does on a good write.
fn applied(values: &mut PlaybackValues, event: &PlaybackProgress) -> Option<PlaybackChange> {
    let change = values.change_for(event)?;
    values.took(&change);
    Some(change)
}

fn preview_target(path: &str) -> bae_track_audio::PreviewTarget {
    bae_track_audio::PreviewTarget::sample_range(path.into(), 0, None)
}

/// A value is a change only when it moves; a failure always is one, so
/// two failures alike are two changes.
#[test]
fn a_value_changes_only_when_it_moves_and_every_failure_is_a_change() {
    let mut values = PlaybackValues::initial();
    assert_eq!(
        applied(&mut values, &PlaybackProgress::VolumeChanged { volume: 1.0 }),
        None,
        "the volume playback starts at"
    );
    assert_eq!(
        applied(&mut values, &PlaybackProgress::VolumeChanged { volume: 0.5 }),
        Some(PlaybackChange::Volume(0.5))
    );
    assert_eq!(values.volume, 0.5);
    assert_eq!(
        applied(&mut values, &PlaybackProgress::StateChanged { state: PlaybackState::Stopped }),
        None
    );
    let failure = crate::PlaybackErrorReason::SyncDisconnected;
    for _ in 0..2 {
        assert_eq!(
            applied(&mut values, &PlaybackProgress::PlaybackError { reason: failure.clone() }),
            Some(PlaybackChange::Failed(failure.clone()))
        );
    }
}

#[test]
fn the_in_app_position_keeps_the_pregap() {
    let positions = PlaybackPositions::initial()
        .applying(&PlaybackProgress::PositionUpdate {
            position_ms: -1_250,
            duration_ms: Some(100_000),
            track_id: "track-1".to_string(),
            motion: PositionMotion::Output,
        })
        .expect("position update is retained");

    assert_eq!(positions.library.as_ref().expect("UI position").position_ms, -1_250);
}

#[test]
fn position_ticks_change_no_playback_value() {
    let mut values = PlaybackValues::initial();
    for tick in [
        PlaybackProgress::PositionUpdate {
            position_ms: 1_000,
            duration_ms: Some(100_000),
            track_id: "track-1".to_string(),
            motion: PositionMotion::Output,
        },
        PlaybackProgress::Seeked {
            position_ms: 50_000,
            duration_ms: Some(100_000),
            track_id: "track-1".to_string(),
        },
        PlaybackProgress::PreviewPositionUpdate {
            position_ms: 1_000,
            motion: PositionMotion::Output,
        },
        PlaybackProgress::PreviewSeeked { position_ms: 1_000 },
    ] {
        assert!(applied(&mut values, &tick).is_none(), "{tick:?} is a position");
    }
}

#[test]
fn a_state_on_another_track_ends_the_library_position() {
    let positions = PlaybackPositions::initial()
        .applying(&PlaybackProgress::PositionUpdate {
            position_ms: 1_000,
            duration_ms: Some(100_000),
            track_id: "track-1".to_string(),
            motion: PositionMotion::Output,
        })
        .expect("position update is retained");
    let playing = |track_id: &str| PlaybackProgress::StateChanged {
        state: PlaybackState::Playing {
            track: crate::PlayingTrack {
                track_id: track_id.to_string(),
                duration_ms: Some(100_000),
            },
        },
    };

    let same_track = positions.applying(&playing("track-1")).expect("a state change is folded");
    assert_eq!(same_track.library, positions.library);

    let next_track = positions.applying(&playing("track-2")).expect("a state change is folded");
    assert_eq!(next_track.library, None);

    let stopped = positions
        .applying(&PlaybackProgress::StateChanged { state: PlaybackState::Stopped })
        .expect("a state change is folded");
    assert_eq!(stopped.library, None);

    let paused = same_track
        .applying(&PlaybackProgress::StateChanged {
            state: PlaybackState::Paused {
                track: crate::PlayingTrack {
                    track_id: "track-1".to_string(),
                    duration_ms: Some(100_000),
                },
                reason: crate::PlaybackPauseReason::Manual,
            },
        })
        .expect("a state change is folded");
    assert_eq!(paused.library, positions.library);
}

/// A seek the service takes counts on its track's position, and the count
/// stays through the position updates after it; another track starts at zero.
#[test]
fn a_taken_seek_counts_on_its_tracks_position() {
    let update = |track_id: &str, position_ms: i64| PlaybackProgress::PositionUpdate {
        position_ms,
        duration_ms: Some(100_000),
        track_id: track_id.to_string(),
        motion: PositionMotion::Output,
    };
    let seeks = |positions: &PlaybackPositions| positions.library.as_ref().expect("position").seeks;
    let taken = |track_id: &str| PlaybackProgress::SeekTaken { track_id: track_id.to_string() };

    let playing = PlaybackPositions::initial().applying(&update("track-1", 1_000)).expect("kept");
    assert_eq!(seeks(&playing), 0);

    let seeked = playing.applying(&taken("track-1")).expect("a seek of the track is counted");
    assert_eq!(seeks(&seeked), 1);
    assert_eq!(seeked.library.as_ref().expect("position").position_ms, 1_000);

    let ticked = seeked.applying(&update("track-1", 1_008)).expect("kept");
    assert_eq!(seeks(&ticked), 1, "a tick keeps the count");

    assert!(
        ticked.applying(&taken("track-2")).is_none(),
        "a seek of another track counts on no position"
    );
    assert!(PlaybackPositions::initial().applying(&taken("track-1")).is_none());
    assert_eq!(seeks(&ticked.applying(&update("track-2", 0)).expect("kept")), 0);
}

/// A seek the preview player takes counts on its clip's position, and the
/// count stays through the pauses and ticks after it; another clip starts at
/// zero, and a preview that ended has no count.
#[test]
fn a_taken_preview_seek_counts_on_its_clips_position() {
    let first = preview_target("/tmp/first.flac");
    let playing = |target: &bae_track_audio::PreviewTarget| {
        PlaybackProgress::PreviewStateChanged(PreviewState::Playing {
            target: target.clone(),
            duration_ms: 120_000,
        })
    };
    let seeks = |positions: &PlaybackPositions| positions.preview.as_ref().expect("clip").seeks;

    let loaded = PlaybackPositions::initial().applying(&playing(&first)).expect("clip plays");
    assert_eq!(seeks(&loaded), 0);

    let seeked = loaded.applying(&PlaybackProgress::PreviewSeekTaken).expect("a seek is counted");
    assert_eq!(seeks(&seeked), 1);

    let ticked = seeked
        .applying(&PlaybackProgress::PreviewPositionUpdate {
            position_ms: 5_000,
            motion: PositionMotion::Output,
        })
        .expect("a tick is kept");
    assert_eq!(seeks(&ticked), 1, "a tick keeps the count");
    let reloaded = ticked.applying(&playing(&first)).expect("the same clip reloads");
    assert_eq!(seeks(&reloaded), 1, "the same clip keeps the count");

    let second = preview_target("/tmp/second.flac");
    let other = reloaded.applying(&playing(&second)).expect("another clip plays");
    assert_eq!(seeks(&other), 0);

    let idle = other
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Idle))
        .expect("the preview ends");
    assert!(idle.applying(&PlaybackProgress::PreviewSeekTaken).is_none());
}

#[test]
fn a_preview_position_names_its_clip_and_keeps_its_place_only_on_that_clip() {
    let first = preview_target("/tmp/first.flac");
    let playing_first = PlaybackPositions::initial()
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Playing {
            target: first.clone(),
            duration_ms: 120_000,
        }))
        .and_then(|positions| {
            positions.applying(&PlaybackProgress::PreviewPositionUpdate {
                position_ms: 30_000,
                motion: PositionMotion::Output,
            })
        })
        .expect("the first clip plays");
    assert_eq!(
        playing_first.preview,
        Some(PreviewPosition {
            target: first.clone(),
            duration_ms: 120_000,
            position_ms: 30_000,
            motion: PositionMotion::Output,
            seeks: 0,
        })
    );

    let paused_first = playing_first
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Paused {
            target: first,
            duration_ms: 120_000,
        }))
        .expect("the first clip pauses");
    assert_eq!(paused_first, playing_first);

    let second = preview_target("/tmp/second.flac");
    let playing_second = paused_first
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Playing {
            target: second.clone(),
            duration_ms: 60_000,
        }))
        .expect("the second clip plays");
    assert_eq!(
        playing_second.preview,
        Some(PreviewPosition {
            target: second,
            duration_ms: 60_000,
            position_ms: 0,
            motion: PositionMotion::Held,
            seeks: 0,
        })
    );

    let idle = playing_second
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Idle))
        .expect("the preview ends");
    assert_eq!(idle.preview, None);
    assert!(
        idle.applying(&PlaybackProgress::PreviewPositionUpdate {
            position_ms: 1_000,
            motion: PositionMotion::Output,
        })
        .is_none(),
        "a position with no preview loaded is no one's"
    );
}

/// A preview seek moves the preview's position.
#[test]
fn an_applied_preview_seek_moves_the_position() {
    let playing = PlaybackPositions::initial()
        .applying(&PlaybackProgress::PreviewStateChanged(PreviewState::Playing {
            target: preview_target("/tmp/first.flac"),
            duration_ms: 120_000,
        }))
        .expect("the clip plays");

    let seeked = playing
        .applying(&PlaybackProgress::PreviewSeeked { position_ms: 60_000 })
        .expect("a preview seek is folded");
    let preview = seeked.preview.as_ref().expect("the clip is loaded");
    assert_eq!((preview.position_ms, preview.motion), (60_000, PositionMotion::Held));

    assert!(
        PlaybackPositions::initial()
            .applying(&PlaybackProgress::PreviewSeeked { position_ms: 1 })
            .is_none(),
        "a seek with no preview loaded is no one's"
    );
}
