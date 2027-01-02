use super::*;
use crate::service::tests::*;

#[tokio::test]
async fn gapless_crossing_evicts_finished_track_file_buffer() {
    let (_home, mut service, _progress_rx) =
        seeded_playback_service(&[(LOADING_RELEASE, &[FINISHED_TRACK, INCOMING_TRACK])]).await;
    fill_test_release(&mut service, LOADING_RELEASE).await;

    let finished_buffer = create_sparse_buffer(1_024);
    let incoming_buffer = create_sparse_buffer(1_024);
    service.file_buffers.cache_for_test("finished-file", finished_buffer.clone());
    service.file_buffers.cache_for_test("incoming-file", incoming_buffer.clone());
    service.slot = active_slot(
        test_prepared_track_with_file(FINISHED_TRACK, "finished-file", finished_buffer.clone()),
        TrackPhase::Playing,
    );
    service.preloaded_next = Some(test_preloaded_next(
        test_prepared_track_with_file(INCOMING_TRACK, "incoming-file", incoming_buffer),
        PreloadedNextSource::Staged,
    ));

    service
        .handle_track_crossed(TrackCrossing {
            finished_fmt: Arc::new(TrackFmt::for_test(FINISHED_TRACK)),
            decode_error_count: 0,
            samples_decoded: 44_100,
            incoming_fmt: Arc::new(TrackFmt::for_test(INCOMING_TRACK)),
        })
        .await;

    assert!(!service.file_buffers.holds("finished-file"));
    assert!(service.file_buffers.holds("incoming-file"));
    assert!(finished_buffer.is_cancelled());
}

#[tokio::test]
async fn gapless_crossing_keeps_file_buffer_used_by_incoming_track() {
    let (_home, mut service, _progress_rx) =
        seeded_playback_service(&[(LOADING_RELEASE, &[FINISHED_TRACK, INCOMING_TRACK])]).await;
    fill_test_release(&mut service, LOADING_RELEASE).await;

    let shared_buffer = create_sparse_buffer(1_024);
    service.file_buffers.cache_for_test("shared-file", shared_buffer.clone());
    service.slot = active_slot(
        test_prepared_track_with_file(FINISHED_TRACK, "shared-file", shared_buffer.clone()),
        TrackPhase::Playing,
    );
    service.preloaded_next = Some(test_preloaded_next(
        test_prepared_track_with_file(INCOMING_TRACK, "shared-file", shared_buffer.clone()),
        PreloadedNextSource::Staged,
    ));

    service
        .handle_track_crossed(TrackCrossing {
            finished_fmt: Arc::new(TrackFmt::for_test(FINISHED_TRACK)),
            decode_error_count: 0,
            samples_decoded: 44_100,
            incoming_fmt: Arc::new(TrackFmt::for_test(INCOMING_TRACK)),
        })
        .await;

    assert!(service.file_buffers.holds("shared-file"));
    assert!(!shared_buffer.is_cancelled());
}

/// A side-pause phase resuming into `next`, with `resumes_at` as its countdown.
fn side_paused_slot(resumes_at: Option<time::UtcDateTime>) -> PlaybackSlot {
    side_paused_between("t", "next", resumes_at)
}

#[tokio::test]
async fn cancelling_a_running_countdown_keeps_the_pause_and_announces_it() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    service.slot = side_paused_slot(Some(countdown_deadline()));

    service.cancel_side_pause_countdown();

    assert_eq!(service.side_pause_countdown_deadline(), None);
    assert!(service.is_side_paused(), "the pause itself stays");
    let states = drained_states(&mut progress_rx);
    assert!(
        matches!(
            states.as_slice(),
            [PlaybackState::Paused {
                reason: PlaybackPauseReason::SideEnded(prompt),
                ..
            }] if prompt.countdown.is_none()
        ),
        "one side-pause state without a countdown, got {states:?}"
    );
}

#[tokio::test]
async fn cancelling_with_no_countdown_running_changes_nothing() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    service.slot = side_paused_slot(None);

    service.cancel_side_pause_countdown();

    assert!(service.is_side_paused());
    assert!(drained_states(&mut progress_rx).is_empty());
}

#[tokio::test]
async fn a_countdown_that_is_no_longer_running_does_not_resume() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    service.slot = side_paused_slot(None);

    service.side_pause_countdown_elapsed(countdown_deadline()).await;

    assert!(service.is_side_paused(), "a cancelled countdown leaves the pause");
    assert!(drained_states(&mut progress_rx).is_empty());
}

/// A track of `LOADING_RELEASE` that has played to its end, with the next one
/// preloaded and held, as another format or a side pause holds it.
async fn ended_before_a_held_track(
) -> (SeededStore, PlaybackService, crate::progress::ProgressReceiver) {
    let (home, mut service, progress_rx) =
        seeded_playback_service(&[(LOADING_RELEASE, &[FINISHED_TRACK, NEXT_TRACK])]).await;
    fill_test_release(&mut service, LOADING_RELEASE).await;
    service.slot = active_slot(
        test_prepared_track(FINISHED_TRACK, create_sparse_buffer(1_024)),
        TrackPhase::Completed,
    );
    let (_sink, stream, _) =
        bae_audio::track_stream::create_track_stream_pair_with_capacity(44_100, 2, 64);
    service.preloaded_next = Some(test_preloaded_next(
        test_prepared_track(NEXT_TRACK, create_sparse_buffer(1_024)),
        PreloadedNextSource::Held(stream),
    ));
    (home, service, progress_rx)
}

/// With the next track preloaded and held, a repeat mode set after the preload
/// counts at the track's end: the track plays again. Sabotage: play the
/// preloaded track without reading the mode, and the next one loads.
#[tokio::test]
async fn a_repeat_set_after_the_preload_replays_the_track_at_its_end() {
    let (_home, mut service, mut progress_rx) = ended_before_a_held_track().await;
    service.apply_repeat_mode(RepeatMode::Track).await.expect("the repeat mode is written");
    drained_states(&mut progress_rx);

    service.handle_auto_advance(FINISHED_TRACK.to_string()).await;

    let states = drained_states(&mut progress_rx);
    let first = states.first().and_then(PlaybackState::track_id);
    assert_eq!(first, Some(FINISHED_TRACK), "{states:?}");
}

/// A repeat mode that can't be read at a track's end stops playback with the
/// error: nothing is known to follow.
#[tokio::test]
async fn a_failed_read_of_the_repeat_mode_at_a_track_end_stops_playback() {
    let (home, mut service, mut progress_rx) = ended_before_a_held_track().await;
    crate::tables::lose_queue_row_for_test(home.directory());

    service.handle_auto_advance(FINISHED_TRACK.to_string()).await;

    assert!(matches!(service.slot, PlaybackSlot::Stopped), "playback stops");
    assert!(drained_a_playback_error(&mut progress_rx), "the failure reaches the person");
}

/// A repeat mode that can't be read as the next track preloads preloads
/// nothing, and the track that plays goes on.
#[tokio::test]
async fn a_failed_read_of_the_repeat_mode_preloads_nothing() {
    let (home, mut service, mut progress_rx) = ended_before_a_held_track().await;
    service.slot = active_slot(
        test_prepared_track(FINISHED_TRACK, create_sparse_buffer(1_024)),
        TrackPhase::Playing,
    );
    crate::tables::lose_queue_row_for_test(home.directory());

    service.preload_next_track(NEXT_TRACK).await;

    assert!(service.preloaded_next.is_none());
    assert_eq!(service.current_track_id(), Some(FINISHED_TRACK));
    assert!(!drained_a_playback_error(&mut progress_rx), "the track plays on");
}
