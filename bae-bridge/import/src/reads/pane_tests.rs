//! The import pane's live reads of one candidate, as the apps follow them.

use super::{subscribe_head, subscribe_sheet_line_choices, subscribe_tracks, PaneRead};
use crate::reads::test_support::watched;
use crate::types::BridgeSheetLineId;
use bae_import::folder_scanner::{ScanItem, SheetBindingOffer, SheetBindingOption};
use bae_import::tables::ImportTables;
use bae_import::test_fixtures::mapping_files::{cue_sheet_text, scan, write_flac, write_mp3};
use bae_import::test_fixtures::scanned::scanned_candidates;
use bae_import::{CandidateKey, TrackAudition, TrackTableSide};
use bae_playback::tables::PlaybackNowRow;
use bae_playback::{PlaybackChange, PlaybackState, PlayingTrack, PreviewState};
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_track_audio::PreviewTarget;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// The releases in [`watched`], one track each.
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
            scanned_candidates(store, &watched(), names).await;
        })
    },
    seed_name: concat!(module_path!(), "::SCANNED"),
};

/// A test's own copy of [`SCANNED`], the key of each of its releases, and the
/// folder that holds the copy.
async fn scanned() -> (bae_store::Store, [CandidateKey; 2], TestFolder) {
    let (store, copy) = SCANNED.seeded_copy(RELEASES.len() as u64).await;
    let keys = RELEASES.map(|name| CandidateKey::folder(&watched().join(name)));
    (store, keys, copy)
}

/// The next value `read` delivers.
async fn next<Part, Id>(read: &mut PaneRead<Part, Id>) -> Option<Part>
where
    Part: Clone + PartialEq + Send + 'static,
    Id: Clone + PartialEq + Send + Sync + 'static,
{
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
    let mut playback = PlaybackNowRow::new(store.clone()).await.unwrap();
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

/// A change to playback that is not its preview, such as a track that plays,
/// leaves the track table's read alone.
#[tokio::test]
async fn a_track_that_plays_leaves_the_track_table_unmarked() {
    let (store, keys, _temp) = scanned().await;
    let mut playback = PlaybackNowRow::new(store.clone()).await.unwrap();
    let mut tracks = subscribe_tracks(&store);
    tracks.requests().set(Some(keys[0].clone())).unwrap();
    next(&mut tracks).await.expect("the draft has tracks");

    let track = PlayingTrack { track_id: "a-track".to_string(), duration_ms: None };
    let plays = PlaybackChange::State(PlaybackState::Playing { track });
    playback.apply(&plays).await.unwrap();

    assert!(!tracks.is_marked_for_rerun(), "the read reads only the preview of playback's row");
}

/// The import list with one more release, which `folder` holds, and the
/// release's key.
async fn scanned_with(folder: &TestFolder) -> (bae_store::Store, CandidateKey, TestFolder) {
    let (store, _, copy) = scanned().await;
    let tables = ImportTables::new(store.clone());
    let root = watched();
    let candidate = bae_import::FolderCandidate {
        path: root.join("sheet"),
        file_root: root.join("sheet"),
        name: "sheet".to_string(),
        files: scan(folder.path()),
        watched_folder_path: root.clone(),
        scope: bae_import::ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: bae_import::RelativeFolder::test("sheet"),
        grouping: None,
    };
    let key = CandidateKey::folder(&candidate.path);
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(&root, generation, &ScanItem::Valid(candidate)).await.unwrap();
    (store, key, copy)
}

/// The line `file_reference` of the sheet `disc.cue` of the release at `key`.
fn line(key: &CandidateKey, file_reference: &str) -> Option<BridgeSheetLineId> {
    Some(BridgeSheetLineId {
        candidate_key: key.clone().into(),
        sheet_id: "disc.cue".to_string(),
        file_reference: file_reference.to_string(),
    })
}

/// The file `name`, listed with `offer`.
fn listed(name: &str, offer: SheetBindingOffer) -> SheetBindingOption {
    SheetBindingOption { file_id: name.to_string(), name: name.to_string(), offer }
}

/// A sheet's line lists the folder's audio in the folder's order, and a line
/// that no sheet of the folder has lists none.
#[tokio::test]
async fn a_sheet_line_lists_the_folders_audio_it_can_play_from() {
    let folder = TestFolder::new();
    write_flac(&folder, "a.flac");
    write_flac(&folder, "b.flac");
    folder.write("disc.cue", cue_sheet_text("b.flac", 1));
    let (store, key, _temp) = scanned_with(&folder).await;

    let mut choices = subscribe_sheet_line_choices(&store);
    assert_eq!(next(&mut choices).await, None, "no line reads nothing");
    choices.requests().set(line(&key, "b.flac")).unwrap();
    let offered = ["a.flac", "b.flac"].map(|name| listed(name, SheetBindingOffer::Offered));
    assert_eq!(next(&mut choices).await, Some(offered.into()));
    choices.requests().set(line(&key, "c.flac")).unwrap();
    assert_eq!(next(&mut choices).await, None);
}

/// A sheet whose tracks start after its audio ends lists that audio as refused
/// for its times.
#[tokio::test]
async fn a_sheet_line_lists_audio_too_short_for_its_tracks_as_refused() {
    let folder = TestFolder::new();
    write_flac(&folder, "disc.flac");
    folder.write("disc.cue", cue_sheet_text("disc.flac", 7));
    let (store, key, _temp) = scanned_with(&folder).await;

    let mut choices = subscribe_sheet_line_choices(&store);
    choices.requests().set(line(&key, "disc.flac")).unwrap();
    let refused = listed("disc.flac", SheetBindingOffer::RefusedTiming);
    assert_eq!(next(&mut choices).await, Some(vec![refused]));
}

/// Audio in a format that bae cannot cut into tracks is listed as refused, with
/// the format's name.
#[tokio::test]
async fn a_sheet_line_lists_audio_bae_cannot_cut_as_refused() {
    let folder = TestFolder::new();
    write_mp3(&folder, "disc.mp3");
    folder.write("disc.cue", cue_sheet_text("disc.mp3", 1));
    let (store, key, _temp) = scanned_with(&folder).await;

    let mut choices = subscribe_sheet_line_choices(&store);
    choices.requests().set(line(&key, "disc.mp3")).unwrap();
    let refused = listed("disc.mp3", SheetBindingOffer::RefusedCodec { codec: "MP3".to_string() });
    assert_eq!(next(&mut choices).await, Some(vec![refused]));
}
