//! The live library search through the bridge object the platforms call.

use bae_app_base::test_libraries::runtime_with_open_library;
use bae_bridge_shared::{BridgeError, OperationRuntime};

use super::BridgeSearch;

/// A search starts with no query and answers each `set_query` on the same
/// subscription, carrying the query and revision it answered.
#[test]
fn library_search_answers_each_query_on_one_subscription() {
    let (runtime, library, _folder) = runtime_with_open_library();
    let operations = OperationRuntime::new(runtime.handle().clone(), library.diagnostics().clone());
    let search = BridgeSearch::new(library.clone(), operations);
    let subscription = search.subscribe_library_search();

    let idle = runtime.block_on(subscription.clone().next()).expect("idle search snapshot");
    assert_eq!(idle.query, None);
    assert_eq!(idle.request_revision, 0);
    assert!(idle.results.albums.is_empty());

    let revision = subscription
        .set_query(Some("  Placeholder Query  ".to_string()))
        .expect("set the search query");
    let searched = runtime.block_on(subscription.clone().next()).expect("search snapshot");
    assert_eq!(searched.query.as_deref(), Some("Placeholder Query"));
    assert_eq!(searched.request_revision, revision);

    let cleared = subscription.set_query(None).expect("clear the search query");
    let cleared_snapshot = runtime.block_on(subscription.clone().next()).expect("cleared snapshot");
    assert_eq!(cleared_snapshot.query, None);
    assert_eq!(cleared_snapshot.request_revision, cleared);

    runtime.block_on(subscription.clone().cancel()).expect("cancel the search");
    assert!(matches!(
        subscription.set_query(Some("Other Query".to_string())),
        Err(BridgeError::Cancelled)
    ));
    runtime.block_on(library.close()).expect("close the test library");
}
