//! Sync: storage setup and its failures, starting, reconnecting and retrying,
//! the upload pause, and signing in to a provider.

use super::*;
use crate::manager::tests::*;
use crate::test_libraries::TestLibrary;
use bae_records::test_fixtures::library_rows;
use bae_util::test_files::TestFolder;
use coven::Storage;

#[path = "sync_tests/access_key.rs"]
mod access_key;
#[path = "sync_tests/copy_behind.rs"]
mod copy_behind;
#[path = "sync_tests/storage_setup.rs"]
mod storage_setup;

/// An original changed since its import fails its release's move, even one
/// that kept its size and modification time: the upload checks what it reads
/// against the hashes the import's read recorded, so coven records the
/// original as changed, and no file switches to the cloud.
#[tokio::test]
async fn an_original_changed_since_its_import_fails_the_move() {
    let (manager, temp, release, _file_id) = queued_upload_fixture("changed").await;
    manager.library.manager().start().unwrap();
    let path = temp.path().join("changed/a.flac");
    let modified = temp.metadata(&path).modified().unwrap();
    temp.write(&path, vec![b'b'; 1000]);
    temp.open_with(&path, std::fs::OpenOptions::new().write(true)).set_modified(modified).unwrap();
    assert_eq!(manager.library.transfers().drain_uploads_expecting_work().await.unwrap(), 0);

    pending_records_until(manager.library.manager(), |records| {
        records.iter().any(|record| {
            matches!(
                &record.reason,
                coven::PendingReason::Original {
                    failure: coven::FileSourceFailure::Changed,
                    path: failed,
                } if *failed == path
            )
        })
    })
    .await;
    assert!(release_files(manager.library.manager(), &release.id)
        .await
        .iter()
        .all(|file| !file.stored));
}

#[tokio::test]
async fn failed_storage_setup_keeps_the_library_unconfigured() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    test.storage.set_online(false);
    manager
        .store
        .setup_s3_storage(
            test.storage.config(),
            "key".into(),
            coven::SecretText::new("secret".into()),
            &|_| (),
        )
        .await
        .expect_err("offline storage cannot be set up");
    assert!(!manager.is_sync_configured().await.unwrap());
    assert_eq!(manager.store.store_name().await.unwrap(), "Test Library");
}

#[tokio::test]
async fn a_local_library_does_not_need_storage_for_its_rows() {
    let (manager, _temp, album, release) = manager_with_release().await;
    assert!(!manager.library.manager().is_sync_configured().await.unwrap());
    assert!(find_album(manager.library.manager(), &album.id).await.is_some());
    assert!(find_release(manager.library.manager(), &release.id).await.is_some());
}

#[tokio::test]
async fn reconnect_sync_starts_nothing_for_a_library_with_no_provider() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    manager.reconnect_sync().await.unwrap();
    let status = manager.sync_status().await.unwrap();
    assert_eq!(status.coven.state, coven::SyncState::NotSynced);
    assert!(status.error.is_none());
}

#[tokio::test]
async fn startup_and_retry_publish_the_native_connection_status() {
    let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let (test, _temp) = setup_test_manager_with_clock(clock).await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    test.storage.set_online(false);
    manager.start().unwrap();
    let mut values = manager.subscribe_sync_status();
    manager.attach_and_start_sync_at_startup().await;
    // Nothing waits to send, and the fixed clock never reaches the next idle
    // pass, so a pass is asked for: it meets storage offline.
    manager.store.sync_now();
    crate::followed::value_matching(&mut values, |value| {
        matches!(
            value.shown_pass(),
            Some(coven::LastPass::Failed { .. } | coven::LastPass::Offline { .. })
        )
    })
    .await;
    assert_eq!(
        manager.sync_status().await.unwrap().retry_effect,
        coven::RetryEffect::Pass,
        "the loop keeps the failed connection retryable"
    );
    test.storage.set_online(true);
    // The failed pass left the connection backing off. The clock is fixed, so
    // the backoff ends only by the person's retry, which also answers when
    // the pass it runs has ended. Moving the clock instead would race the
    // loop arming its wait: a wait armed after the move waits from the new
    // time, and a fixed clock never reaches it.
    manager.retry_now().await.unwrap().await;
    crate::followed::value_matching(&mut values, |value| {
        value.coven.state == coven::SyncState::Synced
    })
    .await;
    manager.close().await.unwrap();
}

/// A running loop backing off after a failed connection runs its next pass at
/// once on Reconnect. The clock is fixed, so the backoff ends only if
/// Reconnect ends it.
#[tokio::test]
async fn reconnect_sync_runs_the_pass_a_backing_off_loop_was_waiting_for() {
    let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let (test, _temp) = setup_test_manager_with_clock(clock).await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    test.storage.set_online(false);
    manager.start().unwrap();
    let mut values = manager.subscribe_sync_status();
    manager.attach_and_start_sync_at_startup().await;
    // Nothing waits to send, and the fixed clock never reaches the next idle
    // pass, so a pass is asked for: it meets storage offline.
    manager.store.sync_now();
    crate::followed::value_matching(&mut values, |value| {
        matches!(
            value.shown_pass(),
            Some(coven::LastPass::Failed { .. } | coven::LastPass::Offline { .. })
        )
    })
    .await;
    assert_eq!(manager.sync_status().await.unwrap().retry_effect, coven::RetryEffect::Pass);
    test.storage.set_online(true);
    manager.reconnect_sync().await.unwrap();
    // A guard so a pass stuck behind the backoff fails instead of hanging.
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        crate::followed::value_matching(&mut values, |value| {
            value.coven.state == coven::SyncState::Synced
        }),
    )
    .await
    .expect("reconnect ran the pass without waiting out the backoff");
    manager.close().await.unwrap();
}

/// A launch whose start failed records why in the failure's own category —
/// a keychain locked for this session reads as locked, not as an internal
/// failure, on a device whose storage credentials are gone, whose start reads
/// custody for them —
/// and a retry that gets under way supersedes it: the recorded error clears as
/// the retry starts, so the status line reflects the attempt in flight instead
/// of the one that already failed.
#[tokio::test]
async fn reconnect_sync_clears_the_failure_it_retries() {
    let (test, temp) = setup_test_manager().await;
    connect_test_cloud(&test).await;
    let manager = reopen_without_credentials(test, &temp).await;
    manager.library.manager().start().unwrap();
    manager.installation.fail_next_keychain_operation();
    manager.library.manager().attach_and_start_sync_at_startup().await;
    let recorded = manager
        .library
        .manager()
        .sync_status()
        .await
        .unwrap()
        .error
        .expect("the failed startup connect is recorded");
    let bae_diagnostics::UiError::Diagnostic { category, .. } = &recorded;
    assert_eq!(
        *category,
        bae_diagnostics::UiErrorCategory::KeyringLocked,
        "a keychain refused for this session reads as locked: {recorded:?}"
    );

    manager.library.manager().reconnect_sync().await.expect("the keychain answers the retry");
    assert!(
        manager.library.manager().sync_status().await.unwrap().error.is_none(),
        "the stale failure is gone the moment the retry runs"
    );
    manager.library.manager().close().await.unwrap();
}

/// A launch whose start failed with storage set up on this device, here
/// because this session forgot the store keys, leaves sync not running and
/// offers Reconnect beside why. Without storage set up on this device, as
/// when its credentials are gone, a failed start offers no Reconnect: there
/// is no sync to start, and signing in again is the way back.
#[tokio::test]
async fn a_failed_start_offers_reconnect_only_with_storage_set_up() {
    let (test, temp) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    manager.store.forget_store_keys().await.unwrap();
    manager.start().unwrap();
    manager.attach_and_start_sync_at_startup().await;
    let status = manager.sync_status().await.unwrap();
    assert_ne!(status.shown().status, bae_sync_status::SyncStatusWord::NotSynced, "{status:?}");
    assert_eq!(status.retry_effect, coven::RetryEffect::NotSyncing, "{status:?}");
    assert!(status.error.is_some(), "the failed start is recorded: {status:?}");
    assert_eq!(status.shown().fix, Some(bae_sync_status::SyncFix::Reconnect), "{status:?}");

    let manager = reopen_without_credentials(test, &temp).await;
    manager.library.manager().start().unwrap();
    manager.installation.fail_next_keychain_operation();
    manager.library.manager().attach_and_start_sync_at_startup().await;
    let status = manager.library.manager().sync_status().await.unwrap();
    assert!(status.error.is_some(), "the failed start is recorded: {status:?}");
    assert_ne!(status.shown().fix, Some(bae_sync_status::SyncFix::Reconnect), "{status:?}");
    manager.library.manager().close().await.unwrap();
}

/// A device whose start failed, here on a keychain locked for the session
/// while its storage credentials were gone, signs in to its storage again:
/// the setup starts sync, and the failed start stops showing as the status
/// says sync runs, never beside it.
#[tokio::test]
async fn a_storage_setup_ends_the_failed_start_before_it() {
    let (test, temp) = setup_test_manager().await;
    connect_test_cloud(&test).await;
    let manager = reopen_without_credentials(test, &temp).await;
    manager.library.manager().start().unwrap();
    manager.installation.fail_next_keychain_operation();
    manager.library.manager().attach_and_start_sync_at_startup().await;
    let failed = manager.library.manager().sync_status().await.unwrap();
    assert!(
        matches!(failed.coven.state, coven::SyncState::SignedOut { cause: None, .. }),
        "{failed:?}"
    );
    assert!(failed.error.is_some(), "the failed start is recorded: {failed:?}");

    let mut values = manager.library.manager().subscribe_sync_status();
    manager
        .library
        .sync_status()
        .save_s3_config(storage_setup::memory_s3_config(&manager), &|_| ())
        .await
        .unwrap();
    let synced = crate::followed::value_matching(&mut values, |value| {
        // The setup call ends the failed start as it begins, before the
        // setup starts sync.
        assert!(
            value.shown().status == bae_sync_status::SyncStatusWord::NotSynced
                || value.error.is_none(),
            "sync set up shows a failed start: {value:?}"
        );
        value.coven.state == coven::SyncState::Synced
    })
    .await;
    assert_eq!(synced.shown().status, bae_sync_status::SyncStatusWord::Synced, "{synced:?}");
    manager.library.manager().close().await.unwrap();
}

/// A start that gets under way ends the failed start before it even when its
/// pass ends the way the last one did: here the last pass synced on a clock
/// that never moves, so the next one syncs at the same time again and
/// changes none of how passes ended.
#[tokio::test]
async fn a_start_whose_pass_ends_as_the_last_did_ends_the_failed_start() {
    let (manager, _temp, _clock) = library_on_a_stopped_clock().await;
    manager.library.manager().store.forget_store_keys().await.unwrap();
    manager.library.manager().attach_and_start_sync_at_startup().await;
    assert!(
        manager.library.manager().sync_status().await.unwrap().error.is_some(),
        "the start without the store keys failed"
    );

    manager.library.manager().store.unlock_store_key().await.unwrap();
    manager.library.manager().attach_and_start_sync().await.unwrap();
    let status = manager.library.manager().sync_status().await.unwrap();
    assert!(status.error.is_none(), "a start under way shows the failed one: {status:?}");
    manager.library.manager().close().await.unwrap();
}

// Retry now against coven's own retry effect: each failure coven retries runs
// a pass when retried; each failure only the person can clear, and a
// provider's cooldown, runs none, since coven answers the retry at once.

/// Follow the status until `accept` takes it.
async fn status_until(
    manager: &TestManager,
    accept: impl Fn(&bae_sync_status::SyncStatusSnapshot) -> bool,
) -> bae_sync_status::SyncStatusSnapshot {
    let mut values = manager.library.manager().subscribe_sync_status();
    crate::followed::value_matching(&mut values, accept).await
}

/// The next request fails as `failure`, answered with HTTP `response`, or
/// with no answer when `None`.
fn next_request_fails(failure: coven::StorageFailure, response: Option<u16>) -> coven::Faults {
    coven::Faults { fail_next: 1, failure, response, ..coven::Faults::none() }
}

/// Fail the next pass with `faults`, then follow the status until it lists
/// the connection's record coven saved for the failure and `shown` takes
/// it: a failure a person must see names coven's sync state, while one coven
/// retries by itself may name none. Storage works again afterwards, so only
/// coven's wait stands between the library and its next pass.
async fn fail_a_pass(
    manager: &TestManager,
    faults: coven::Faults,
    shown: impl Fn(&bae_sync_status::SyncStatusSnapshot) -> bool,
) -> bae_sync_status::SyncStatusSnapshot {
    let mut values = manager.library.manager().subscribe_sync_status();
    manager.storage.set_faults(faults).await;
    manager.library.manager().store.sync_now();
    pending_records_until(manager.library.manager(), |records| {
        records.iter().any(|record| record.subject == coven::PendingSubject::Connection)
    })
    .await;
    let failed = crate::followed::value_matching(&mut values, shown).await;
    manager.storage.set_faults(coven::Faults::none()).await;
    failed
}

/// Storage that can't be reached shows as sync's failure, in the network's
/// class.
#[tokio::test]
async fn an_unreachable_storage_shows_as_syncs_failure() {
    let (manager, _temp_dir, _clock) = library_on_a_stopped_clock().await;
    let failed =
        fail_a_pass(&manager, next_request_fails(coven::StorageFailure::Network, None), |value| {
            matches!(value.shown_pass(), Some(coven::LastPass::Offline { .. }))
        })
        .await;
    let Some(bae_diagnostics::UiError::Diagnostic { category, .. }) = failed.failure() else {
        panic!("an offline pass is sync's failure");
    };
    assert_eq!(category, bae_diagnostics::UiErrorCategory::Network);
    manager.library.manager().close().await.unwrap();
}

/// A device stopped at a slot only a newer app reads shows that as sync's
/// failure.
#[test]
fn a_blocked_slot_shows_as_syncs_failure() {
    crate::test_libraries::run_two_device_test(async |devices| {
        let manager = devices.a().manager();
        let album = create_test_album();
        manager.records.insert_album(&album).await.unwrap();
        devices.converge_rows(library_rows::every_album).await;

        let raised = crate::SCHEMA.raised_by(bae_records::WORKS_BY_TITLE);
        devices.a_mut().reopen_with(raised).await;
        let other = create_test_album();
        devices.a().manager().records.insert_album(&other).await.unwrap();
        devices.a().manager().store.sync_now();

        let b = devices.b();
        b.wait_until("the second device stopping for the update", || async {
            let status = b.manager().sync_status().await.unwrap();
            matches!(status.shown_pass(), Some(coven::LastPass::Blocked { .. }))
        })
        .await;
        let status = b.manager().sync_status().await.unwrap();
        assert!(status.failure().is_some());
    });
}

/// A failure coven retries by itself is retried by a pass at once, which
/// syncs. A missing object fails no pass, so it is none of these: the pass
/// reads it as absent.
async fn a_retried_failure_is_cleared_by_a_pass_that_syncs(
    failure: coven::StorageFailure,
    response: Option<u16>,
) {
    let (manager, _temp_dir, _clock) = library_on_a_stopped_clock().await;
    let failed = fail_a_pass(&manager, next_request_fails(failure, response), |_| true).await;
    assert_eq!(failed.retry_effect, coven::RetryEffect::Pass);
    let requests = manager.storage.request_trace().len();
    let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        manager.library.manager().retry_now().await.unwrap().await
    })
    .await
    .expect("the retry's pass ends");
    assert!(
        matches!(answer, bae_sync_status::SyncRetryOutcome::Synced),
        "{failure:?} {response:?}: {answer:?}"
    );
    assert!(
        manager.storage.request_trace().len() > requests,
        "{failure:?} {response:?}: the retry ran a pass"
    );
    manager.library.manager().close().await.unwrap();
}

#[tokio::test]
async fn an_unreachable_storage_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(coven::StorageFailure::Network, None).await;
}

#[tokio::test]
async fn a_server_error_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(coven::StorageFailure::Network, Some(500))
        .await;
}

#[tokio::test]
async fn an_unavailable_service_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(coven::StorageFailure::Network, Some(503))
        .await;
}

#[tokio::test]
async fn throttling_without_a_cooldown_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(
        coven::StorageFailure::RateLimited,
        Some(429),
    )
    .await;
}

#[tokio::test]
async fn a_conflict_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(coven::StorageFailure::Conflict, Some(409))
        .await;
}

#[tokio::test]
async fn an_expired_upload_session_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(
        coven::StorageFailure::SessionExpired,
        Some(404),
    )
    .await;
}

#[tokio::test]
async fn full_storage_is_cleared_by_a_pass_that_syncs() {
    a_retried_failure_is_cleared_by_a_pass_that_syncs(
        coven::StorageFailure::QuotaExceeded,
        Some(507),
    )
    .await;
}

/// A failure only the person can clear, or that never retries, holds every
/// pass: a retry answers with the failure at once, sending nothing to
/// storage. Each failure is a test of its own, since a held pass stays held
/// and the next failure needs a library that has none.
async fn a_failure_the_person_clears_holds_every_pass(
    failure: coven::StorageFailure,
    response: Option<u16>,
) {
    let (manager, _temp_dir, _clock) = library_on_a_stopped_clock().await;
    let failed = fail_a_pass(&manager, next_request_fails(failure, response), |value| {
        matches!(value.shown_pass(), Some(coven::LastPass::Failed { .. }))
    })
    .await;
    assert_eq!(failed.retry_effect, coven::RetryEffect::Failed);
    let requests = manager.storage.request_trace().len();
    let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        manager.library.manager().retry_now().await.unwrap().await
    })
    .await
    .expect("a held pass answers the retry at once");
    assert!(
        matches!(answer, bae_sync_status::SyncRetryOutcome::Failed(_)),
        "{failure:?} {response:?}: {answer:?}"
    );
    assert_eq!(
        manager.storage.request_trace().len(),
        requests,
        "{failure:?} {response:?}: no pass ran"
    );
    manager.library.manager().close().await.unwrap();
}

#[tokio::test]
async fn a_refused_login_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(coven::StorageFailure::Authentication, Some(401))
        .await;
}

#[tokio::test]
async fn a_denied_permission_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(
        coven::StorageFailure::PermissionDenied,
        Some(403),
    )
    .await;
}

#[tokio::test]
async fn a_missing_container_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(
        coven::StorageFailure::ContainerNotFound,
        Some(404),
    )
    .await;
}

#[tokio::test]
async fn clock_skew_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(coven::StorageFailure::ClockSkew, Some(403)).await;
}

#[tokio::test]
async fn a_protocol_failure_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(coven::StorageFailure::Protocol, Some(503)).await;
}

#[tokio::test]
async fn a_refused_request_holds_every_pass() {
    a_failure_the_person_clears_holds_every_pass(coven::StorageFailure::Refused, Some(400)).await;
}

/// Storage refuses permission, the person gives it back, and Reconnect runs a
/// pass that syncs, though sync runs already and a retry would run none.
#[tokio::test]
async fn reconnect_sync_tries_again_a_refused_permission() {
    let (manager, _temp_dir, _clock) = library_on_a_stopped_clock().await;
    let failed = fail_a_pass(
        &manager,
        next_request_fails(coven::StorageFailure::PermissionDenied, Some(403)),
        |value| matches!(value.shown_pass(), Some(coven::LastPass::Failed { .. })),
    )
    .await;
    assert_eq!(failed.retry_effect, coven::RetryEffect::Failed);
    manager.library.manager().reconnect_sync().await.unwrap();
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        status_until(&manager, |value| value.coven.state == coven::SyncState::Synced),
    )
    .await
    .expect("reconnect ran a pass");
    manager.library.manager().close().await.unwrap();
}

/// A 429 asking every request to wait ten minutes holds every pass while the
/// wait lasts: a retry only says when it ends. Once it ends a retry runs a
/// pass that syncs.
#[tokio::test]
async fn a_provider_cooldown_holds_every_pass_until_it_ends() {
    let (manager, _temp_dir, clock) = library_on_a_stopped_clock().await;
    let cooling = fail_a_pass(
        &manager,
        coven::Faults {
            retry_after: Some(600),
            ..next_request_fails(coven::StorageFailure::RateLimited, Some(429))
        },
        |value| matches!(value.retry_effect, coven::RetryEffect::CoolingDown { .. }),
    )
    .await;
    let ends = std::time::UNIX_EPOCH + std::time::Duration::from_secs(600);
    assert_eq!(cooling.retry_effect, coven::RetryEffect::CoolingDown { until: ends });
    let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        manager.library.manager().retry_now().await.unwrap().await
    })
    .await
    .expect("a cooldown answers the retry at once");
    assert!(
        matches!(answer, bae_sync_status::SyncRetryOutcome::CoolingDown { until } if until == ends),
        "{answer:?}"
    );

    // The pass the cooldown's end lets run finds storage unreachable, so a
    // failure a retry clears holds work back.
    manager.storage.set_faults(next_request_fails(coven::StorageFailure::Network, None)).await;
    clock.set(ends + std::time::Duration::from_secs(1));
    let offline = status_until(&manager, |value| {
        matches!(value.shown_pass(), Some(coven::LastPass::Offline { .. }))
    })
    .await;
    assert_eq!(offline.retry_effect, coven::RetryEffect::Pass);
    manager.storage.set_faults(coven::Faults::none()).await;
    let requests = manager.storage.request_trace().len();
    let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        manager.library.manager().retry_now().await.unwrap().await
    })
    .await
    .expect("the retry's pass ends");
    assert!(matches!(answer, bae_sync_status::SyncRetryOutcome::Synced), "{answer:?}");
    assert!(manager.storage.request_trace().len() > requests, "the retry ran a pass");
    manager.library.manager().close().await.unwrap();
}

/// An upload a server error refused waits on coven's backoff, which a
/// stopped clock never ends; retrying ends the wait, and the file uploads.
#[tokio::test]
async fn retrying_a_refused_upload_uploads_it() {
    let (manager, temp_dir, _clock) = library_on_a_stopped_clock().await;
    manager.library.manager().store.set_uploads_paused(true).await.unwrap();
    let release = insert_release_with_queued_uploads(
        &manager.library,
        &temp_dir,
        "refused",
        "Test Album",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    manager
        .storage
        .set_faults(coven::Faults {
            refuse_file_uploads: 1,
            failure: coven::StorageFailure::Network,
            response: Some(500),
            ..coven::Faults::none()
        })
        .await;
    manager.library.manager().store.set_uploads_paused(false).await.unwrap();

    pending_records_until(manager.library.manager(), |records| {
        records
            .iter()
            .any(|record| record.cause.as_deref().is_some_and(|text| text.contains("500")))
    })
    .await;
    let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        manager.library.manager().retry_now().await.unwrap().await
    })
    .await
    .expect("the retry's pass ends");
    assert!(matches!(answer, bae_sync_status::SyncRetryOutcome::Synced), "{answer:?}");
    let mut queued = bae_records::records::queued_uploads::subscribe_queued_file_count(
        &manager.library.manager().store,
        &release.id,
    );
    crate::manager::tests::read_until(&mut queued, |count| *count == 0).await;
    pending_records_until(manager.library.manager(), <[_]>::is_empty).await;
    manager.library.manager().close().await.unwrap();
}

/// Whether uploads are paused reads from coven's pause, with nothing queued
/// too, and follows each change.
#[tokio::test]
async fn the_upload_pause_follows_each_change_with_an_empty_queue() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut paused = manager.store.subscribe_uploads_paused();
    assert!(!paused.next_inline().await.unwrap().unwrap());
    manager.store.set_uploads_paused(true).await.unwrap();
    assert!(paused.next_inline().await.unwrap().unwrap());
    assert!(manager.store.uploads_paused().await.unwrap());
    manager.store.set_uploads_paused(false).await.unwrap();
    assert!(!paused.next_inline().await.unwrap().unwrap());
}

/// Whether files move only on unmetered networks reads from coven's setting
/// and follows each change.
#[tokio::test]
async fn the_unmetered_only_setting_follows_each_change() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut unmetered_only = manager.store.subscribe_unmetered_only();
    assert!(!unmetered_only.next_inline().await.unwrap().unwrap());
    manager.store.set_unmetered_only(true).await.unwrap();
    assert!(unmetered_only.next_inline().await.unwrap().unwrap());
    manager.store.set_unmetered_only(false).await.unwrap();
    assert!(!unmetered_only.next_inline().await.unwrap().unwrap());
}

/// Close `manager`, delete this device's storage credentials as a keychain
/// entry deleted by hand does, and open the library again: its location
/// stays recorded, with no storage set up on this device.
async fn reopen_without_credentials(manager: TestManager, temp_dir: &TestFolder) -> TestManager {
    let store = manager.library.manager().store.store_id();
    manager.library.manager().close().await.unwrap();
    manager.installation.lose_storage_credentials(store).unwrap();
    let app_dir = bae_app_dir::AppDir::at(temp_dir.path()).unwrap();
    let sources = crate::test_libraries::TestSources::system();
    let handle = bae_store::configure_store(sources.builder(&manager.installation), crate::SCHEMA)
        .storage_connector(manager.storage.clone())
        .open(store, |_| ())
        .await
        .unwrap();
    let library = TestLibrary::open(
        sources.store(handle),
        app_dir,
        manager.fakes.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    TestManager {
        library,
        fakes: manager.fakes,
        storage: manager.storage,
        installation: manager.installation,
    }
}
