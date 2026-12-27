use super::*;
use bae_store::test_fixtures::temp_db;

#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
#[tokio::test]
async fn the_first_full_disk_is_the_one_kept() {
    let (store, _dir) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let writer =
        FullDiskWriter::new(store.clone(), Diagnostics::noop(), tokio::runtime::Handle::current());

    writer.record("the first write").expect("the first is put").ended().await;
    assert!(writer.record("a later write").is_none());

    let mut kept = store.results(crate::test_fixtures::subscribe_full_disk(&store));
    let detail = kept.next().await.expect("the query stays open").unwrap();
    assert_eq!(detail.as_deref(), Some("the first write"));
}
