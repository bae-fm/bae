//! Tests of the import list's selection. The surface (the app's import list
//! screen) keeps the selection as keys. These tests check that the summary
//! reads the rows at the keys whether or not the list shows them, and that
//! each row offers what its tables and what is running for it allow.

use super::*;
use crate::selection::SingleSelection;
use crate::tests::*;
use crate::ImportListItem;
use crate::ImportListOrder;
use crate::ImportListView;
use bae_import_base::triage::SelectionOffer;
use bae_import_base::CandidateAction;
use bae_import_base::TriageTab;
use bae_import_tables::tests::folder_below;
use bae_import_tables::tests::*;

/// The offer for `action` of the rows at `selected`.
async fn offer(
    lib: &Library,
    list: &ImportListRequest,
    selected: &[bae_import_base::CandidateKey],
    action: CandidateAction,
) -> Option<SelectionOffer> {
    lib.read_selecting(list, selected.to_vec())
        .await
        .selection
        .offers
        .into_iter()
        .find(|offer| offer.action == action)
}

/// The summary reads the rows at the keys asked for, whether or not the list
/// shows them: the summary still counts a row the list hides after a change
/// to it, and a key whose row the tables no longer hold names nothing.
#[tokio::test]
async fn the_summary_reads_the_rows_at_its_keys_whatever_the_list_shows() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::NotLookedUp));
    let selected = vec![lib.key("A"), lib.key("B")];
    let read = lib.read_selecting(&list, selected.clone()).await;
    assert_eq!(read.selection.count, 2);
    assert_eq!(read.selection.single, None);
    lib.run(lib.linked("A")).await;
    let read = lib.read_selecting(&list, selected.clone()).await;
    assert!(!sequence(&read).contains(&"candidate A".to_string()), "the filter hides A");
    assert_eq!(read.selection.count, 2, "A is still selected while the list hides it");
    let read = lib.read_selecting(&list, vec![lib.key("B"), lib.key("Nowhere")]).await;
    assert_eq!(read.selection.count, 1);
    assert_eq!(read.selection.single, Some(SingleSelection::Candidate { key: lib.key("B") }));
}

/// A selected release whose import finishes is still in the summary, as the
/// one selected row, so its pane stays open showing it as imported, while the
/// Pending list no longer shows its row.
#[tokio::test]
async fn a_selected_release_whose_import_lands_stays_in_the_summary() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    imported_release(&lib.db, &lib.candidate("A")).await;
    let read = lib.read_selecting(&list, vec![lib.key("A")]).await;
    assert_eq!(read.selection.count, 1);
    assert_eq!(read.selection.single, Some(SingleSelection::Candidate { key: lib.key("A") }));
    assert!(
        !sequence(&read).contains(&"candidate A".to_string()),
        "the list no longer shows the row"
    );
    let pane = lib.import_list().load_import_candidate(&lib.key("A")).await.unwrap().unwrap();
    assert!(pane.draft().is_none(), "the pane holds the imported release");
}

/// A folder that failed validation is selected like a row: it is the one
/// selected row, and it offers nothing.
#[tokio::test]
async fn a_folder_that_failed_validation_is_selected_and_offers_nothing() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan_as("Broken", "invalid")).await;
    let list = ImportListRequest::of(view(TriageTab::Skipped));
    let selected = vec![lib.key("Broken")];
    let read = lib.read_selecting(&list, selected.clone()).await;
    assert_eq!(read.selection.count, 1);
    assert_eq!(
        read.selection.single,
        Some(SingleSelection::InvalidCandidate { key: lib.key("Broken") })
    );
    assert!(read.selection.offers.is_empty());
    assert!(matches!(&read.windows[0].rows[0].0, ImportListItem::Invalid { .. }));
}

/// A selection of identified rows offers no Identify; a mixed one counts only
/// the rows no lookup is stored for.
#[tokio::test]
async fn identify_is_offered_for_the_rows_no_lookup_is_stored_for() {
    let lib = five_rows().await;
    lib.run(
        lib.verdict("A", "not_found", None)
            + lib.verdict("B", "failed", Some(11))
            + lib.verdict("C", "not_found", None),
    )
    .await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    let identified = [lib.key("A"), lib.key("C")];
    assert_eq!(offer(&lib, &list, &identified, CandidateAction::Identify).await, None);
    let mixed = [lib.key("A"), lib.key("B"), lib.key("D"), lib.key("E")];
    assert_eq!(
        offer(&lib, &list, &mixed, CandidateAction::Identify).await.map(|offer| offer.count),
        Some(2)
    );
    assert_eq!(
        offer(&lib, &list, &mixed, CandidateAction::RetryIdentification)
            .await
            .map(|offer| offer.count),
        Some(1)
    );
}

/// A selection offers to import every row with a draft — a pick among several
/// releases and a track count that differs as much as one lookup's pick — and
/// a tags-only row selected beside them.
#[tokio::test]
async fn a_selection_offers_to_import_every_row_with_a_draft() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    let identified: Write = ["Identified", "Picked Among Several"]
        .into_iter()
        .map(|display_path| lib.linked(display_path) + lib.valid_draft(display_path))
        .sum();
    lib.run(
        scanned_with_states(&lib, &["Identified", "Picked Among Several", "Several"])
            + lib.scan_tagged("Tagged", "Tagged", "Artist", Some("Track title"))
            + identified
            + lib.verdict("Several", "not_found", None),
    )
    .await;

    let everything = ImportListRequest::of(view(TriageTab::Pending));
    let picked = [
        lib.key("Identified"),
        lib.key("Picked Among Several"),
        lib.key("Several"),
        lib.key("Tagged"),
    ];
    assert_eq!(
        offer(&lib, &everything, &picked, CandidateAction::Import).await.map(|offer| offer.count),
        Some(3)
    );
}

/// Rows being identified offer no import: selecting everything In Progress
/// shows while runs go offers to cancel them instead.
#[tokio::test]
async fn selecting_all_rows_in_progress_offers_their_cancel_and_no_import() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(
        scanned_with_states(&lib, &["Identified", "Tagged"])
            + lib.linked("Identified")
            + lib.valid_draft("Identified")
            + lib.identifying("Identified", "running")
            + lib.identifying("Tagged", "running"),
    )
    .await;
    let list = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::InProgress));
    let all = vec![lib.key("Identified"), lib.key("Tagged")];
    let read = lib.read_selecting(&list, all.clone()).await;
    let mut shown = sequence(&read);
    shown.sort();
    assert_eq!(
        shown,
        ["candidate Identified", "candidate Tagged"],
        "the entry shows the rows being identified"
    );
    assert_eq!(read.selection.count, 2);
    assert!(!read.selection.offers.iter().any(|offer| offer.action == CandidateAction::Import));
    assert_eq!(
        offer(&lib, &list, &all, CandidateAction::CancelIdentification)
            .await
            .map(|offer| offer.count),
        Some(2)
    );
}

/// A release the scan writes again over its stored row — its files changed —
/// keeps its place in the list: its key still names it, so it stays
/// selected, and the group it is folded under stays folded.
#[tokio::test]
async fn a_release_written_again_keeps_its_selection_and_its_group_s_fold() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    let tables = bae_import_tables::ImportTables::new(lib.db.clone());
    let release = |name: &str| candidate(&lib.root, name);
    for name in ["Box/1", "Box/2", "Loose"] {
        tables
            .save_folder_scan_item(
                &lib.root,
                1,
                &bae_import_base::folder_scanner::ScanItem::Valid(release(name)),
            )
            .await
            .unwrap();
    }
    let list = ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathAscending));
    let group = bae_import_base::FolderReleaseDecisionKey {
        watched_folder_path: lib.root.clone(),
        relative_folder: bae_import_base::RelativeFolder::test("Box"),
    };
    let list = list.folding(group);
    for name in ["Box/2", "Loose"] {
        let mut changed = release(name);
        changed.files.files[0].file = bae_import_base::folder_scanner::ScannedFile::new(
            folder_below(&lib.root, name).join("01.flac"),
            "01.flac".to_string(),
            2_000,
            2,
        )
        .with_test_flac_audio();
        tables
            .save_folder_scan_item(
                &lib.root,
                1,
                &bae_import_base::folder_scanner::ScanItem::Valid(changed),
            )
            .await
            .unwrap();
    }
    let read = lib.read_selecting(&list, vec![lib.key("Loose")]).await;
    assert_eq!(sequence(&read), ["group Box", "candidate Loose"]);
    assert_eq!(read.selection.single, Some(SingleSelection::Candidate { key: lib.key("Loose") }));
}

/// A selected release the scan no longer holds names no row, and the
/// summary counts it again when the scan finds it again.
#[tokio::test]
async fn a_release_gone_from_the_scan_names_no_row_until_it_is_back() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    let selected = vec![lib.key("A")];
    lib.run(lib.unscan("A")).await;
    assert_eq!(lib.read_selecting(&list, selected.clone()).await.selection.count, 0);
    lib.run(
        lib.begin_pass()
            + scanned_with_states(&lib, &["A", "B", "C", "D", "E"])
            + lib.finish_pass(),
    )
    .await;
    let read = lib.read_selecting(&list, selected).await;
    assert_eq!(read.count.rows, 5);
    assert_eq!(read.selection.count, 1);
}

/// Combine shows the number of rows it would make one release while every
/// selected row can join one, and zero once a row cannot.
#[tokio::test]
async fn combine_counts_the_selection_while_every_row_can_join() {
    let lib = five_rows().await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    let selected = [lib.key("A"), lib.key("B")];
    let combine =
        |count, enabled| Some(SelectionOffer::new(CandidateAction::Combine, count, enabled));
    assert_eq!(offer(&lib, &list, &selected, CandidateAction::Combine).await, combine(2, true));
    lib.run(lib.identifying("A", "running")).await;
    assert_eq!(offer(&lib, &list, &selected, CandidateAction::Combine).await, combine(2, true));
    lib.run(lib.importing("B", "reading_files")).await;
    assert_eq!(offer(&lib, &list, &selected, CandidateAction::Combine).await, combine(0, false));
}

/// Each of this crate's reads a surface makes of a list on its own, in every
/// order, is one statement.
#[tokio::test]
async fn each_of_a_lists_actions_is_one_statement() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let import_list = lib.import_list();
    for order in [
        ImportListOrder::NewestFirst,
        ImportListOrder::OldestFirst,
        ImportListOrder::PathAscending,
        ImportListOrder::PathDescending,
    ] {
        let list = ImportListRequest::of(ImportListView { order, ..ImportListView::default() });
        let key = key_at(&import_list, &list, 1).await.expect("the list has items");
        let log = lib.db.record_statements_for_test().await.unwrap();
        let one = |what: &str| assert_eq!(log.take().len(), 1, "{order:?}: {what}");

        assert_eq!(import_list.import_rows_before_for_test(list.clone(), key).await.unwrap(), 1);
        one("a position");
        import_list.subscribe_import_count(list.clone()).next_inline().await.unwrap().unwrap();
        one("the count");
        import_list.subscribe_import_summary().next_inline().await.unwrap().unwrap();
        one("the summary");
        import_list.subscribe_import_filter_entries().next_inline().await.unwrap().unwrap();
        one("the filter entries");
        let mut selection = import_list.subscribe_import_selection();
        selection.next_inline().await.expect("the query stays open").result.unwrap();
        one("the selection");
    }
}
