//! Select All, the run between two releases, the one typed text names, and
//! where a release sits.

use super::{keys_between, position_of, release_typed, shown_keys};
use crate::reads::test_support::done_with_two_uploading;
use bae_import::import_list::tests::{ordered, view};
use bae_import::tables::test_library::{Library, Write};
use bae_import::{CandidateKey, ImportListOrder, ImportListRequest, ImportListView, TriageTab};

/// Every release the list `list` shows.
async fn all(lib: &Library, list: ImportListRequest) -> Vec<CandidateKey> {
    lib.db.read(move |sql| shown_keys(&sql, &list)).await.unwrap()
}

/// The releases the list `list` shows from the one at `from` to the one at
/// `to`.
async fn between(
    lib: &Library,
    list: &ImportListRequest,
    from: &str,
    to: &str,
) -> Vec<CandidateKey> {
    let (list, from, to) = (list.clone(), lib.key(from), lib.key(to));
    lib.db.read(move |sql| keys_between(&sql, &list, &from, &to)).await.unwrap()
}

/// Where the list `list` shows the release at `display_path`.
async fn position(lib: &Library, list: &ImportListRequest, display_path: &str) -> Option<u64> {
    let (list, key) = (list.clone(), lib.key(display_path));
    lib.db.read(move |sql| position_of(&sql, &list, &key)).await.unwrap()
}

/// Select All takes every release the list shows and no header.
#[tokio::test]
async fn select_all_takes_every_release_the_list_shows() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("A") + lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("C")).await;
    let mut shown = all(&lib, ImportListRequest::of(view(TriageTab::Pending))).await;
    shown.sort();
    let mut expected = vec![lib.key("A"), lib.key("Box/1"), lib.key("Box/2"), lib.key("C")];
    expected.sort();
    assert_eq!(shown, expected);
}

/// The run between two releases is those between them in the list's order,
/// both ends included, whichever end comes first, without the headers between
/// them. When the list doesn't show one end, the run is the other end alone;
/// when it shows neither, the run is empty.
#[tokio::test]
async fn the_keys_between_two_rows_are_the_run_between_them() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("A") + lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("C")).await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathAscending));
    let run = [lib.key("Box/1"), lib.key("Box/2"), lib.key("C")];
    assert_eq!(between(&lib, &list, "C", "Box/1").await, run, "the run in the list's order");
    assert_eq!(between(&lib, &list, "Box/1", "C").await, run);
    assert_eq!(between(&lib, &list, "A", "Nowhere").await, [lib.key("A")]);
    assert!(between(&lib, &list, "Nowhere", "Nor here").await.is_empty());
    let done = ImportListRequest::of(ordered(TriageTab::Done, ImportListOrder::PathAscending));
    assert!(
        between(&lib, &done, "A", "C").await.is_empty(),
        "a tab the list doesn't show reads nothing"
    );
}

/// On Done, a run takes the rows between its ends across the part still
/// uploading and the rest, both ends included.
#[tokio::test]
async fn extending_on_done_selects_the_run_across_its_two_parts() {
    let lib = done_with_two_uploading().await;
    let list = ImportListRequest::of(view(TriageTab::Done));
    assert_eq!(
        between(&lib, &list, "A", "B").await,
        [lib.key("B"), lib.key("D"), lib.key("A")],
        "C, B, D, A from B to A"
    );
}

/// The display path's release that typing `typed` selects with `selected`
/// selected, if any.
async fn typed(
    lib: &Library,
    list: &ImportListRequest,
    selected: &[&str],
    typed: &str,
    keeps_selected: bool,
) -> Option<CandidateKey> {
    let keys: Vec<_> = selected.iter().map(|display_path| lib.key(display_path)).collect();
    let (list, typed) = (list.clone(), typed.to_string());
    lib.db
        .read(move |sql| release_typed(&sql, &list, &keys, typed, keeps_selected))
        .await
        .unwrap()
        .map(|release| release.candidate_key.into())
}

/// Typed text selects the first release whose row starts with it, searched
/// down from below the first selected release and back to the top, ignoring
/// case. A further letter keeps the selected release while it still matches.
#[tokio::test]
async fn typed_text_selects_the_next_release_whose_name_starts_with_it() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Alpha") + lib.scan("Beta") + lib.scan("Bravo") + lib.scan("Delta")).await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathAscending));
    let key = |display_path: &str| Some(lib.key(display_path));
    assert_eq!(typed(&lib, &list, &[], "B", false).await, key("Beta"), "from the top");
    assert_eq!(typed(&lib, &list, &["Beta"], "b", false).await, key("Bravo"));
    assert_eq!(typed(&lib, &list, &["Bravo"], "b", false).await, key("Beta"), "back to the top");
    assert_eq!(typed(&lib, &list, &["Delta", "Bravo"], "b", false).await, key("Beta"));
    assert_eq!(typed(&lib, &list, &["Beta"], "be", true).await, key("Beta"));
    assert_eq!(typed(&lib, &list, &["Beta"], "br", true).await, key("Bravo"));
    assert_eq!(typed(&lib, &list, &[], "eta", false).await, None, "a name's start alone");
}

/// A release on Done sits after the releases still uploading.
#[tokio::test]
async fn a_position_on_done_counts_the_releases_still_uploading_first() {
    let lib = done_with_two_uploading().await;
    let list = ImportListRequest::of(view(TriageTab::Done));
    assert_eq!(position(&lib, &list, "A").await, Some(3));
}

/// A candidate's position in the view counts only the rows the view shows: a
/// folded group shows its header alone, and a candidate the filter hides has
/// no position.
#[tokio::test]
async fn a_candidate_position_counts_what_the_view_shows() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        lib.scan("Earlier/Release 1")
            + lib.scan("Earlier/Release 2")
            + lib.scan("Target/Release 1"),
    )
    .await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    let open = position(&lib, &list, "Target/Release 1").await;
    let list = list.folding(lib.group_key("Earlier"));
    let folded = position(&lib, &list, "Target/Release 1").await;
    assert_eq!(
        (open, folded),
        (Some(4), Some(2)),
        "two members of the folded group above it leave the view"
    );
    assert_eq!(
        position(&lib, &list, "Earlier/Release 1").await,
        None,
        "the view does not show a member of a folded group"
    );
}

/// In the newest-first order a group sorts by its newest member, and a
/// position counts its header and its members there.
#[tokio::test]
async fn a_position_newest_first_counts_a_group_by_its_newest_member() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    let dated = [("A/Old", 10), ("B/Recent", 30), ("A/New", 50), ("Single", 40)]
        .map(|(display_path, at)| lib.scan_dated(display_path, at));
    lib.write(dated.into_iter().sum::<Write>() + lib.scan("Seen")).await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    assert_eq!(position(&lib, &list, "Single").await, Some(4));
}

/// Reads each of the three in `order`, which takes one statement apiece.
async fn assert_one_statement_each(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let list = ImportListRequest::of(ImportListView { order, ..ImportListView::default() });
    let log = lib.db.record_statements_for_test().await.unwrap();
    assert_eq!(all(&lib, list.clone()).await.len(), 3);
    assert_eq!(log.take().len(), 1, "Select All");
    between(&lib, &list, "Box/1", "Loose").await;
    assert_eq!(log.take().len(), 1, "a Shift-click");
    position(&lib, &list, "Box/1").await.expect("the list shows the release");
    assert_eq!(log.take().len(), 1, "a release's position");
}

#[tokio::test]
async fn a_read_is_one_statement_newest_first() {
    assert_one_statement_each(ImportListOrder::NewestFirst).await;
}

#[tokio::test]
async fn a_read_is_one_statement_oldest_first() {
    assert_one_statement_each(ImportListOrder::OldestFirst).await;
}

#[tokio::test]
async fn a_read_is_one_statement_by_path_ascending() {
    assert_one_statement_each(ImportListOrder::PathAscending).await;
}

#[tokio::test]
async fn a_read_is_one_statement_by_path_descending() {
    assert_one_statement_each(ImportListOrder::PathDescending).await;
}
