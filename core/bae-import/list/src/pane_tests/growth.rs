//! The work of the pane's reads grows no faster than the folder they read, and
//! stays as it is as the library gets other folders.

use super::reruns::album;
use super::*;

/// The SQLite steps of each of the pane's reads of a folder of `tracks` audio
/// files whose draft keeps the first `kept`, beside `others` folders of twelve.
async fn steps_of(tracks: u64, kept: usize, others: u64) -> Vec<(&'static str, usize)> {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let (item, key) = album(root, "shown", tracks, 1, 0);
    tables.save_folder_scan_item(root, generation, &item).await.unwrap();
    for other in 1..=others {
        let (item, _) = album(root, &format!("other {other}"), 12, 1, other);
        tables.save_folder_scan_item(root, generation, &item).await.unwrap();
    }
    let ScanItem::Valid(candidate) = &item else { unreachable!("album makes a candidate") };
    let mut draft = bae_import_base::pane::blank_candidate_draft(&candidate.files);
    draft.tracks.truncate(kept);
    tables.replace_draft_for_test(&candidate.files.content_hash(), &draft).await;

    let counter = db.track_work_for_test().await.unwrap();
    vec![
        ("head", steps::<PaneHeadParams, _>(&db, &counter, &key).await),
        ("summary", steps::<PaneSummaryParams, _>(&db, &counter, &key).await),
        ("tracks", steps::<PaneTracksParams, _>(&db, &counter, &key).await),
        ("unplayed files", steps::<PaneUnplayedFilesParams, _>(&db, &counter, &key).await),
        ("album artists", steps::<PaneAlbumArtistsParams, _>(&db, &counter, &key).await),
        ("images", steps::<PaneImagesParams, _>(&db, &counter, &key).await),
        ("filed album", steps::<PaneFiledAlbumParams, _>(&db, &counter, &key).await),
        ("left-out audio", steps::<PaneLeftOutParams, _>(&db, &counter, &key).await),
    ]
}

/// The steps one run of the read `Q` of the candidate at `key` takes.
async fn steps<Q, Row>(
    db: &bae_store::Store,
    counter: &coven::WorkCounter,
    key: &bae_import_base::CandidateKey,
) -> usize
where
    Q: coven::LiveReads<Rows = Vec<Row>> + for<'k> From<&'k Option<bae_import_base::CandidateKey>>,
{
    counter.take();
    let mut live =
        crate::pane::follow_candidate::<Q, _>(db, Some(key.clone()), |rows| Ok(rows.len()));
    live.next_inline().await.expect("the query stays open").result.unwrap();
    counter.take().app_read_steps
}

/// Asserts that no read's steps in `after` are more than `times` its steps in
/// `before`, with 1,000 steps that a read may take to start.
fn assert_grew_at_most(
    times: usize,
    before: &[(&'static str, usize)],
    after: &[(&'static str, usize)],
) {
    let grew: Vec<_> = before
        .iter()
        .zip(after)
        .filter(|((_, before), (_, after))| *after > times * before + 1_000)
        .collect();
    assert!(grew.is_empty(), "these reads took too many more steps: {grew:?}");
}

/// Four times the tracks take each read at most six times the steps, where work
/// that grows with their square would take it sixteen.
#[tokio::test]
async fn the_pane_s_reads_grow_with_the_tracks_the_draft_keeps() {
    let (few, many) = tokio::join!(steps_of(40, 40, 0), steps_of(160, 160, 0));
    assert_grew_at_most(6, &few, &many);
}

/// The audio a draft leaves out costs each read no more than the audio it keeps.
#[tokio::test]
async fn the_pane_s_reads_grow_with_the_audio_the_draft_leaves_out() {
    let (few, many) = tokio::join!(steps_of(40, 1, 0), steps_of(160, 1, 0));
    assert_grew_at_most(6, &few, &many);
}

/// Other folders of the library cost the reads of one folder nothing.
#[tokio::test]
async fn other_folders_leave_the_pane_s_reads_work_as_it_is() {
    let (alone, among) = tokio::join!(steps_of(12, 12, 1), steps_of(12, 12, 40));
    assert_grew_at_most(1, &alone, &among);
}
