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

/// The marks of an album's two rows, `[first, second]` in track id order,
/// once playback applies in turn the states that `states` make of the two
/// tracks.
async fn marks_after(
    states: impl FnOnce(&[String; 2]) -> Vec<PlaybackState>,
) -> [Option<crate::BridgeCurrentTrackState>; 2] {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let mut tracks = [test_uuid("mark-first"), test_uuid("mark-second")];
    tracks.sort();
    let [first, second] = &tracks;
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("mark-album"), "Marks"),
        &test_uuid("mark-release"),
        &[(first, "First"), (second, "Second")],
    )
    .await;
    let store = library.store();
    let mut playback = PlaybackNowRow::new(store.clone()).await.unwrap();
    for state in states(&tracks) {
        playback.apply(&PlaybackChange::State(state)).await.unwrap();
    }
    let read = marks(store).await;
    library.manager().close().await.unwrap();
    let ids: Vec<&String> = read.iter().map(|(id, _)| id).collect();
    assert_eq!(ids, [first, second], "one row for each track, in track id order");
    let [(_, on_first), (_, on_second)] = <[_; 2]>::try_from(read).unwrap();
    [on_first, on_second]
}

fn playing(track_id: &str) -> PlayingTrack {
    PlayingTrack { track_id: track_id.to_string(), duration_ms: None }
}

/// While playback is stopped, no row carries a mark.
#[tokio::test]
async fn no_row_carries_a_mark_while_stopped() {
    let marks = marks_after(|_| vec![]).await;
    assert_eq!(marks, [None, None]);
}

/// The row of the track that loads carries loading.
#[tokio::test]
async fn the_loading_tracks_row_carries_loading() {
    let marks = marks_after(|[first, _]| {
        vec![PlaybackState::Loading {
            track: LoadingTrack::Unprepared(first.clone()),
            waits_on_storage: false,
        }]
    })
    .await;
    assert_eq!(marks, [Some(crate::BridgeCurrentTrackState::Loading), None]);
}

/// The row of the track that plays carries playing.
#[tokio::test]
async fn the_playing_tracks_row_carries_playing() {
    let marks =
        marks_after(|[first, _]| vec![PlaybackState::Playing { track: playing(first) }]).await;
    assert_eq!(marks, [Some(crate::BridgeCurrentTrackState::Playing), None]);
}

/// When playback moves to the next track, the mark moves with it: the row of
/// the track it left carries none.
#[tokio::test]
async fn the_mark_moves_to_the_next_track() {
    let marks = marks_after(|[first, second]| {
        vec![
            PlaybackState::Playing { track: playing(first) },
            PlaybackState::Playing { track: playing(second) },
        ]
    })
    .await;
    assert_eq!(marks, [None, Some(crate::BridgeCurrentTrackState::Playing)]);
}

/// The row of the paused track carries paused.
#[tokio::test]
async fn the_paused_tracks_row_carries_paused() {
    let marks = marks_after(|[_, second]| {
        vec![PlaybackState::Paused { track: playing(second), reason: PlaybackPauseReason::Manual }]
    })
    .await;
    assert_eq!(marks, [None, Some(crate::BridgeCurrentTrackState::Paused)]);
}

/// Once playback stops, no row carries a mark.
#[tokio::test]
async fn no_row_carries_a_mark_once_playback_stops() {
    let marks = marks_after(|[first, _]| {
        vec![PlaybackState::Playing { track: playing(first) }, PlaybackState::Stopped]
    })
    .await;
    assert_eq!(marks, [None, None]);
}
