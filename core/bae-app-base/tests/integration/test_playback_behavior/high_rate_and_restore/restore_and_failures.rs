use crate::test_playback_behavior::fixtures::*;
use crate::test_playback_behavior::support::*;

/// A restart takes up the queue where it stood: the lane's shuffled order,
/// Up Next, and the track playing, resumed paused. The order lives in the
/// queue tables, so nothing shuffles it again.
#[tokio::test]
async fn test_restart_resumes_the_stored_queue_in_its_order() {
    let lib = restore_test_library().await;
    let release_id = bae_playback::tables::track_display(lib.library.store(), &lib.track_ids[0])
        .await
        .unwrap()
        .expect("the imported track")
        .release_id;

    let (handle, _capture_rx, _audio_clock) = start_capture_service(&lib.library).await;
    let mut progress_rx = handle.subscribe_progress();
    let played = handle.play_release(release_id, None, true).await.expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);
    let playing =
        wait_for_state_on(&mut progress_rx, |s| matches!(s, PlaybackState::Playing { .. }))
            .await
            .expect("the shuffled release plays");
    handle.add_to_queue(vec![lib.track_ids[0].clone()]).await.expect("add_to_queue succeeds");
    handle.pause();
    let before = handle.queue_value().await.expect("queue value");
    let order = handle.queue_upcoming().await.expect("queue upcoming");
    assert!(before.status.shuffled && before.status.context.is_some());
    handle.shutdown().await;

    let (handle, _capture_rx, _audio_clock) = start_capture_service(&lib.library).await;
    let mut progress_rx = handle.subscribe_progress();
    let playing_id = playing.track_id().expect("a playing track").to_string();
    wait_for_state_on(
        &mut progress_rx,
        |s| matches!(s, PlaybackState::Paused { track, .. } if track.track_id == playing_id),
    )
    .await
    .expect("the playing track resumes paused");
    assert_eq!(
        handle.queue_value().await.expect("queue value"),
        before,
        "the restarted queue is the one that was playing"
    );
    assert_eq!(handle.queue_upcoming().await.expect("queue upcoming"), order, "in its order");

    handle.stop();
}

/// Seeking a preview while paused must emit a PreviewPositionUpdate even
/// though no position ticks fire in the paused state. Without this explicit
/// emission, the progress NSView stays stuck at the old position until the
/// user resumes.
///
/// Regression test for the preview dual-sink fix: if someone removes the
/// inline emit in handle_preview_seek, this test fails.
#[tokio::test]
async fn test_preview_seek_while_paused_emits_position_update() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let preview_path = fixture.album_dir.join("01 Test Track 1.flac");

        // Start preview — wait for it to reach Playing state.
        fixture
            .playback_handle
            .preview_play(bae_track_audio::PreviewTarget::whole_file(preview_path));
        let saw_playing =
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(
                    event,
                    PlaybackProgress::PreviewStateChanged(
                        bae_playback::PreviewState::Playing { .. }
                    )
                )
                .then_some(())
            })
            .await;
        assert!(saw_playing.is_some(), "preview should reach Playing state");

        // Pause — wait for Paused state.
        fixture.playback_handle.preview_set_paused(true);
        let saw_paused =
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(
                    event,
                    PlaybackProgress::PreviewStateChanged(
                        bae_playback::PreviewState::Paused { .. }
                    )
                )
                .then_some(())
            })
            .await;
        assert!(saw_paused.is_some(), "preview should reach Paused state");

        // Seek to the middle of the file while paused. No ticks fire in the
        // paused state, so the only way the NSView learns the new position is
        // the explicit emit in handle_preview_seek.
        fixture.playback_handle.preview_seek_by_ratio(0.5);

        let saw_position_update =
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                match event {
                    PlaybackProgress::PreviewPositionUpdate { position_ms, .. } => {
                        Some(position_ms)
                    }
                    _ => None,
                }
            })
            .await;

        assert!(
            saw_position_update.is_some(),
            "seek-while-paused should emit PreviewPositionUpdate"
        );

        fixture.playback_handle.preview_stop();
    })
    .await;
}
