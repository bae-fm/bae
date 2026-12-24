//! The request a reveal shows a candidate under, and where it sits there.

use super::{reveal, reveal_params};
use bae_import::import_list::tests::{ordered, under, view};
use bae_import::tables::test_library::{scanned_with_states, Library};
use bae_import::{
    CandidateKey, ImportListOrder, ImportListRequest, ImportListView, PendingFilter, SearchText,
    TriageTab,
};
use bae_store::test_fixtures::query_plan::plan_of;

/// What revealing the candidate at `display_path` from `list` shows: the
/// request and the position there.
async fn revealed(
    lib: &Library,
    list: ImportListRequest,
    display_path: &str,
) -> Option<(ImportListRequest, u64)> {
    let key: CandidateKey = lib.key(display_path);
    lib.db
        .read(move |sql| reveal(&sql, &list, &key))
        .await
        .unwrap()
        .map(|reveal| (reveal.request.into_core().unwrap(), reveal.position))
}

/// Where the list `list` shows the candidate at `display_path`.
async fn position(lib: &Library, list: ImportListRequest, display_path: &str) -> Option<u64> {
    let key = lib.key(display_path);
    lib.db
        .read(move |sql| crate::reads::shown_releases::position_of(&sql, &list, &key))
        .await
        .unwrap()
}

/// Revealing a candidate clears the filters and opens its group, the list's
/// other folds and its order kept, whether the folds name the folded groups
/// or the open ones, and places the candidate where the revealed list shows
/// it.
#[tokio::test]
async fn revealing_a_candidate_opens_only_its_group() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        lib.scan("Earlier/Release 1")
            + lib.scan("Earlier/Release 2")
            + lib.scan("Target/Release 1"),
    )
    .await;
    let searching = ImportListRequest::of(ImportListView {
        search: SearchText::of("nothing matches this"),
        ..ordered(TriageTab::Pending, ImportListOrder::PathAscending)
    });
    for (from, kept) in [
        (
            searching.clone().folding(lib.group_key("Earlier")).folding(lib.group_key("Target")),
            searching.clone().folding(lib.group_key("Earlier")).folds,
        ),
        (
            searching.clone().folding_all(),
            searching.clone().folding_all().unfolding(&lib.group_key("Target")).folds,
        ),
    ] {
        let (request, at) =
            revealed(&lib, from, "Target/Release 1").await.expect("the candidate is in Found");
        assert_eq!(
            request,
            ImportListRequest {
                view: ordered(TriageTab::Pending, ImportListOrder::PathAscending),
                folds: kept,
            }
        );
        assert_eq!(at, 2, "the folded group's header, then the open one's");
        assert_eq!(position(&lib, request, "Target/Release 1").await, Some(at));
    }
}

/// Revealing a candidate follows its import from Found to Imported, and a key
/// no tab lists reveals nothing.
#[tokio::test]
async fn revealing_a_candidate_follows_an_import_from_pending_to_done() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        scanned_with_states(&lib, &["Release", "Other"])
            + lib.imported("Release", "2026-01-02T00:00:00Z"),
    )
    .await;
    let list = ImportListRequest::of(ImportListView::default());
    let (request, at) =
        revealed(&lib, list.clone(), "Release").await.expect("the imported candidate is in Done");
    assert_eq!(request.view.tab, TriageTab::Done);
    assert_eq!(at, 0);
    assert_eq!(revealed(&lib, list, "Nowhere").await, None);
}

/// Revealing a candidate clears the filters, so a row the entry hides is
/// still found where it sits.
#[tokio::test]
async fn revealing_a_candidate_ignores_the_pending_filter() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Identified") + lib.scan("Unidentified") + lib.linked("Identified")).await;
    let hiding = ImportListRequest::of(under(TriageTab::Pending, PendingFilter::Identified));
    assert_eq!(position(&lib, hiding.clone(), "Unidentified").await, None);
    let (request, at) =
        revealed(&lib, hiding, "Unidentified").await.expect("the candidate is found");
    assert_eq!(request, ImportListRequest::of(view(TriageTab::Pending)));
    assert_eq!(position(&lib, request, "Unidentified").await, Some(at));
}

/// A reveal numbers its tab's items off the order indexes, with no temporary
/// B-tree, and reads the candidate's placement row by its key: one read
/// however its list is folded.
#[tokio::test]
async fn a_reveal_reads_its_order_off_the_index_and_the_candidate_by_key() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    for order in [ImportListOrder::NewestFirst, ImportListOrder::PathAscending] {
        let list =
            ImportListRequest::of(ordered(TriageTab::Pending, order)).folding(lib.group_key("Box"));
        let key = lib.key("Box/1");
        let plan =
            lib.db.read(move |sql| Ok(plan_of(&sql, &reveal_params(&list, &key))?)).await.unwrap();
        assert!(
            plan.iter().any(|step| step.starts_with("SEARCH placed")
                && step.contains("import_list_placement_by_key (key=?)")),
            "{order:?} reads the candidate by its key: {plan:?}"
        );
        for index in [
            "import_list_newest_first ",
            "import_list_oldest_first ",
            "import_list_path_ascending ",
            "import_list_path_descending ",
        ] {
            assert!(
                plan.iter().any(|step| step.starts_with("SEARCH u") && step.contains(index)),
                "{order:?} numbers the items off {index}: {plan:?}"
            );
        }
        assert!(
            !plan.iter().any(|step| step.contains("TEMP B-TREE")),
            "{order:?} sorts nothing: {plan:?}"
        );
    }
}

/// Reveals a candidate of the list in `order`, which takes one statement.
async fn assert_one_statement(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("Loose")).await;
    let list = ImportListRequest::of(ImportListView { order, ..ImportListView::default() });
    let log = lib.db.record_statements_for_test().await.unwrap();
    revealed(&lib, list, "Box/1").await.expect("a tab lists the candidate");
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
