use crate::test_playback_behavior::support::*;

/// Wait until none of playback's changes is on its way, then read the state in
/// the row the screens read.
async fn settled_state(fixture: &PlaybackTestFixture) -> PlaybackState {
    let store = fixture.library.store();
    tokio::time::timeout(HANG_GUARD, store.undelivered_changes().none_left())
        .await
        .expect("playback settles");
    bae_playback::tables::now_playing(store).await.expect("the playback row reads").state
}

#[tokio::test]
async fn a_play_a_pause_and_a_resume_each_settle_once_the_row_says_so() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let track_id = fixture.track_ids[0].clone();

        fixture.library.play_track(&fixture.playback_handle, &track_id).await;
        let played = settled_state(fixture).await;
        assert!(matches!(played, PlaybackState::Playing { .. }), "after a play: {played:?}");

        fixture.playback_handle.pause();
        let paused = settled_state(fixture).await;
        assert!(matches!(paused, PlaybackState::Paused { .. }), "after a pause: {paused:?}");

        fixture.playback_handle.resume();
        let resumed = settled_state(fixture).await;
        assert!(matches!(resumed, PlaybackState::Playing { .. }), "after a resume: {resumed:?}");
    })
    .await;
}
