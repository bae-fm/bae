//! Which candidate being identified the list's order reaches first.

use super::first_identifying;
use bae_import::import_list::tests::view;
use bae_import::tables::test_library::Library;
use bae_import::{CandidateKey, ImportListOrder, TriageTab};

async fn first(lib: &Library, order: ImportListOrder) -> Option<CandidateKey> {
    lib.db.read(move |sql| first_identifying(&sql, order)).await.unwrap()
}

/// The first of several identifying candidates is the one the queue reaches
/// first, not the one named first.
#[tokio::test]
async fn the_first_identifying_candidate_follows_the_queue_order() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        lib.scan("Release 1") + lib.scan("Release 2") + lib.identifying("Release 2", "running"),
    )
    .await;
    let order = view(TriageTab::Pending).order;
    assert_eq!(first(&lib, order).await, Some(lib.key("Release 2")));
    lib.write(lib.identifying("Release 1", "queued")).await;
    assert_eq!(first(&lib, order).await, Some(lib.key("Release 1")));
    lib.write(lib.reopened()).await;
    assert_eq!(first(&lib, order).await, None);
}

/// A group's first identifying candidate is its first member.
#[tokio::test]
async fn the_first_identifying_candidate_of_a_group_is_its_first_member() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(
        lib.scan("Group/Release 1")
            + lib.scan("Group/Release 2")
            + lib.identifying("Group/Release 2", "running")
            + lib.identifying("Group/Release 1", "running"),
    )
    .await;
    assert_eq!(first(&lib, view(TriageTab::Pending).order).await, Some(lib.key("Group/Release 1")));
}

/// Reads the first identifying candidate of the list in `order`, which takes
/// one statement.
async fn assert_one_statement(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("Loose") + lib.identifying("Loose", "running")).await;
    let log = lib.db.record_statements_for_test().await.unwrap();
    assert_eq!(first(&lib, order).await, Some(lib.key("Loose")));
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
