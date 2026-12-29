use super::*;

/// What a record that has heard no pass end says first.
const NONE_ENDED: &str = "no pass has ended since this record began";

/// What a record says of a store with no pass to run.
const NONE_OWED: &str = "; no pass is running or may begin now: ";

/// The record says in words that no pass has ended and that none is owed
/// while sync is stopped, that a pass held at its storage is running, and then
/// how a pass that found the device offline ended. It reads what a retry would
/// do and the pending records, or why it can't once the store is closed.
#[test]
fn the_cycle_record_says_what_sync_did_and_is_doing() {
    on_device_runtime(async || {
        let sources = crate::TestSources::system();
        let storage = Arc::new(
            coven::MemoryStorage::builder().clock(sources.clock().clone()).build().unwrap(),
        );
        let dir = bae_util::test_files::TestFolder::new();
        let (_installation, handle) = create_first_store(
            crate::test_fixtures::NO_PARTS,
            dir.path(),
            &sources,
            storage.clone(),
        )
        .await;
        let store = sources.store(handle);
        stop_sync(&store).await;
        let cycles = SyncCycles::follow(&store).await;
        let stopped = cycles.summary();
        assert!(stopped.starts_with(NONE_ENDED), "{stopped}");
        assert!(stopped.contains(NONE_OWED), "{stopped}");

        // Starting again connects before a loop runs any pass, so the request
        // is held once a pass has ended.
        store.start_sync().await.unwrap();
        pass(&store).await;
        let (started, reached) = tokio::sync::oneshot::channel();
        let (release, resume) = tokio::sync::oneshot::channel();
        storage.hold_next_request(started, resume).await;
        let answer = store.retry_now().await.unwrap();
        tokio::time::timeout(HANG_GUARD, reached).await.unwrap().unwrap();
        let held = cycles.summary();
        assert!(held.ends_with("; a pass is running or owed now"), "{held}");
        release.send(()).unwrap();
        answer.await;

        storage.set_online(false);
        pass(&store).await;
        let mut heard = cycles.heard.clone();
        let offline =
            |heard: &Heard| heard.ended.as_ref().is_some_and(|end| end.starts_with("offline: "));
        tokio::time::timeout(HANG_GUARD, heard.wait_for(offline)).await.unwrap().unwrap();
        let summary = cycles.summary();
        assert!(summary.starts_with("the last pass to end: offline: "), "{summary}");
        let read = cycles.retry_and_pending().await;
        assert!(read.starts_with("a retry would be: Pass; pending: ["), "{read}");

        store.close().await.unwrap();
        let closed = cycles.retry_and_pending().await;
        assert!(closed.starts_with("coven's database can't be read: "), "{closed}");
    });
}

/// A failed read is no pass's end, and neither is the unchanged row the query
/// gives after it: only a row that differs from the last one read is.
#[test]
fn a_row_read_again_after_a_failed_read_ends_no_pass() {
    let mut heard = Heard::new((None, None));
    heard.hear(Err(crate::DbError::unreadable("the sync status".to_string(), "a failed read")));
    assert!(heard.unread.is_some());
    heard.hear(Ok((None, None)));
    assert_eq!((heard.ended.as_deref(), heard.unread.as_deref()), (None, None));
    heard.hear(Ok((Some(coven::LastPass::Synced), Some(1))));
    assert_eq!(heard.ended.as_deref(), Some("synced, last synced at Some(1)"));
}
