//! This device's preferences, as the settings screens pull them.

use super::tests::pull_until;

/// The preferences start at a new library's, with core's transfer limit, and
/// follow each setter's write; cancelling ends the pulls.
#[test]
fn the_preferences_follow_each_write_until_cancelled() {
    let handle = super::tests::fresh_bridge_handle();
    let values = handle.handle().settings().subscribe_config();

    let first = pull_until(handle.handle(), || values.clone().next(), |_| true);
    assert!(!first.show_remaining_time);
    assert!(first.ask_before_unpinning, "Unpin asks first until the person says not to");
    assert_eq!(first.max_concurrent_uploads, 3);
    assert_eq!(
        first.max_concurrent_transfers,
        bae_preferences::MAX_CONCURRENT_TRANSFERS,
        "the pickers offer up to core's limit"
    );
    assert_eq!(first.library_id.len(), 36, "{}", first.library_id);

    let app = handle.handle();
    let changes = app.library.store().undelivered_changes();
    let settings = app.settings();
    // Each save returns once the pulls took what it wrote.
    let pulled = |(saved, pulled): (Result<(), bae_bridge_shared::BridgeError>, Vec<_>)| {
        saved.unwrap();
        pulled.into_iter().next_back().expect("the pulls took the written preferences")
    };
    let shown: bae_bridge_settings::BridgeConfig = pulled(app.runtime.block_on(
        changes.save_while_pulling(settings.clone().set_show_remaining_time(true), || {
            values.clone().next()
        }),
    ));
    assert!(shown.show_remaining_time);
    let changed = pulled(app.runtime.block_on(
        changes.save_while_pulling(settings.clone().set_max_concurrent_uploads(5), || {
            values.clone().next()
        }),
    ));
    assert_eq!(changed.max_concurrent_uploads, 5);
    assert!(changed.show_remaining_time, "the earlier write stands");
    let unasked =
        pulled(app.runtime.block_on(
            changes.save_while_pulling(settings.set_ask_before_unpinning(false), || {
                values.clone().next()
            }),
        ));
    assert!(!unasked.ask_before_unpinning);
    assert!(unasked.show_remaining_time, "the earlier writes stand");

    handle.handle().runtime.block_on(values.clone().cancel()).unwrap();
    assert!(matches!(
        handle.handle().runtime.block_on(values.clone().next()),
        Err(bae_bridge_shared::BridgeError::Cancelled)
    ));
}

/// A plain read of the preferences answers what is stored at the time of the
/// call.
#[test]
fn a_plain_read_answers_the_stored_preferences() {
    let handle = super::tests::fresh_bridge_handle();
    let runtime = &handle.handle().runtime;

    let first = runtime.block_on(handle.handle().settings().get_config()).unwrap();
    assert!(!first.show_remaining_time);
    assert_eq!(first.library_id.len(), 36, "{}", first.library_id);

    runtime.block_on(handle.handle().settings().set_show_remaining_time(true)).unwrap();
    let after = runtime.block_on(handle.handle().settings().get_config()).unwrap();
    assert!(after.show_remaining_time, "the read answers the write before it");
    assert_eq!(after.library_id, first.library_id);
}
