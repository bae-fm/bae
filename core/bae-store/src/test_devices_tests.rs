use super::*;

/// What a record that has heard no pass end says first.
const NONE_ENDED: &str = "no pass has ended since this record began";

/// The record says in words that no pass has ended and that none is owed
/// while sync is stopped, that a pass held at its storage is running, and then
/// how a pass that found the device offline ended. Its report names the pending
/// records, or why they can't be read once the store is closed.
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
        assert!(stopped.ends_with("; no pass is running or owed now"), "{stopped}");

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
        let mut latest = cycles.latest.clone();
        tokio::time::timeout(
            HANG_GUARD,
            latest.wait_for(|end| end.as_ref().is_some_and(|end| end.starts_with("offline: "))),
        )
        .await
        .unwrap()
        .unwrap();
        let offline = cycles.report().await;
        assert!(offline.starts_with("the last pass to end: offline: "), "{offline}");
        assert!(offline.contains("; pending: ["), "{offline}");

        store.close().await.unwrap();
        let closed = cycles.report().await;
        assert!(closed.contains("; the pending records can't be read: "), "{closed}");
    });
}
