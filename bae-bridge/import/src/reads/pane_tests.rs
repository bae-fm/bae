//! The import pane's live reads of one candidate, as the apps follow them.

use super::{subscribe_head, subscribe_tracks, PaneRead};
use bae_import::test_fixtures::scanned::scanned_candidates;
use bae_import::{CandidateKey, TrackAudition, TrackTableSide};
use bae_playback::tables::PlaybackNowRow;
use bae_playback::{PlaybackChange, PreviewState};
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_track_audio::PreviewTarget;
use bae_util::test_channels::HANG_GUARD;
use std::path::Path;

/// The watched folder the tests' library scanned. The scan stores rows and no
/// test reads the disk, so no folder is at this path.
const WATCHED: &str = "/watched";

/// The releases in [`WATCHED`], one track each.
const RELEASES: [&str; 2] = ["first", "second"];

/// The library every test here reads: [`RELEASES`] as a scan stored them.
/// Raise `version` when the scan stores different rows.
static SCANNED: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: 1,
    sizes: &[RELEASES.len() as u64],
    seed: |store, _, start, end| {
        Box::pin(async move {
            let names = &RELEASES[start as usize..end as usize];
            scanned_candidates(store, Path::new(WATCHED), names).await;
        })
    },
    seed_name: concat!(module_path!(), "::SCANNED"),
};

/// A test's own copy of [`SCANNED`], the key of each of its releases, and the
/// folder that holds the copy.
async fn scanned() -> (bae_store::Store, [CandidateKey; 2], bae_util::test_files::TestFolder) {
    let (store, copy) = SCANNED.seeded_copy(RELEASES.len() as u64).await;
    let keys = RELEASES.map(|name| CandidateKey::folder(&Path::new(WATCHED).join(name)));
    (store, keys, copy)
}

/// The next value `read` delivers.
async fn next<Part: Clone + PartialEq + Send + 'static>(read: &mut PaneRead<Part>) -> Option<Part> {
    tokio::time::timeout(HANG_GUARD, read.next_inline())
        .await
        .expect("the pane's read delivers a value")
        .expect("the query stays open")
        .result
        .expect("the pane reads")
}

/// Each track row's audition target and whether it is marked as previewing.
fn auditions(sides: &[TrackTableSide]) -> Vec<(PreviewTarget, bool)> {
    sides
        .iter()
        .flat_map(TrackTableSide::rows)
        .map(|row| match &row.audition {
            TrackAudition::Preview(audition) => (audition.target.clone(), audition.previewing),
            other => panic!("a folder's row previews its file, got {other:?}"),
        })
        .collect()
}

/// The pane's read moves between candidates on one subscription: each value
/// answers the key set last, and no key reads nothing.
#[tokio::test]
async fn the_head_moves_between_candidates_on_one_subscription() {
    let (store, keys, _temp) = scanned().await;
    let mut head = subscribe_head(&store);
    let requests = head.requests();
    assert!(next(&mut head).await.is_none(), "no key reads nothing");

    for (key, name) in keys.iter().zip(RELEASES) {
        requests.set(Some(key.clone())).unwrap();
        let shown = next(&mut head).await.expect("the candidate reads");
        assert_eq!(shown.candidate.name, name);
    }

    requests.set(None).unwrap();
    assert!(next(&mut head).await.is_none());
}

/// The track table marks the one row whose stretch of audio the preview player
/// holds, playing or paused, and none once the preview ends.
#[tokio::test]
async fn the_track_table_marks_the_row_the_preview_player_holds() {
    let (store, keys, _temp) = scanned().await;
    let playback = PlaybackNowRow::new(store.clone());
    let mut tracks = subscribe_tracks(&store);
    tracks.requests().set(Some(keys[0].clone())).unwrap();
    let rows = auditions(&next(&mut tracks).await.expect("the draft has tracks"));
    assert!(rows.iter().all(|(_, previewing)| !previewing), "nothing previews yet");
    let (target, _) = rows.first().expect("the folder has a track").clone();
    let marked: Vec<_> = rows.iter().map(|(row, _)| (row.clone(), *row == target)).collect();

    let playing = PreviewState::Playing { target: target.clone(), duration_ms: 1_000 };
    playback.apply(&PlaybackChange::Preview(playing)).await.unwrap();
    assert_eq!(auditions(&next(&mut tracks).await.expect("listed")), marked);

    // A pause leaves every row as playing marked it, so the open read has no
    // new value to send, and a read opened now marks the same row.
    let paused = PreviewState::Paused { target, duration_ms: 1_000 };
    playback.apply(&PlaybackChange::Preview(paused)).await.unwrap();
    let mut opened = subscribe_tracks(&store);
    opened.requests().set(Some(keys[0].clone())).unwrap();
    assert_eq!(auditions(&next(&mut opened).await.expect("listed")), marked);

    playback.apply(&PlaybackChange::Preview(PreviewState::Idle)).await.unwrap();
    assert_eq!(auditions(&next(&mut tracks).await.expect("listed")), rows);
}

/// A change to playback that is not its preview, such as the volume, leaves the
/// track table's read alone.
#[tokio::test]
async fn a_volume_change_leaves_the_track_table_unmarked() {
    let (store, keys, _temp) = scanned().await;
    let mut tracks = subscribe_tracks(&store);
    tracks.requests().set(Some(keys[0].clone())).unwrap();
    next(&mut tracks).await.expect("the draft has tracks");

    PlaybackNowRow::new(store.clone()).apply(&PlaybackChange::Volume(0.5)).await.unwrap();

    assert!(!tracks.is_marked_for_rerun(), "the read reads only the preview of playback's row");
}
