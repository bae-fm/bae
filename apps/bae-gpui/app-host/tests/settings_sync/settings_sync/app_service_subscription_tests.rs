//! The subscriptions that each open library's service runs.

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use gpui::TestAppContext;

use super::sync_status_store_tests::{synced_snapshot, StoreTest, SYNCED};

#[gpui::test]
fn pulled_sync_status_reaches_the_store(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    assert_eq!(test.shown(cx), None);
    test.settle(cx);
    test.sync.status.owe(Ok(synced_snapshot()));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Ok(SYNCED.into())));

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    test.sync.status.owe(Err(error.clone()));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Err(error.clone())));
    assert_eq!(*test.failures.borrow(), [error]);

    test.sync.status.owe(Ok(synced_snapshot()));
    test.settle(cx);
    assert_eq!(test.shown(cx), Some(Ok(SYNCED.into())));
    test.finish("Follow the sync status through a failed read", cx);
}

#[gpui::test]
fn common_subscriptions_read_no_name(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.settle(cx);

    let read = |name| test.line.call_count(name);
    assert_eq!(read("subscribe_config"), 1);
    assert_eq!(read("subscribe_library_name"), 0);
    test.finish("Open the common subscriptions", cx);
}
