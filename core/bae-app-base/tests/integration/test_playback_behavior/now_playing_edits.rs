use crate::test_playback_behavior::support::*;

/// `fixture`'s playback playing its first track with the queue's context
/// holding the rest of the release, and that release's id.
async fn playing_first_track(fixture: &PlaybackTestFixture) -> String {
    let release_id =
        bae_playback::tables::track_display(fixture.library.store(), &fixture.track_ids[0])
            .await
            .unwrap()
            .expect("read the first track's release")
            .release_id;
    let mut progress = fixture.playback_handle.subscribe_progress();
    let played = fixture
        .playback_handle
        .play_release(release_id.clone(), Some(fixture.track_ids[0].clone()), false)
        .await
        .expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);
    bae_playback::test_capture::wait_until_playing(&mut progress, &fixture.track_ids[0]).await;
    release_id
}

/// While a track plays its positions move, and no playback value follows
/// them: a value is sent only when one changes.
#[tokio::test(flavor = "multi_thread")]
async fn a_playing_track_moves_its_positions_without_sending_a_value() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        playing_first_track(fixture).await;
        let track_id = fixture.track_ids[0].clone();
        let values = playback_values(fixture);
        let mut positions = fixture.playback_handle.subscribe_positions();
        let value = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("the playing value arrives")
            .expect("the playback values resolve");
        let PlaybackState::Playing { track } = &value.state else {
            panic!("the first value shows the track playing, not {:?}", value.state);
        };
        assert_eq!(track.track_id, track_id);

        let mut seen = Vec::new();
        while seen.len() < 3 {
            // The positions take each report before the progress feed shows it.
            play_report(&fixture.playback_handle, &fixture.audio_clock, &mut fixture.progress_rx)
                .await;
            let position = positions.positions().library;
            if let Some(position) = position.filter(|position| position.track_id == track_id) {
                seen.push(position.position_ms);
            }
        }
        assert!(
            seen.windows(2).all(|pair| pair[0] < pair[1]),
            "the position moves forward: {seen:?}"
        );
        // A volume change commits after those positions, so its value comes
        // after any value they would have sent: the next value must be it,
        // the first value with only the volume changed.
        fixture
            .playback_handle
            .set_volume(SENTINEL_VOLUME)
            .await
            .expect("playback stores the volume");
        let next = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("the volume's value arrives")
            .expect("the playback values resolve");
        let mut expected = value.clone();
        expected.volume = SENTINEL_VOLUME;
        assert_eq!(next, expected, "no playback value follows the positions");
    })
    .await;
}
