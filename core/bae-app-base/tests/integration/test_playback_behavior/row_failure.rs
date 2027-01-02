use crate::test_playback_behavior::support::*;
use bae_playback::{PlaybackProgress, PlaybackState};
use bae_util::test_channels::HANG_GUARD;

/// A volume and a mute that can't be written answer the failure and change
/// nothing that the slider or the next start reads, and the song plays on: the
/// track is still there to pause, and no playback error is told. Sabotage:
/// forward the failed write as a playback error, and the track stops.
#[tokio::test(flavor = "multi_thread")]
async fn a_volume_that_cannot_be_written_stops_no_song() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        let track = fixture.track_ids[0].clone();
        play_and_wait_on(
            &fixture.library,
            &fixture.playback_handle,
            &mut fixture.progress_rx,
            &track,
        )
        .await;
        let store = fixture.library.store();
        let before = bae_playback::tables::playback_level(store).await.unwrap();
        bae_playback::tables::fail_level_writes_for_test(fixture._temp_dir.path());

        let volume = fixture.playback_handle.set_volume(0.5).await;
        assert!(matches!(volume, Err(bae_playback::SetVolumeError::Level(_))), "{volume:?}");
        let mute = fixture.playback_handle.set_muted(true).await;
        assert!(matches!(mute, Err(bae_playback::SetVolumeError::Level(_))), "{mute:?}");
        assert_eq!(bae_playback::tables::playback_level(store).await.unwrap(), before);
        fixture.playback_handle.pause();

        let mut heard = Vec::new();
        let paused =
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                let paused = matches!(
                    event,
                    PlaybackProgress::StateChanged { state: PlaybackState::Paused { .. } }
                );
                heard.push(event);
                paused.then_some(())
            })
            .await;
        assert!(paused.is_some(), "the track did not play on: {heard:?}");
        assert!(
            !heard.iter().any(|event| matches!(event, PlaybackProgress::PlaybackError { .. })),
            "{heard:?}"
        );
    })
    .await;
}
