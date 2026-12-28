use super::*;
use bae_store::test_fixtures::temp_db;

#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
#[tokio::test]
async fn the_first_full_disk_is_the_one_kept() {
    let (store, _dir) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let writer =
        FullDiskWriter::new(store.clone(), Diagnostics::noop(), tokio::runtime::Handle::current());

    writer.full_disk("the first write");
    writer.full_disk("a later write");
    writer.close().await;

    let mut kept = store.results(crate::test_fixtures::subscribe_full_disk(&store));
    let detail = kept.next().await.expect("the query stays open").unwrap();
    assert_eq!(detail.as_deref(), Some("the first write"));
}

#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
#[tokio::test]
async fn a_close_waits_for_the_put_and_a_row_that_cannot_be_put_is_a_bug() {
    let (store, _dir) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let bugs = std::sync::Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let writer = FullDiskWriter::new(store.clone(), diagnostics, tokio::runtime::Handle::current());
    store.close().await.unwrap();

    writer.full_disk("the first write");
    writer.close().await;

    let operations: Vec<_> = bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["record the full disk"]);
}
