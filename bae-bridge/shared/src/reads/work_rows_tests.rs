//! A track as a list that marks the current track shows it.

use super::*;
use bae_app_base::test_libraries::storage_library;
use bae_playback::tables::PlaybackNowRow;
use bae_playback::{
    LoadingTrack, PlaybackChange, PlaybackPauseReason, PlaybackState, PlayingTrack,
};
use bae_store::Store;
use bae_util::test_ids::test_uuid;

/// Each track's id with its row's mark, in track id order.
async fn marks(store: &Store) -> Vec<(String, Option<crate::BridgeCurrentTrackState>)> {
    let rows = store.read_rows(EveryTrackListRowParams {}).await.unwrap();
    rows.into_iter()
        .map(|row| {
            let row = row.listed.record().unwrap();
            (row.track.track_id, row.current)
        })
        .collect()
}

/// The row of the track playback names carries its state, through each
/// change of track and state, and no other row carries one.
#[tokio::test]
async fn the_current_tracks_row_carries_its_state_and_no_other_row_does() {
    use crate::BridgeCurrentTrackState::{Loading, Paused, Playing};
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let mut tracks = [test_uuid("mark-first"), test_uuid("mark-second")];
    tracks.sort();
    let [first, second] = tracks.clone();
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("mark-album"), "Marks"),
        &test_uuid("mark-release"),
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    let store = library.store();
    let playback = PlaybackNowRow::new(store.clone());
    let playing =
        |track_id: &String| PlayingTrack { track_id: track_id.clone(), duration_ms: None };

    assert_eq!(marks(store).await, [(first.clone(), None), (second.clone(), None)]);
    for (state, expected) in [
        (
            PlaybackState::Loading {
                track: LoadingTrack::Unprepared(first.clone()),
                waits_on_storage: false,
            },
            [Some(Loading), None],
        ),
        (PlaybackState::Playing { track: playing(&first) }, [Some(Playing), None]),
        (PlaybackState::Playing { track: playing(&second) }, [None, Some(Playing)]),
        (
            PlaybackState::Paused { track: playing(&second), reason: PlaybackPauseReason::Manual },
            [None, Some(Paused)],
        ),
        (PlaybackState::Stopped, [None, None]),
    ] {
        playback.apply(&PlaybackChange::State(state.clone())).await.unwrap();
        let [on_first, on_second] = expected;
        assert_eq!(
            marks(store).await,
            [(first.clone(), on_first), (second.clone(), on_second)],
            "{state:?}"
        );
    }
    library.manager().close().await.unwrap();
}
