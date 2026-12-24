//! The selected rows the import list shows, in its order, and which of them a
//! command runs over.

use super::selected;
use crate::app_services::SelectedRows;
use crate::reads::test_support::done_with_two_uploading;
use bae_import::import_list::tests::{five_rows, ordered, under, view};
use bae_import::tables::test_library::{scanned_with_states, Library, Write};
use bae_import::{
    CandidateAction, CandidateKey, ImportListOrder, ImportListRequest, ImportListView,
    PendingFilter, TriageTab,
};

/// The rows at `keys` the list `list` shows.
async fn rows(
    lib: &Library,
    list: &ImportListRequest,
    keys: &[CandidateKey],
    acting: Option<CandidateAction>,
) -> SelectedRows {
    let (list, keys) = (list.clone(), keys.to_vec());
    lib.db.read(move |sql| selected(&sql, &list, &keys, acting)).await.unwrap()
}

/// The keys a bulk action of `action` over the rows at `keys` runs over in
/// `list`, sorted.
async fn running(
    lib: &Library,
    list: &ImportListRequest,
    keys: &[CandidateKey],
    action: CandidateAction,
) -> Vec<CandidateKey> {
    let mut running: Vec<_> = rows(lib, list, keys, Some(action))
        .await
        .candidates
        .into_iter()
        .map(|candidate| candidate.candidate_key)
        .collect();
    running.sort();
    running
}

fn names(rows: &SelectedRows) -> Vec<&str> {
    rows.candidates.iter().map(|candidate| candidate.name.as_str()).collect()
}

/// A bulk action runs over the rows at its keys the list shows, and skips one
/// the list hides: here a release whose import finished, and one the filter
/// hides.
#[tokio::test]
async fn a_bulk_action_runs_over_the_keys_the_list_shows() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::NotLookedUp));
    lib.write(lib.imported("A", "2026-01-02T00:00:00Z") + lib.linked("B")).await;
    let selected = [lib.key("A"), lib.key("B"), lib.key("C"), lib.key("D")];
    let mut keys: Vec<_> = rows(&lib, &list, &selected, None)
        .await
        .candidates
        .into_iter()
        .map(|candidate| candidate.candidate_key)
        .collect();
    keys.sort();
    assert_eq!(keys, [lib.key("C"), lib.key("D")]);
}

/// The selected rows a bulk action takes are in the order the list shows
/// them, whatever order they were selected in.
#[tokio::test]
async fn the_selected_rows_come_in_the_list_s_order() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathDescending));
    let selected = rows(&lib, &list, &[lib.key("B"), lib.key("D"), lib.key("A")], None).await;
    assert_eq!(names(&selected), ["D", "B", "A"]);
    assert_eq!(selected.candidates[0].candidate_key, lib.key("D"));
}

/// On Done, the selected rows come with those still uploading first.
#[tokio::test]
async fn the_selected_rows_on_done_come_in_the_list_s_order() {
    let lib = done_with_two_uploading().await;
    let list = ImportListRequest::of(ordered(TriageTab::Done, ImportListOrder::OldestFirst));
    let selected = rows(&lib, &list, &[lib.key("A"), lib.key("B")], None).await;
    assert_eq!(names(&selected), ["B", "A"]);
}

/// A selected folder that failed validation comes apart from the candidates.
#[tokio::test]
async fn a_folder_that_failed_validation_comes_apart_from_the_candidates() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan_as("Broken", "invalid")).await;
    let list = ImportListRequest::of(view(TriageTab::Skipped));
    let selected = rows(&lib, &list, &[lib.key("Broken")], None).await;
    assert_eq!(selected.invalid, [lib.key("Broken")]);
    assert!(selected.candidates.is_empty());
}

/// Importing everything Identified shows takes every row with a draft to
/// import — a pick among several releases and a track count that differs as
/// much as one lookup's pick — and a tags-only row selected beside them
/// imports too.
#[tokio::test]
async fn importing_a_selection_takes_every_row_with_a_draft_to_import() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    let identified: Write = ["Identified", "Picked Among Several"]
        .into_iter()
        .map(|display_path| lib.linked(display_path) + lib.valid_draft(display_path))
        .sum();
    lib.write(
        scanned_with_states(&lib, &["Identified", "Picked Among Several", "Several"])
            + lib.scan_tagged("Tagged", "Tagged", "Artist", Some("Track title"))
            + identified
            + lib.verdict("Several", "not_found", None),
    )
    .await;
    let picked = [
        lib.key("Identified"),
        lib.key("Picked Among Several"),
        lib.key("Several"),
        lib.key("Tagged"),
    ];

    let identified = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::Identified));
    let mut shown = [lib.key("Identified"), lib.key("Picked Among Several")];
    shown.sort();
    assert_eq!(
        running(&lib, &identified, &picked, CandidateAction::Import).await,
        shown,
        "Identified runs over every shown row and no hidden one"
    );

    let everything = ImportListRequest::of(view(TriageTab::Pending));
    let mut drafted = [lib.key("Identified"), lib.key("Picked Among Several"), lib.key("Tagged")];
    drafted.sort();
    assert_eq!(running(&lib, &everything, &picked, CandidateAction::Import).await, drafted);
}

/// What Needs You's rows offer at rest is each row's own: a draft imports, a
/// failed import imports again, and a lookup that failed or that bae broke on
/// is retried.
#[tokio::test]
async fn needs_you_rows_run_what_their_drafts_and_lookups_allow() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    let releases = ["Broke", "Failed Import", "Lookup Failed", "Nothing Found", "Several Tagged"];
    lib.write(
        scanned_with_states(&lib, &releases)
            + lib.verdict("Broke", "error", None)
            + lib.verdict("Lookup Failed", "failed", Some(11))
            + lib.verdict("Nothing Found", "not_found", None)
            + lib.verdict("Several Tagged", "not_found", None)
            + lib.valid_draft("Several Tagged")
            + lib.valid_draft("Failed Import")
            + lib.import_failed("Failed Import"),
    )
    .await;
    let list = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::NeedsYou));
    let all = releases.map(|release| lib.key(release));
    let mut imports = [lib.key("Failed Import"), lib.key("Several Tagged")];
    imports.sort();
    assert_eq!(
        running(&lib, &list, &all, CandidateAction::Import).await,
        imports,
        "a draft imports and a failed import imports again; no draft, no import"
    );
    let mut retries = [lib.key("Broke"), lib.key("Lookup Failed")];
    retries.sort();
    assert_eq!(running(&lib, &list, &all, CandidateAction::RetryIdentification).await, retries);
}

/// Reads the selected rows of the list in `order`, which takes one statement.
async fn assert_one_statement(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let list = ImportListRequest::of(ImportListView { order, ..ImportListView::default() });
    let log = lib.db.record_statements_for_test().await.unwrap();
    let selected = rows(&lib, &list, &[lib.key("Box/1"), lib.key("Loose")], None).await;
    assert_eq!(selected.candidates.len(), 2);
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
