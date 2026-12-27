use crate::test_playback_behavior::fixtures::*;
use crate::test_playback_behavior::support::*;

#[tokio::test]
async fn test_previous_track_navigation() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first_track_id = fixture.track_ids[0].clone();
        let second_track_id = fixture.track_ids[1].clone();
        fixture.library.play_track(&fixture.playback_handle, &first_track_id).await;
        let first_track_state =
            fixture.wait_for_state(|s| matches!(s, PlaybackState::Playing { .. })).await;
        assert!(first_track_state.is_some(), "Should be playing first track after play command",);
        fixture.playback_handle.next();
        let second_track_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == second_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(second_track_state.is_some(), "Should be playing second track after Next command",);
        fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(1)));
        let _position = fixture.wait_for_position_update().await;
        fixture.playback_handle.previous();
        let previous_track_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == first_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(
            previous_track_state.is_some(),
            "Should go to previous track when Previous is called early in track",
        );
        fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(4)));
        let _position = fixture.wait_for_position_update().await;
        fixture.playback_handle.previous();
        let restart_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == first_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(
            restart_state.is_some(),
            "Should restart current track when Previous is called late in track",
        );
        let restart_position =
            fixture.wait_for_position_update().await.expect("Position update after restart");
        assert!(
            Duration::from_millis(restart_position) < Duration::from_secs(1),
            "Restart should reset position near 0, got {restart_position}ms",
        );
    })
    .await;
}
#[tokio::test]
async fn test_same_position_seek_keeps_position_updates_flowing() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let track_id = &fixture.track_ids[0];
        fixture.library.play_track(&fixture.playback_handle, track_id).await;
        let playing_state =
            fixture.wait_for_state(|s| matches!(s, PlaybackState::Playing { .. })).await;
        assert!(playing_state.is_some(), "Should be playing after play command");
        let seek_position = Duration::from_secs(2);
        fixture.playback_handle.seek(TrackTime::from_duration(seek_position));
        let _position = fixture.wait_for_position_update().await;
        let current_pos_ms = fixture
            .wait_for_position_update()
            .await
            .expect("a position update should arrive while playing");
        // The device plays nothing until the test lets it, so playback still
        // stands at `current_pos_ms` and a seek 50 ms on is one it skips.
        let same_position = Duration::from_millis(current_pos_ms + 50);
        fixture.playback_handle.seek(TrackTime::from_duration(same_position));
        let seeked_position = fixture
            .wait_for_seeked()
            .await
            .expect("Should receive Seeked event when position difference < 100ms");
        assert_eq!(
            seeked_position, current_pos_ms,
            "a skipped seek shows where playback stands, not the {same_position:?} it asked for",
        );
        let position_update = fixture.wait_for_position_update().await;
        assert!(position_update.is_some(), "Position updates should continue after skipped seek",);
    })
    .await;
}
#[tokio::test]
async fn test_queue_maintained_after_previous_navigation() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first_track_id = fixture.track_ids[0].clone();
        let second_track_id = fixture.track_ids[1].clone();
        fixture.library.play_track(&fixture.playback_handle, &first_track_id).await;
        let _first_track_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == first_track_id
                } else {
                    false
                }
            })
            .await;
        fixture.playback_handle.next();
        let second_track_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == second_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(second_track_state.is_some(), "Should be playing second track after Next command",);
        fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(1)));
        let _position = fixture.wait_for_position_update().await;
        fixture.playback_handle.previous();
        let back_to_first_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == first_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(
            back_to_first_state.is_some(),
            "Should go back to first track when Previous is called from second track",
        );
        fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(1)));
        let _position = fixture.wait_for_position_update().await;
        fixture.playback_handle.next();
        let should_be_second_state = fixture
            .wait_for_state(|s| {
                if let PlaybackState::Playing { track, .. } = s {
                    track.track_id == second_track_id
                } else {
                    false
                }
            })
            .await;
        assert!(
            should_be_second_state.is_some(),
            "Should go to track 2 when Next is called after navigating back to track 1",
        );
    })
    .await;
}
/// Verifies that after a queue mutation, pressing Next plays `expected` and not the
/// track that was preloaded before the mutation.
///
/// `initial_queue` is added before play so the first entry gets preloaded.
/// `mutate` is called after track0 is confirmed playing, then Next is pressed.
async fn assert_preload_refreshed_after_queue_mutation<F>(
    fixture: &mut PlaybackTestFixture,
    initial_queue: Vec<String>,
    track0: &str,
    expected: &str,
    mutate: F,
) where
    F: FnOnce(&bae_playback::PlaybackHandle, &[bae_playback::QueueEntry]),
{
    fixture.playback_handle.add_to_queue(initial_queue).await.expect("add_to_queue succeeds");
    fixture.library.play_track(&fixture.playback_handle, track0).await;

    // `play` refills the context lane from the track's release, minting fresh
    // entry ids, and leaves Up Next alone — so capture the entries *after* play
    // settles: drain up to Playing, then read the current queue value.
    let (played, entries) = fixture.wait_for_playing_capturing_queue().await;
    assert!(played, "track0 should start playing");

    mutate(&fixture.playback_handle, &entries);
    fixture.playback_handle.next();

    let next_state = fixture
        .wait_for_state(|s| match s {
            PlaybackState::Playing { track, .. } | PlaybackState::Paused { track, .. } => {
                track.track_id != track0
            }
            _ => false,
        })
        .await;

    let state = next_state.expect("Next should switch off track0 after the queue mutation");
    let playing_id = match &state {
        PlaybackState::Playing { track, .. } => track.track_id.clone(),
        PlaybackState::Paused { track, .. } => track.track_id.clone(),
        _ => unreachable!(),
    };
    assert_eq!(playing_id, expected);

    // The queue/context projection landing on `expected` isn't proof audio is
    // actually flowing on it — assert the position keeps climbing too.
    if matches!(state, PlaybackState::Playing { .. }) {
        assert_position_advances(
            &fixture.playback_handle,
            &fixture.audio_clock,
            &mut fixture.progress_rx,
        )
        .await;
    }
}

#[tokio::test]
async fn test_add_next_displaces_preloaded_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let (track0, track1, track2) = (
            fixture.track_ids[0].clone(),
            fixture.track_ids[1].clone(),
            fixture.track_ids[2].clone(),
        );
        let t2 = track2.clone();
        assert_preload_refreshed_after_queue_mutation(
            fixture,
            vec![track1],
            &track0,
            &track2,
            move |h, _entries| drop(h.add_next(vec![t2])), // the command is sent at the call; the assertions read its effect
        )
        .await;
    })
    .await;
}

#[tokio::test]
async fn test_reorder_entry_displaces_preloaded_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let (track0, track1, track2) = (
            fixture.track_ids[0].clone(),
            fixture.track_ids[1].clone(),
            fixture.track_ids[2].clone(),
        );
        assert_preload_refreshed_after_queue_mutation(
            fixture,
            vec![track1, track2.clone()],
            &track0,
            &track2,
            |h, entries| {
                // `play` left both tracks in the context lane, after the
                // playing one: move the second to the lane's first place.
                let gap = bae_playback::QueueGap::Above(entries[0].id.clone());
                let moved = h.reorder_entry(entries[1].id.clone(), gap);
                let _answered = bae_util::test_spawn::task(async move {
                    moved.await.expect("the reorder moves the entry");
                });
            },
        )
        .await;
    })
    .await;
}

#[tokio::test]
async fn test_insert_in_queue_displaces_preloaded_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let (track0, track1, track2) = (
            fixture.track_ids[0].clone(),
            fixture.track_ids[1].clone(),
            fixture.track_ids[2].clone(),
        );
        let t2 = track2.clone();
        assert_preload_refreshed_after_queue_mutation(
            fixture,
            vec![track1],
            &track0,
            &track2,
            move |h, _entries| drop(h.insert_in_queue(vec![t2], 0)), // the command is sent at the call; the assertions read its effect
        )
        .await;
    })
    .await;
}

#[tokio::test]
async fn test_remove_entry_refreshes_preloaded_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let (track0, track1, track2) = (
            fixture.track_ids[0].clone(),
            fixture.track_ids[1].clone(),
            fixture.track_ids[2].clone(),
        );
        assert_preload_refreshed_after_queue_mutation(
            fixture,
            vec![track1, track2.clone()],
            &track0,
            &track2,
            |h, entries| {
                let removed = h.remove_entry(entries[0].id.clone());
                let _answered = bae_util::test_spawn::task(async move {
                    removed.await.expect("the removal takes the entry out");
                });
            },
        )
        .await;
    })
    .await;
}

// ============================================================================
// Service command coverage
// ============================================================================
// One focused test per PlaybackCommand / track deletion branch that had no
// coverage, driven through the PlaybackHandle like the rest of the suite. Where
// a command's effect is a queue-shape change, the serial command loop lets a
// following queue_value() read reflect it (the read is answered after the
// mutation it follows).

/// The release id of the currently-playing context, read off the projection.
async fn current_release_id(handle: &bae_playback::PlaybackHandle) -> String {
    let proj = handle.queue_value().await.expect("queue value");
    match proj.status.context.expect("a playing context") {
        bae_playback::ContextSource::Release(id) => id,
        bae_playback::ContextSource::Releases => {
            panic!("expected a single-release context, got a multi-release one")
        }
        bae_playback::ContextSource::Tracks => {
            panic!("expected a release context, got a list of tracks")
        }
        bae_playback::ContextSource::Library => {
            panic!("expected a release context, got the whole-library context")
        }
    }
}

/// A list of tracks plays in the order sent from the start index, and its
/// caller learns which of the tracks it sent the library doesn't hold: those
/// are left out, not silently lost.
#[tokio::test]
async fn play_tracks_tells_its_caller_which_tracks_it_left_out() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let third = fixture.track_ids[2].clone();
        let missing = "6f9a1c2e-0b3d-4e5f-8a7b-9c0d1e2f3a4b".to_string();

        let played = fixture
            .playback_handle
            .play_tracks(
                vec![third.clone(), missing.clone(), first.clone()],
                bae_playback::tables::TracksStart::Index(2),
            )
            .await
            .expect("the tracks play");

        assert_eq!(played, bae_playback::PlayOutcome::PlayingWithoutTracks(vec![missing]));
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the start index's track plays");
        let value = fixture.playback_handle.queue_value().await.expect("queue value");
        assert_eq!(
            value.status.context.expect("a list context"),
            bae_playback::ContextSource::Tracks
        );
    })
    .await;
}

/// A reorder answers the place its entry left, and one naming an entry the
/// queue no longer holds answers none and leaves the queue as it was, so the
/// screen that showed the move before the write finished shows the tables'
/// order.
#[tokio::test]
async fn a_reorder_answers_the_place_its_entry_left() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let handle = &fixture.playback_handle;
        handle.add_to_queue(fixture.track_ids[..3].to_vec()).await.expect("add_to_queue succeeds");
        let entries = handle.queue_value().await.expect("queue value").manual;
        assert_eq!(entries.len(), 3);
        let id = |i: usize| entries[i].id.clone();

        let moved = handle
            .reorder_entry(id(2), bae_playback::QueueGap::Above(id(0)))
            .await
            .expect("the playback handle answers the reorder");
        assert_eq!(moved, Some(2), "the entry moves from the third place");
        let value = handle.queue_value().await.expect("queue value");
        assert_eq!(value.manual[0].id, entries[2].id);

        let refused = handle
            .reorder_entry(
                bae_playback::QueueEntryId::Manual(i64::MAX),
                bae_playback::QueueGap::Above(id(0)),
            )
            .await
            .expect("the playback handle answers the reorder");
        assert_eq!(refused, None, "no such entry is queued");
        assert_eq!(
            handle.queue_value().await.expect("queue value").manual,
            value.manual,
            "a refused reorder writes nothing"
        );
    })
    .await;
}

/// A remove or a skip naming an entry the queue no longer holds is answered
/// and writes nothing.
#[tokio::test]
async fn skipping_to_or_removing_an_entry_no_longer_queued_changes_nothing() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let handle = &fixture.playback_handle;
        handle.add_to_queue(fixture.track_ids[..3].to_vec()).await.expect("add_to_queue succeeds");
        let entries = handle.queue_value().await.expect("queue value").manual;
        assert_eq!(entries.len(), 3);
        let id = |i: usize| entries[i].id.clone();

        handle.remove_entry(id(0)).await.expect("the queued entry is removed");
        let remaining = handle.queue_value().await.expect("queue value").manual;

        handle.remove_entry(id(0)).await.expect("a removed entry is already gone");
        handle.skip_to_entry(id(0)).await.expect("an entry no longer queued is not skipped to");
        assert_eq!(
            handle.queue_value().await.expect("queue value").manual,
            remaining,
            "a refused command writes nothing"
        );
    })
    .await;
}

#[tokio::test]
async fn set_repeat_mode_applies_and_reports_each_mode() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let manager = fixture.library.manager();
        let values = manager.values_until_closed(bae_playback::tables::subscribe_queue_status(
            fixture.library.store(),
        ));
        for expected in [RepeatMode::Context, RepeatMode::Track, RepeatMode::Off] {
            fixture
                .playback_handle
                .set_repeat_mode(expected)
                .await
                .expect("set_repeat_mode succeeds");
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let value = values.next().await.expect("the queue status resolves");
                    if value.repeat_mode == expected {
                        return;
                    }
                }
            })
            .await
            .unwrap_or_else(|_| panic!("SetRepeatMode applies {expected:?}"));
        }
    })
    .await;
}

/// `set_volume` returns only after the `playback_now` row holds the new
/// level, so a slider that keeps the dragged level until then draws the
/// row's level next, and after the level is kept for the next start.
#[tokio::test]
async fn set_volume_answers_once_the_row_holds_the_level() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        fixture.playback_handle.set_volume(0.42).await.expect("playback stores the volume");
        let row = bae_playback::tables::now_playing(fixture.library.store())
            .await
            .expect("read the playback row");
        assert_eq!(row.volume, 0.42, "the row holds the level when set_volume returns");
        let (kept, _) = bae_playback::tables::playback_level(fixture.library.store())
            .await
            .expect("read the kept level");
        assert_eq!(kept.get(), 0.42, "and the level is kept");
    })
    .await;
}

#[tokio::test]
async fn set_muted_round_trips_and_set_volume_clears_mute() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        // Starting says whether playback is muted: read past that.
        settled_events_on(&fixture.playback_handle, &mut fixture.progress_rx).await;

        fixture.playback_handle.set_muted(true);
        assert!(wait_for_mute(&mut fixture.progress_rx).await, "SetMuted(true) mutes");

        // A repeated set to the state already held emits nothing; the next
        // MuteChanged is the unmute that follows. A toggle-shaped implementation
        // would instead emit an unmute here and re-mute below, so the waited event
        // would be `true`.
        fixture.playback_handle.set_muted(true);
        fixture.playback_handle.set_muted(false);
        assert!(
            !wait_for_mute(&mut fixture.progress_rx).await,
            "the repeated SetMuted(true) was a no-op; only SetMuted(false) emitted"
        );

        // Mute again, then a non-zero SetVolume clears the mute.
        fixture.playback_handle.set_muted(true);
        assert!(wait_for_mute(&mut fixture.progress_rx).await, "muted again");
        fixture.playback_handle.set_volume(0.7).await.expect("playback stores the volume");
        assert!(
            !wait_for_mute(&mut fixture.progress_rx).await,
            "SetVolume above zero clears the mute"
        );
    })
    .await;
}

#[tokio::test]
async fn skip_to_entry_jumps_to_that_queue_entry() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let third = fixture.track_ids[2].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        let (played, entries) = fixture.wait_for_playing_capturing_queue().await;
        assert!(played, "the release starts playing");
        let target = entries
            .iter()
            .find(|e| e.track_id == third)
            .expect("the third track is queued in the context");
        fixture
            .playback_handle
            .skip_to_entry(target.id.clone())
            .await
            .expect("the skip reaches the queued entry");
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == third),
            )
            .await
            .expect("SkipTo jumps to the targeted entry");

        // Landing on the right track's state isn't proof its audio is flowing.
        assert_position_advances(
            &fixture.playback_handle,
            &fixture.audio_clock,
            &mut fixture.progress_rx,
        )
        .await;
    })
    .await;
}

#[tokio::test]
async fn clear_up_next_empties_the_manual_lane_keeping_the_context() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let second = fixture.track_ids[1].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the release starts playing");
        fixture.playback_handle.add_to_queue(vec![second]).await.expect("add_to_queue succeeds");
        let before = fixture.playback_handle.queue_value().await.expect("queue value");
        assert!(!before.manual.is_empty(), "the manual lane has the added track");

        fixture.playback_handle.clear_up_next().await.expect("Up Next clears");
        let after = fixture.playback_handle.queue_value().await.expect("queue value");
        assert!(after.manual.is_empty(), "ClearUpNext empties the manual lane");
        assert!(after.status.context.is_some(), "ClearUpNext leaves the playing context intact");
    })
    .await;
}

/// The counterpart: clearing "Playing from" drops the section the release
/// filled, but not the track coming out of the speakers — that keeps playing,
/// and Up Next keeps its rows.
#[tokio::test]
async fn clear_playing_from_drops_the_context_while_the_track_keeps_playing() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let queued = fixture.track_ids[2].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the release starts playing");
        fixture
            .playback_handle
            .add_to_queue(vec![queued.clone()])
            .await
            .expect("add_to_queue succeeds");

        fixture.playback_handle.clear_playing_from().await.expect("the context lane clears");

        let after = fixture.playback_handle.queue_value().await.expect("queue value");
        assert!(after.status.context.is_none(), "the context section leaves the snapshot entirely");
        let manual: Vec<String> = after.manual.iter().map(|e| e.track_id.clone()).collect();
        assert_eq!(manual, vec![queued], "Up Next is untouched");
        assert!(
            !after.status.has_previous,
            "the context's history went with it, so there is nothing to step back to"
        );

        // The section is gone from the queue; the audio is not.
        assert_position_advances(
            &fixture.playback_handle,
            &fixture.audio_clock,
            &mut fixture.progress_rx,
        )
        .await;
    })
    .await;
}

#[tokio::test]
async fn add_release_to_queue_appends_its_tracks_to_the_manual_lane() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the release starts playing");
        let release_id = current_release_id(&fixture.playback_handle).await;
        fixture
            .playback_handle
            .add_release_to_queue(release_id)
            .await
            .expect("add_release_to_queue succeeds");
        let proj = fixture.playback_handle.queue_value().await.expect("queue value");
        assert_eq!(
            proj.manual.len(),
            3,
            "the release's three tracks are appended to the manual lane"
        );
    })
    .await;
}

#[tokio::test]
async fn add_release_next_puts_its_tracks_at_the_front_of_the_manual_lane() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let second = fixture.track_ids[1].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the release starts playing");
        // A marker already in the manual lane: AddReleaseNext must land before it.
        fixture
            .playback_handle
            .add_to_queue(vec![second.clone()])
            .await
            .expect("add_to_queue succeeds");
        let release_id = current_release_id(&fixture.playback_handle).await;
        fixture
            .playback_handle
            .add_release_next(release_id)
            .await
            .expect("add_release_next succeeds");
        let proj = fixture.playback_handle.queue_value().await.expect("queue value");
        assert_eq!(proj.manual.len(), 4, "three release tracks plus the marker");
        assert_eq!(
            proj.manual.last().unwrap().track_id,
            second,
            "AddReleaseNext inserts the release before the existing marker"
        );
    })
    .await;
}

#[tokio::test]
async fn remove_currently_playing_entry_stops_playback() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let second = fixture.track_ids[1].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        let (played, entries) = fixture.wait_for_playing_capturing_queue().await;
        assert!(played, "the release starts playing");

        // Skip onto the second track so it's the current context entry, then remove
        // that very entry: the handler compares the removed entry's track to the
        // playing track and stops.
        let entry = entries
            .iter()
            .find(|e| e.track_id == second)
            .expect("the second track is queued in the context")
            .clone();
        fixture
            .playback_handle
            .skip_to_entry(entry.id.clone())
            .await
            .expect("the skip reaches the queued entry");
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == second),
            )
            .await
            .expect("SkipTo makes the second track current");

        fixture
            .playback_handle
            .remove_entry(entry.id.clone())
            .await
            .expect("the playing entry is removed");
        fixture
            .wait_for_state(|s| matches!(s, PlaybackState::Stopped))
            .await
            .expect("removing the currently-playing entry stops playback");
    })
    .await;
}

/// A release plays from the track named by its id.
#[tokio::test]
async fn play_release_starts_at_the_named_track() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let first = fixture.track_ids[0].clone();
        let third = fixture.track_ids[2].clone();
        fixture.library.play_track(&fixture.playback_handle, &first).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
            )
            .await
            .expect("the first track plays");
        let release_id = current_release_id(&fixture.playback_handle).await;

        let played = fixture
            .playback_handle
            .play_release(release_id, Some(third.clone()), false)
            .await
            .expect("the play is answered");
        assert_eq!(played, bae_playback::PlayOutcome::Playing);

        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == third),
            )
            .await
            .expect("the named track plays");
    })
    .await;
}

/// A track the release does not have — an edit removed it after the caller
/// read it — starts nothing, since some other track of the release is not what
/// was asked for, and the caller is told the track to start from is gone.
#[tokio::test]
async fn play_release_from_a_track_it_does_not_have_plays_nothing() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let third = fixture.track_ids[2].clone();
        fixture.library.play_track(&fixture.playback_handle, &third).await;
        fixture
            .wait_for_state(
                |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == third),
            )
            .await
            .expect("the third track plays");
        let release_id = current_release_id(&fixture.playback_handle).await;
        let before = (
            fixture.playback_handle.queue_value().await.expect("queue value"),
            fixture.playback_handle.queue_upcoming().await.expect("queue upcoming"),
        );

        let played = fixture
            .playback_handle
            .play_release(
                release_id,
                Some("7a4c2c2e-5d0b-4f55-9c1b-0f2f6b7f3a11".to_string()),
                false,
            )
            .await
            .expect("the play is answered");

        assert_eq!(played, bae_playback::PlayOutcome::StartMissing);
        // Starting a track emits its Loading while the command is handled.
        let events = fixture.settled_events().await;
        let other_track: Vec<_> = states_in(&events)
            .into_iter()
            .filter(|s| s.track_id().is_some_and(|id| id != third))
            .collect();
        assert!(other_track.is_empty(), "no other track starts: {other_track:?}");
        let after = (
            fixture.playback_handle.queue_value().await.expect("queue value"),
            fixture.playback_handle.queue_upcoming().await.expect("queue upcoming"),
        );
        assert_eq!(after, before, "the queue is left as it was");
    })
    .await;
}

/// A deletion of tracks, both branches. Two releases share one library so
/// the current track (release A) and a preloaded next (release B) can be deleted
/// independently: deleting B clears the preloaded next and purges its queued
/// track while A keeps playing; deleting A deletes the current track and stops.
/// Deleting B also races the event against B's own byte fill, which finds the
/// release's file rows gone: either order has to leave A playing.
#[tokio::test]
async fn tracks_deleted_clears_a_preloaded_next_then_stops_on_the_current() {
    let lib = restore_test_library().await;
    let first = lib.track_ids[0].clone();
    let a_release_id = lib
        .library
        .records()
        .get_releases_for_album(
            &bae_views::test_fixtures::listed_albums(lib.library.store()).await[0].id,
        )
        .await
        .unwrap()[0]
        .id
        .clone();
    let (b_release_id, b_tracks, _b_source) = import_second_release(&lib).await;
    let b_first = b_tracks[0].clone();

    let (handle, _capture_rx, audio_clock) = start_capture_service(&lib.library).await;
    let mut progress = handle.subscribe_progress();

    lib.library.play_track(&handle, &first).await;
    wait_for_state_on(
        &mut progress,
        |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == first),
    )
    .await
    .expect("release A starts playing");

    // Queue B's first track as the preloaded next.
    handle.add_next(vec![b_first.clone()]).await.expect("add_next succeeds");
    let queued = handle.queue_value().await.expect("queue value");
    assert!(
        queued.manual.iter().any(|e| e.track_id == b_first),
        "B's track is queued as the next up"
    );

    // Delete B: current (A) survives, the preloaded next (B) is cleared and its
    // queued entry purged — no stop. A read sent after the deletion returns
    // sees it applied.
    lib.library.manager().delete_release(&b_release_id).await.expect("delete release B");
    let after = handle.queue_value().await.expect("queue value");
    assert!(
        !after.manual.iter().any(|e| e.track_id == b_first),
        "the deleted release's queued track is purged"
    );
    let still_playing = wait_for_track_position(&handle, &audio_clock, &mut progress, &first).await;
    assert!(
        still_playing.is_some(),
        "deleting only the preloaded-next release leaves the current track playing"
    );

    // Delete A: the current track is deleted → playback stops.
    lib.library.manager().delete_release(&a_release_id).await.expect("delete release A");
    wait_for_state_on(&mut progress, |s| matches!(s, PlaybackState::Stopped))
        .await
        .expect("deleting the current track's release stops playback");

    handle.stop();
}
