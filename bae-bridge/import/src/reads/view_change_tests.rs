//! Where a list opens under a new request, and which selected rows leave it.

use super::view_change;
use crate::reads::test_support::done_with_two_uploading;
use crate::types::{BridgeImportListOpening, BridgeImportListViewChange};
use bae_import::import_list::tests::{five_rows, ordered, under, view};
use bae_import::tables::test_library::Library;
use bae_import::{
    CandidateKey, ImportListOrder, ImportListRequest, ImportListView, PendingFilter, SearchText,
    TriageTab,
};

/// What showing `after` in place of `before` comes to for the selected `keys`.
async fn change(
    lib: &Library,
    before: &ImportListRequest,
    after: &ImportListRequest,
    keys: &[CandidateKey],
) -> BridgeImportListViewChange {
    change_keeping(lib, before, after, keys, None).await
}

/// [`change`] with the release `top` on top of the list `before` shows.
async fn change_keeping(
    lib: &Library,
    before: &ImportListRequest,
    after: &ImportListRequest,
    keys: &[CandidateKey],
    top: Option<CandidateKey>,
) -> BridgeImportListViewChange {
    let (before, after, keys) = (before.clone(), after.clone(), keys.to_vec());
    lib.db.read(move |sql| view_change(&sql, &before, &after, &keys, top.as_ref())).await.unwrap()
}

/// The keys of the rows at `display_paths`, sorted, as the change gives them.
fn left(lib: &Library, display_paths: &[&str]) -> Vec<Vec<u8>> {
    let mut keys: Vec<Vec<u8>> =
        display_paths.iter().map(|display_path| lib.key(display_path).into()).collect();
    keys.sort();
    keys
}

/// Showing another tab, filter or search answers with the selected rows the
/// new view doesn't show, which leave the selection, a release whose import
/// finished among them.
#[tokio::test]
async fn a_view_change_answers_the_selected_rows_that_leave() {
    let lib = five_rows().await;
    lib.write(lib.linked("D") + lib.imported("A", "2026-01-02T00:00:00Z")).await;
    let selected = [lib.key("A"), lib.key("B"), lib.key("D")];
    let start = ImportListRequest::of(ImportListView::default());
    let identified = ImportListRequest::of(ImportListView {
        pending_filter: PendingFilter::Identified,
        ..ordered(TriageTab::Pending, ImportListOrder::PathDescending)
    });
    let mut gone = change(&lib, &start, &identified, &selected).await.left;
    gone.sort();
    assert_eq!(gone, left(&lib, &["A", "B"]), "Identified shows D alone");
    let done = ImportListRequest::of(view(TriageTab::Done));
    let mut gone = change(&lib, &start, &done, &selected).await.left;
    gone.sort();
    assert_eq!(gone, left(&lib, &["B", "D"]), "Done shows A alone");
}

/// Folding a group keeps the person's place and answers with the selected
/// rows it hid, and only those: opening it hides none, and a selected row the
/// list already hid by a change to it is no row the fold hid. Another order
/// keeps the place and hides none.
#[tokio::test]
async fn folding_a_group_answers_the_selected_rows_it_hid() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let list = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::NotLookedUp));
    lib.write(lib.linked("Box/2")).await;
    let selected = [lib.key("Box/1"), lib.key("Box/2"), lib.key("Loose")];
    let folded = list.clone().folding(lib.group_key("Box"));
    let fold = change(&lib, &list, &folded, &selected).await;
    assert!(
        matches!(fold.opening, BridgeImportListOpening::InPlace { position: None }),
        "{:?}",
        fold.opening
    );
    assert_eq!(fold.left, left(&lib, &["Box/1"]), "Box/2 was hidden before the fold");
    assert!(change(&lib, &folded, &list, &selected).await.left.is_empty());
    let all_folded = list.clone().folding_all();
    assert_eq!(change(&lib, &list, &all_folded, &selected).await.left, left(&lib, &["Box/1"]));
    let reordered = ImportListRequest {
        view: ImportListView { order: ImportListOrder::PathDescending, ..list.view.clone() },
        ..list.clone()
    };
    let reorder = change(&lib, &list, &reordered, &selected).await;
    assert!(
        matches!(reorder.opening, BridgeImportListOpening::InPlace { position: None }),
        "{:?}",
        reorder.opening
    );
    assert!(reorder.left.is_empty(), "another order hides no row");
}

/// The position of the release at `top` in the list `after`, which keeps the person's place.
async fn kept_position(
    lib: &Library,
    before: &ImportListRequest,
    after: &ImportListRequest,
    top: &str,
) -> Option<u64> {
    match change_keeping(lib, before, after, &[], Some(lib.key(top))).await.opening {
        BridgeImportListOpening::InPlace { position } => position,
        opening => panic!("another order or fold keeps the place: {opening:?}"),
    }
}

#[tokio::test]
async fn another_order_answers_where_the_top_release_sits() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Alpha") + lib.scan("Beta") + lib.scan("Delta")).await;
    let ascending =
        ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathAscending));
    let descending =
        ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathDescending));
    assert_eq!(kept_position(&lib, &ascending, &descending, "Alpha").await, Some(2));
}

/// A folded group shows its header alone, so a member has no position and a release below
/// moves up past the members that leave.
#[tokio::test]
async fn a_fold_that_hides_the_top_release_answers_no_position() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        lib.scan("Earlier/Release 1")
            + lib.scan("Earlier/Release 2")
            + lib.scan("Target/Release 1"),
    )
    .await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    let folded = list.clone().folding(lib.group_key("Earlier"));
    assert_eq!(kept_position(&lib, &list, &folded, "Earlier/Release 1").await, None);
    assert_eq!(kept_position(&lib, &list, &folded, "Target/Release 1").await, Some(2));
    assert_eq!(kept_position(&lib, &folded, &list, "Target/Release 1").await, Some(4));
}

/// Another view of Done opens at the first selected row it shows, past the
/// releases still uploading.
#[tokio::test]
async fn done_opens_at_the_first_selected_row_it_shows() {
    let lib = done_with_two_uploading().await;
    let oldest_first =
        ImportListRequest::of(ordered(TriageTab::Done, ImportListOrder::OldestFirst));
    let start = ImportListRequest::of(ImportListView::default());
    let opening = change(&lib, &start, &oldest_first, &[lib.key("A"), lib.key("B")]).await.opening;
    assert!(
        matches!(opening, BridgeImportListOpening::At { position: 1 }),
        "the view opens at B, still uploading, behind C: {opening:?}"
    );
}

/// Reads where the list in `order` opens for a search, and what a fold hid,
/// each in one statement.
async fn assert_one_statement_each(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let list = ImportListRequest::of(ImportListView { order, ..ImportListView::default() });
    let folded = list.clone().folding(lib.group_key("Box"));
    let searching = ImportListRequest::of(ImportListView {
        search: SearchText::of("loose"),
        ..list.view.clone()
    });
    let keys = [lib.key("Box/1"), lib.key("Loose")];
    let log = lib.db.record_statements_for_test().await.unwrap();
    change(&lib, &list, &folded, &keys).await;
    assert_eq!(log.take().len(), 1, "a fold");
    change(&lib, &list, &searching, &keys).await;
    assert_eq!(log.take().len(), 1, "a search");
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
