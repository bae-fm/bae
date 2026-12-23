use std::future::Future;
use std::task::{Context, Waker};

use bae_diagnostics::Diagnostics;
use bae_store::live_query::LiveValues;

use crate::OperationRuntime;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
}

/// The app's call to `next` has begun its pull by the time the call first
/// gives the app's thread back, before the runtime has run any of it: a write
/// that marked the read's query counts as core's work from then on.
#[test]
fn a_pull_has_begun_once_the_call_first_returns() {
    #![expect(
        unreachable_pub,
        reason = "`pulled_read!` makes each item public, as a screen's read is, and this test alone uses its object"
    )]

    crate::pulled_read! {
        /// The preferences' concurrent uploads, as a screen pulls them.
        UploadsSubscription: LiveValues<u32> => u32,
        converted by std::convert::identity,
        built by uploads
    }

    let driver = runtime();
    // Never driven, so nothing a pull hands it ever runs.
    let idle = runtime();
    static PREFERENCES: &bae_store::Schema = {
        static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[bae_preferences::SCHEMA_PARTS]);
        &SCHEMA
    };
    let (store, _tmp) = driver.block_on(bae_store::test_fixtures::temp_db(PREFERENCES));
    let values = LiveValues::new(
        bae_preferences::subscribe_preferences(&store)
            .process(|preferences| Ok(preferences.max_concurrent_uploads.get())),
        bae_app_base::CancellationToken::new(),
        coven::task::HeardBugs::shared(),
        store.undelivered_changes(),
    );
    let object = uploads(values, OperationRuntime::new(idle.handle().clone(), Diagnostics::noop()));
    driver.block_on(async {
        object.inner.next().await.expect("the first value");
        bae_preferences::PreferencesRow::new(store.clone())
            .set_max_concurrent_uploads(7)
            .await
            .expect("the setting is written");
    });
    assert_eq!(store.core_works(), 0, "the value and the marked query wait for a pull");

    let mut pull = std::pin::pin!(std::sync::Arc::clone(&object).next());
    assert!(pull.as_mut().poll(&mut Context::from_waker(Waker::noop())).is_pending());
    assert_eq!(store.core_works(), 2, "the held value and the marked query");
}
