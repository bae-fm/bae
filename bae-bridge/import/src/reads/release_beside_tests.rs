//! The release an arrow key picks in the import list.

use super::{extend_beside, release_beside};
use crate::reads::test_support::watched;
use bae_import::test_fixtures::scanned::scanned_candidates;
use bae_import::{
    CandidateKey, FolderReleaseDecisionKey, ImportListFolds, ImportListOrder, ImportListRequest,
    ImportListView, RelativeFolder,
};
use bae_store::test_fixtures::kept_store::KeptSeeds;

/// The releases the list shows by path ascending: `A`, the group `Box`'s header, `Box/1`,
/// `Box/2` and `C`, at the positions 0 to 4.
const RELEASES: [&str; 4] = ["A", "Box/1", "Box/2", "C"];

/// The library every test here reads: [`RELEASES`] as a scan stored them. Raise `version` when
/// the scan stores different rows.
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

/// A test's own copy of [`SCANNED`], and the folder that holds the copy.
async fn library() -> (bae_store::Store, bae_util::test_files::TestFolder) {
    SCANNED.seeded_copy(RELEASES.len() as u64).await
}

fn key(name: &str) -> CandidateKey {
    CandidateKey::folder(&watched().join(name))
}

fn ordered(order: ImportListOrder) -> ImportListRequest {
    ImportListRequest::from(ImportListView { order, ..ImportListView::default() })
}

/// The list by path ascending with every group open.
fn open() -> ImportListRequest {
    ordered(ImportListOrder::PathAscending)
}

/// The list by path ascending with `Box` folded: `A`, the header and `C`.
fn folded() -> ImportListRequest {
    let group = FolderReleaseDecisionKey {
        watched_folder_path: watched(),
        relative_folder: RelativeFolder::test("Box"),
    };
    ImportListRequest { folds: ImportListFolds::Only([group].into()), ..open() }
}

/// The key and position of the release the list `request` shows beside `names`.
async fn beside(
    store: &bae_store::Store,
    request: ImportListRequest,
    names: &[&str],
    top: u64,
    upward: bool,
) -> Option<(Vec<u8>, u64)> {
    let keys: Vec<_> = names.iter().map(|name| key(name)).collect();
    store
        .read(move |sql| release_beside(&sql, &request, &keys, top, upward))
        .await
        .unwrap()
        .map(|release| (release.candidate_key, release.position))
}

fn at(name: &str, position: u64) -> Option<(Vec<u8>, u64)> {
    Some((key(name).into(), position))
}

#[tokio::test]
async fn a_key_moves_down_and_up_past_a_folded_groups_header() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, folded(), &["A"], 0, false).await, at("C", 2));
    assert_eq!(beside(&store, folded(), &["C"], 0, true).await, at("A", 0));
}

#[tokio::test]
async fn the_release_at_the_end_of_the_list_answers_itself() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, open(), &["C"], 0, false).await, at("C", 4));
    assert_eq!(beside(&store, open(), &["A"], 0, true).await, at("A", 0));
}

#[tokio::test]
async fn several_keys_start_at_the_last_going_down_and_the_first_going_up() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, open(), &["A", "Box/2"], 0, false).await, at("C", 4));
    assert_eq!(beside(&store, open(), &["Box/1", "C"], 0, true).await, at("A", 0));
}

#[tokio::test]
async fn a_key_the_list_does_not_show_starts_at_the_top() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, open(), &["Nowhere"], 1, false).await, at("Box/1", 2));
    assert_eq!(beside(&store, open(), &["Nowhere"], 1, true).await, at("Box/1", 2));
}

#[tokio::test]
async fn no_keys_start_at_the_top() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, open(), &[], 0, false).await, at("A", 0));
    assert_eq!(beside(&store, open(), &[], 0, true).await, at("A", 0));
}

#[tokio::test]
async fn a_top_past_the_end_answers_no_release() {
    let (store, _temp) = library().await;
    assert_eq!(beside(&store, open(), &[], 5, false).await, None);
    assert_eq!(beside(&store, open(), &[], 5, true).await, None);
}

/// The release, the range and the release left behind that a Shift press of an arrow key reads
/// from `from`, with `anchor` the release picked last without Shift, in the open list.
async fn extended(
    store: &bae_store::Store,
    from: &str,
    anchor: &str,
    top: u64,
    upward: bool,
) -> (Vec<u8>, Vec<Vec<u8>>, Option<Vec<u8>>) {
    let (request, from, anchor) = (open(), [key(from)], key(anchor));
    let found = store
        .read(move |sql| extend_beside(&sql, &request, &from, Some(anchor), top, upward))
        .await
        .unwrap()
        .expect("the list has releases");
    (found.release.candidate_key, found.range, found.left)
}

fn keys(names: &[&str]) -> Vec<Vec<u8>> {
    names.iter().map(|name| key(name).into()).collect()
}

fn one(name: &str) -> Vec<u8> {
    key(name).into()
}

#[tokio::test]
async fn a_range_grows_from_the_anchor_to_the_release_picked() {
    let (store, _temp) = library().await;
    let found = extended(&store, "Box/1", "A", 0, false).await;
    assert_eq!(found, (one("Box/2"), keys(&["A", "Box/1", "Box/2"]), None));
}

#[tokio::test]
async fn a_press_back_toward_the_anchor_leaves_the_release_picked_last() {
    let (store, _temp) = library().await;
    let found = extended(&store, "Box/2", "A", 0, true).await;
    assert_eq!(found, (one("Box/1"), keys(&["A", "Box/1"]), Some(one("Box/2"))));
}

#[tokio::test]
async fn an_anchor_the_list_does_not_show_leaves_no_release() {
    let (store, _temp) = library().await;
    let found = extended(&store, "Box/1", "Nowhere", 0, false).await;
    assert_eq!(found, (one("Box/2"), keys(&["Box/2"]), None));
}

#[tokio::test]
async fn a_release_picked_last_that_the_list_does_not_show_is_not_left_behind() {
    let (store, _temp) = library().await;
    let found = extended(&store, "Nowhere", "A", 2, false).await;
    assert_eq!(found, (one("Box/1"), keys(&["A", "Box/1"]), None));
}

#[tokio::test]
async fn a_shift_keys_read_is_one_statement() {
    let (store, _temp) = library().await;
    let log = store.record_statements_for_test().await.unwrap();
    extended(&store, "Box/1", "A", 0, false).await;
    assert_eq!(log.take().len(), 1);
}

/// Reads the release beside one of the list in `order`, which takes one statement.
async fn assert_one_statement(order: ImportListOrder) {
    let (store, _temp) = library().await;
    let log = store.record_statements_for_test().await.unwrap();
    beside(&store, ordered(order), &["A"], 0, false).await.expect("the list has releases");
    assert_eq!(log.take().len(), 1);
}

#[tokio::test]
async fn a_read_is_one_statement_newest_first() {
    assert_one_statement(ImportListOrder::NewestFirst).await;
}

#[tokio::test]
async fn a_read_is_one_statement_oldest_first() {
    assert_one_statement(ImportListOrder::OldestFirst).await;
}

#[tokio::test]
async fn a_read_is_one_statement_by_path_ascending() {
    assert_one_statement(ImportListOrder::PathAscending).await;
}

#[tokio::test]
async fn a_read_is_one_statement_by_path_descending() {
    assert_one_statement(ImportListOrder::PathDescending).await;
}
