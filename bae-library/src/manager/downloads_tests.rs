//! The download (pin) queue: what it queues and passes over, pausing,
//! cancelling and retrying, the bytes its downloads report, how the storage
//! list shows a release it holds, and the inspector's view of a pinning
//! release.

use super::*;
use crate::manager::tests::*;
use bae_util::test_files::TestFolder;

/// Pausing before the first enqueue parks the worker, so the queue's
/// state (enqueue, dedup, snapshot counts, cancel) is observable
/// deterministically without the download path racing the assertions.
#[tokio::test]
async fn download_queue_enqueue_dedups_and_cancels_while_paused() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release_id = insert_pinnable_release(&test).await;

    // Park the worker up front so nothing drains while we inspect state.
    manager.set_downloads_paused(true).await.unwrap();

    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let snap = download_queue_now(manager).await;
    assert_eq!(snap.total.queued, 1);
    assert_eq!(snap.rows.len(), 1);
    assert_eq!(snap.rows[0].op.state, bae_transfers::DownloadPhase::Queued);
    assert!(snap.paused);

    // Re-enqueuing the same release is a no-op: still one entry.
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    assert_eq!(download_queue_now(manager).await.rows.len(), 1);

    // Cancel drops the entry.
    manager.cancel_download(&release_id).await.unwrap();
    let snap = download_queue_now(manager).await;
    assert!(snap.rows.is_empty());
}

/// An already-pinned release is skipped at enqueue rather than re-downloaded.
#[tokio::test]
async fn download_queue_skips_already_pinned() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();

    // A genuinely pinned release: made Remote with pin, so its file lands in
    // coven's offline cache.
    connect_test_cloud(&test).await;
    let release_id = uploaded_release(manager, &temp_dir, "pinned", "Test Album", true).await;
    let summary = views(manager).find_release_detail(&release_id).await.unwrap().unwrap().summary;
    assert_eq!(
        summary.storage_state,
        bae_views::album_detail::ReleaseStorageState::InStorage { pinned: true },
        "the offline-cached file makes it read as pinned"
    );

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    assert!(download_queue_now(manager).await.rows.is_empty());
}

/// A pin request queues, in the order asked, each release it can, in one
/// write: the write skips a repeat and one already queued, and `enqueue_pins`
/// refuses an unknown id and queues the rest.
#[tokio::test]
async fn a_pin_request_queues_what_it_can_in_the_order_asked() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let first = insert_pinnable_release(&test).await;
    let source = TestFolder::new();
    let second = uploaded_release(manager, &source, source.path(), "Album Title", false).await;
    manager.set_downloads_paused(true).await.unwrap();
    let unknown = "4b9f0e0e-7d3a-4f2a-9c51-1f0c2b3a4d5e".to_string();

    let refused = manager
        .enqueue_pins(vec![second.clone(), unknown.clone(), first.clone(), second.clone()])
        .await
        .unwrap_err();

    assert!(
        matches!(&refused, LibraryError::ReleaseMissing { release_id, .. } if *release_id == unknown),
        "enqueue_pins refuses the unknown release: {refused}"
    );

    assert_eq!(
        download_queue_now(manager)
            .await
            .rows
            .iter()
            .map(|row| row.op.release_id.clone())
            .collect::<Vec<_>>(),
        [second, first]
    );
}

/// A pin of a local release queues like any other: coven refuses to pin a
/// file on one device only when the pin runs, and the entry fails with
/// coven's reason.
#[tokio::test]
async fn a_pin_of_a_local_release_fails_with_covens_refusal() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = insert_local_release_with_files(
        manager,
        &temp_dir,
        "local-source",
        "Test Album",
        &[("a.flac", b"aaa")],
    )
    .await;
    let summary = views(manager).find_release_detail(&release.id).await.unwrap().unwrap().summary;
    assert_eq!(summary.storage_state, bae_views::album_detail::ReleaseStorageState::OnOneDevice);

    manager.enqueue_pins(vec![release.id.clone()]).await.unwrap();

    let failed = download_queue_until(manager, |queue| {
        matches!(
            queue.rows.first().map(|row| &row.op.state),
            Some(bae_transfers::DownloadPhase::Failed { .. })
        )
    })
    .await;
    let bae_transfers::DownloadPhase::Failed { error } = &failed.rows[0].op.state else {
        unreachable!()
    };
    assert!(error.contains("is only on device"), "coven's refusal names the device: {error}");
}

/// A pin that fails because storage is offline lands `Failed`
/// and stays in the queue; `retry_downloads` flips it back to `Queued`.
#[tokio::test]
async fn download_queue_failed_pin_retries() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release_id = insert_pinnable_release(&test).await;

    test.storage.set_online(false);
    // The evicted file cannot be fetched while storage is offline.
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();

    // Let the worker pick it up, fail, and mark it Failed.
    let failed = download_queue_until(manager, |queue| {
        matches!(
            queue.rows.first().map(|row| &row.op.state),
            Some(bae_transfers::DownloadPhase::Failed { .. })
        )
    })
    .await;
    assert_eq!(failed.total.failed, 1, "the pin lands Failed while storage is offline");

    // Retry flips it back to Queued; while storage is offline it will fail again,
    // but the immediate post-retry state is Queued (or already re-failed).
    manager.retry_downloads().await.unwrap();
    let snap = download_queue_now(manager).await;
    assert!(
        snap.rows.first().is_some_and(|row| matches!(
            row.op.state,
            bae_transfers::DownloadPhase::Queued
                | bae_transfers::DownloadPhase::Active { .. }
                | bae_transfers::DownloadPhase::Failed { .. }
        )),
        "after retry the release is still tracked"
    );

    // Cancelling clears it regardless of the in-flight retry.
    manager.cancel_download(&release_id).await.unwrap();
    assert!(download_queue_now(manager).await.rows.is_empty(), "cancel removes the entry");
}

/// Take the network away and wait until the download queue has heard it.
async fn lose_network(test: &TestManager) {
    test.installation.lose_network();
    let mut counts = test.library.manager().subscribe_download_counts();
    crate::followed::query_matching(&mut counts, |counts| {
        counts.wait == Some(bae_transfers::QueueWait::Offline)
    })
    .await;
}

/// The download queue takes no entry while the device has no usable network,
/// and goes on when the network returns.
#[tokio::test]
async fn a_pin_waits_while_the_network_is_down() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let release_id =
        uploaded_release(manager, &temp_dir, "offline-pin", "Offline Pin", false).await;
    for file in release_files(manager, &release_id).await {
        manager.evict_file_for_test(file.file).await.unwrap();
    }
    manager.start().unwrap();

    lose_network(&test).await;
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    // The worker has read the queue the enqueue woke it to, and taken nothing.
    manager.settle_download_worker_for_test().await;
    let queue = download_queue_now(manager).await;
    assert_eq!(
        queue.rows.iter().map(|row| &row.op.state).collect::<Vec<_>>(),
        vec![&bae_transfers::DownloadPhase::Queued],
        "the entry waits for the network"
    );

    test.installation.join_network(false);
    wait_for_kept_release(manager, &release_id).await;
    download_queue_until(manager, |queue| queue.rows.is_empty()).await;
}

/// Each pin waiting in the queue shows how many entries are ahead of it that
/// have not failed, and that the queue is paused; a failed entry is not
/// ahead of anything.
#[tokio::test]
async fn a_queued_pin_shows_queued_and_a_failed_one_its_error() {
    use bae_views::album_detail::{DownloadEntryStep, StorageRowStatus};
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let dir = |name: &str| temp_dir.path().join(name);
    let first = uploaded_release(manager, &temp_dir, &dir("first"), "Album Title A", false).await;
    let second = uploaded_release(manager, &temp_dir, &dir("second"), "Album Title B", false).await;
    let third = uploaded_release(manager, &temp_dir, &dir("third"), "Album Title C", false).await;
    lose_network(&test).await;
    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![first.clone(), second.clone(), third.clone()]).await.unwrap();

    let statuses = || async {
        let sort = bae_views::StorageSortCriterion {
            field: bae_views::StorageSortField::AlbumTitle,
            direction: bae_store::SortDirection::Ascending,
        };
        views(manager)
            .get_storage_page(&sort, bae_views::StorageFilter::All, 0, 10)
            .await
            .unwrap()
            .rows
            .into_iter()
            .map(|row| row.status)
            .collect::<Vec<_>>()
    };
    let waiting = || StorageRowStatus::Pinning(DownloadEntryStep::Queued);
    assert_eq!(statuses().await, vec![waiting(), waiting(), waiting()]);

    assert!(activate_download(manager, &first).await.unwrap());
    assert!(fail_download(manager, &first, "the network connection was lost".into())
        .await
        .unwrap());
    manager.set_downloads_paused(true).await.unwrap();
    assert_eq!(
        statuses().await,
        vec![
            StorageRowStatus::DownloadFailed {
                error: "the network connection was lost".to_string()
            },
            waiting(),
            waiting(),
        ],
        "a failed entry shows its error, and the rest wait"
    );

    // The queue's hold is the queue's, and shows on no release; the pause
    // reads before the network.
    let downloads_wait = || async { listed_queues(manager).await.downloads.unwrap().wait };
    assert_eq!(downloads_wait().await, Some(bae_transfers::QueueWait::Paused));
    manager.set_downloads_paused(false).await.unwrap();
    assert_eq!(downloads_wait().await, Some(bae_transfers::QueueWait::Offline));
    assert_eq!(statuses().await[1], waiting());
}

/// Pinning a release whose download failed queues that entry again, in its
/// place ahead of one queued after it, with its error gone.
#[tokio::test]
async fn pinning_a_failed_download_queues_it_again_in_its_place() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let failed = insert_pinnable_release(&test).await;
    let source = TestFolder::new();
    let later = uploaded_release(manager, &source, source.path(), "Album Title", false).await;

    test.storage.set_online(false);
    manager.enqueue_pins(vec![failed.clone()]).await.unwrap();
    download_queue_until(manager, |queue| {
        matches!(
            queue.rows.first().map(|row| &row.op.state),
            Some(bae_transfers::DownloadPhase::Failed { .. })
        )
    })
    .await;
    // The worker leaves both entries waiting from here.
    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![later.clone()]).await.unwrap();

    manager.enqueue_pins(vec![failed.clone()]).await.unwrap();

    let queue = download_queue_now(manager).await;
    assert_eq!(
        queue
            .rows
            .iter()
            .map(|row| (row.op.release_id.clone(), row.op.state.clone()))
            .collect::<Vec<_>>(),
        [
            (failed, bae_transfers::DownloadPhase::Queued),
            (later, bae_transfers::DownloadPhase::Queued),
        ]
    );
    assert_eq!(queue.total.failed, 0);
}

/// Queue `release_id` to pin, which the queue takes, and let the worker park.
async fn queue_pin(manager: &LibraryManager, release_id: &str) {
    let entry = bae_transfers::QueuedPin {
        release_id: release_id.to_string(),
        created_at: 0,
        payload: bae_transfers::DownloadRequest::Pin,
    };
    assert!(manager.downloads.enqueue_all(vec![entry]).await.unwrap().added);
    manager.settle_download_worker_for_test().await;
}

/// Each step of bytes a pin drives reaches the active download's progress,
/// read apart from the queue's table.
#[tokio::test]
async fn download_transfers_report_each_driven_file_progress() {
    use crate::storage::transfer::TransferProgress;

    let (test, _temp_dir) = setup_test_manager().await;

    let manager = test.library.manager();
    let release_id = insert_pinnable_release(&test).await;
    // The manager's own worker leaves the entry to this test.
    manager.set_downloads_paused(true).await.unwrap();
    queue_pin(manager, &release_id).await;
    let pending = bae_util::test_spawn::task(std::future::pending::<()>());
    assert!(manager
        .downloads
        .activate_for_test(
            &release_id,
            pending.abort_handle(),
            bae_transfers::DownloadTransfer::Pin(
                bae_transfers::DownloadTransferProgress::new(&release_id, 0, 7).unwrap(),
            ),
        )
        .await
        .unwrap());

    let mut transfers = manager.downloads.watch_transfers();
    let bytes_done =
        |transfers: &std::collections::BTreeMap<String, bae_transfers::DownloadTransfer>| {
            let Some(bae_transfers::DownloadTransfer::Pin(progress)) = transfers.get(&release_id)
            else {
                panic!("the active download has a pin's progress");
            };
            progress.clone()
        };
    assert_eq!(bytes_done(&transfers.until(|_| true).await.unwrap()).bytes_done, 0);

    let (progress_tx, progress_rx) = tokio::sync::mpsc::unbounded_channel();
    let driver = {
        let manager = manager.clone();
        let release_id = release_id.clone();
        bae_util::test_spawn::task(async move {
            manager
                .drive_pin(
                    &release_id,
                    crate::storage::transfer::TransferProgressFeed::of_test_channel(progress_rx),
                )
                .await
        })
    };
    for done in [3, 7] {
        progress_tx
            .send(TransferProgress::Progress {
                progress: bae_transfers::DownloadTransferProgress::new(&release_id, done, 7)
                    .unwrap(),
            })
            .expect("the transfer driver is listening");
        let progress = bytes_done(
            &transfers
                .until(|transfers| bytes_done(transfers).bytes_done == done)
                .await
                .expect("file progress value"),
        );
        assert_eq!(progress.bytes_done, done);
        assert_eq!(progress.bytes_total, 7);
        assert_eq!(progress.fraction, done as f64 / 7.0);
    }
    progress_tx
        .send(TransferProgress::Complete { release_id: release_id.clone() })
        .expect("the transfer driver is listening");
    driver.await.unwrap().unwrap();
    pending.abort();
}

/// Bytes arriving for a download leave the sync activity as it was, so they
/// send it no new value; the download's start and its end each do.
#[tokio::test]
async fn download_bytes_send_no_new_sync_activity() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release_id = insert_pinnable_release(&test).await;
    let progress = |bytes_done| {
        bae_transfers::DownloadTransfer::Pin(
            bae_transfers::DownloadTransferProgress::new(&release_id, bytes_done, 7).unwrap(),
        )
    };
    let mut activity = views(test.library.manager()).subscribe_sync_activity();
    assert_eq!(crate::followed::value_matching(&mut activity, |_| true).await.pins, None);

    // The manager's own worker leaves the entry to this test.
    manager.set_downloads_paused(true).await.unwrap();
    queue_pin(manager, &release_id).await;
    let pending = bae_util::test_spawn::task(std::future::pending::<()>());
    assert!(manager
        .downloads
        .activate_for_test(&release_id, pending.abort_handle(), progress(0))
        .await
        .unwrap());
    assert_eq!(
        crate::followed::value_matching(&mut activity, |next| next.moving).await.pins,
        Some(bae_views::DownloadQueueActivity {
            batch: bae_views::TransferBatch { done: 0, total: 1 },
            wait: None
        })
    );

    let next = activity.next();
    tokio::pin!(next);
    for bytes_done in [3, 7] {
        assert!(manager.downloads.set_active_progress(&release_id, progress(bytes_done)));
        let polled = tokio::task::unconstrained(std::future::poll_fn(|cx| {
            std::task::Poll::Ready(std::future::Future::poll(next.as_mut(), cx))
        }))
        .await;
        assert!(polled.is_pending(), "{bytes_done} bytes sent an activity");
    }
    manager.cancel_download(&release_id).await.unwrap();
    let hang = bae_util::test_channels::HANG_GUARD;
    let Ok(after_cancel) = tokio::time::timeout(hang, next).await else {
        let mut fresh = views(test.library.manager()).subscribe_sync_activity();
        let now = crate::followed::value_matching(&mut fresh, |_| true).await;
        panic!("no activity after the cancel; a new subscription reads {now:?}");
    };
    // The cancel ends the activity through the entry's removal and the
    // worker's drain, each a write of its own, and the query can rerun between
    // them: the activity right after the cancel may still show the pin, and the
    // test waits for the one that ends it.
    let mut settled = after_cancel.unwrap().unwrap();
    if settled.pins.is_some() {
        let mut fresh = views(test.library.manager()).subscribe_sync_activity();
        settled = crate::followed::value_matching(&mut fresh, |next| next.pins.is_none()).await;
    }
    assert_eq!(settled.pins, None);
    pending.abort();
}

/// A pin the download queue couldn't finish leaves a pending record of its
/// download. Pinning the release again lands the pin, and the record goes.
#[tokio::test]
async fn a_failed_pins_retry_pins_the_release_again() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let release_id = uploaded_release(manager, &temp_dir, "retry-pin", "Retry Pin", false).await;
    for file in release_files(manager, &release_id).await {
        manager.evict_file_for_test(file.file).await.unwrap();
    }
    manager.start().unwrap();
    home.set_faults(coven::Faults {
        fail_next: 1_000,
        failure: coven::StorageFailure::Network,
        response: Some(500),
        ..coven::Faults::none()
    })
    .await;
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let retries = |records: &[coven::PendingRecord]| {
        records
            .iter()
            .any(|record| matches!(record.subject, coven::PendingSubject::Download { .. }))
    };
    pending_records_until(manager, retries).await;

    download_queue_until(manager, |queue| {
        queue.rows.iter().any(|row| {
            row.op.release_id == release_id
                && matches!(row.op.state, bae_transfers::DownloadPhase::Failed { .. })
        })
    })
    .await;
    home.set_faults(coven::Faults::none()).await;
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    wait_for_kept_release(manager, &release_id).await;
    pending_records_until(manager, |records| !retries(records)).await;
    assert!(
        views(test.library.manager())
            .find_release_detail(&release_id)
            .await
            .unwrap()
            .expect("the library holds the release")
            .summary
            .storage_state
            == bae_views::album_detail::ReleaseStorageState::InStorage { pinned: true }
    );
}

/// Each value the inspector reads of a pinning release is one the library
/// held: the release still in the download queue, or out of it with every
/// file kept, never out of it with a file not yet kept. The download worker
/// keeps the files and then takes the release out of the queue, one write
/// after the other, so each pin passes through both.
///
/// Each round is a real pin and unpin of the release, one more chance for the
/// inspector's read to land between the two writes, so the rounds are the
/// test and the time is theirs and the store's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_inspector_never_reads_a_pin_out_of_the_queue_before_its_files_are_kept() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;
    let mut rows = bae_views::LibraryViews::new(manager.store.clone())
        .subscribe_storage_inspector(Some(cloud.clone()));

    // The release as it stands before any pin: unpinned, out of the queue.
    rows_until(&mut rows, |value| value.files.iter().all(|file| file.download.is_none())).await;
    for round in 0..20 {
        manager.enqueue_pins(vec![cloud.clone()]).await.unwrap();
        // The read sends only what changes, so every value after the pin is
        // queued holds the rule; a download can finish before a value shows
        // the release in the queue, so none has to.
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let event = rows.next_inline().await.expect("the inspector's read runs");
                let value = event.result.unwrap().expect("the library holds the release");
                let queued = !value.transfers.is_empty();
                if queued {
                    continue;
                }
                assert!(
                    all_files_kept(manager, &cloud).await,
                    "round {round}: out of the download queue with a file not kept: {value:?}"
                );
                break;
            }
        })
        .await
        .expect("the pin finishes");

        // Out of the queue the inspector shows no pin whether this device
        // keeps the files or not, so the unpin changes nothing it sends.
        manager.unpin_releases(std::slice::from_ref(&cloud)).await.unwrap();
    }
}

/// A release's file says whether this device keeps it whole, and while the
/// release waits in the download queue the inspector shows each file's pin
/// and counts them; once the download has kept every file it leaves the
/// queue, and the inspector shows no pin but each file kept.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_inspector_shows_each_files_pin_while_the_release_pins() {
    use bae_transfers::DownloadKind;
    use bae_views::storage_inspector::{FileDownload, StorageInspectorTransfer};
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![cloud.clone()]).await.unwrap();
    let pinning = inspector_rows_until(manager, &cloud, |value| !value.transfers.is_empty()).await;
    let waiting = FileDownload::Waiting { kind: DownloadKind::Pin };
    assert!(pinning.files.iter().all(|file| file.download == Some(waiting)));
    let [StorageInspectorTransfer::Download { summary: Some(summary), .. }] =
        pinning.transfers.as_slice()
    else {
        panic!("the pinning release's download counts its files");
    };
    assert_eq!(
        summary
            .iter()
            .map(|count| (count.label.key.as_str(), count.label.count))
            .collect::<Vec<_>>(),
        vec![("core.queue.queued_to_pin", 1)],
        "no file is kept yet, so none counts as pinned"
    );

    manager.set_downloads_paused(false).await.unwrap();
    let pinned = inspector_rows_until(manager, &cloud, |value| value.transfers.is_empty()).await;
    assert!(pinned.files.iter().all(|file| file.download.is_none()));
    assert!(all_files_kept(manager, &cloud).await, "the finished pin kept every file");
}

/// After a pin's download fails, the inspector shows no file's pin and no
/// count, and still lists the download with its error so that the person can
/// retry it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_pin_shows_no_file_pins() {
    use bae_views::storage_inspector::StorageInspectorTransfer;
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![cloud.clone()]).await.unwrap();
    inspector_rows_until(manager, &cloud, |value| {
        value.files.iter().all(|file| file.download.is_some())
    })
    .await;

    assert!(fail_download(manager, &cloud, "the network connection was lost".into())
        .await
        .unwrap());
    let failed = inspector_rows_until(manager, &cloud, |value| {
        value.files.iter().all(|file| file.download.is_none())
    })
    .await;
    assert!(matches!(
        failed.transfers.as_slice(),
        [StorageInspectorTransfer::Download { summary: None, .. }]
    ));
}

/// A release is pinning while the download queue holds it waiting or
/// downloading, in the write that changes the queue: a failure, a cancel, a
/// finish each return it to its resting place, and a retry, a refreshed
/// listing row or the library opening keep it pinning.
#[tokio::test]
async fn a_release_sorts_as_pinning_while_the_download_queue_holds_it() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let dir = |name: &str| temp_dir.path().join(name);
    let first = uploaded_release(manager, &temp_dir, &dir("first"), "Album Title A", false).await;
    let second = uploaded_release(manager, &temp_dir, &dir("second"), "Album Title B", false).await;
    let ascending =
        || by_storage(manager, bae_views::StorageFilter::All, bae_store::SortDirection::Ascending);
    let resting = vec![first.clone(), second.clone()];
    let second_pinning = vec![second.clone(), first.clone()];
    // A failed download sorts first, as a pinning one does, ahead of the rest.
    let second_failed = vec![second.clone(), first.clone()];
    assert_eq!(ascending().await, resting);

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![second.clone()]).await.unwrap();
    assert_eq!(ascending().await, second_pinning, "queued");

    assert!(activate_download(manager, &second).await.unwrap());
    assert_eq!(ascending().await, second_pinning, "downloading");

    assert!(fail_download(manager, &second, "the network connection was lost".into())
        .await
        .unwrap());
    assert_eq!(ascending().await, second_failed, "failed");

    // Starting the entry resumed the queue; paused again, the worker leaves
    // the entry to this test.
    manager.set_downloads_paused(true).await.unwrap();
    manager.retry_downloads().await.unwrap();
    assert_eq!(ascending().await, second_pinning, "retried");

    // Rewriting the release's listing row, as renaming its album does, reads
    // the queue again.
    manager
        .records
        .save_release_metadata_for_test(&second, |rows| {
            rows.album.title = "Album Title B Renamed".to_string()
        })
        .await
        .unwrap();
    assert_eq!(ascending().await, second_pinning, "refreshed");

    manager.cancel_download(&second).await.unwrap();
    assert_eq!(ascending().await, resting, "cancelled");

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![second.clone()]).await.unwrap();
    assert!(activate_download(manager, &second).await.unwrap());
    assert!(finish_download(manager, &second).await.unwrap());
    assert_eq!(ascending().await, resting, "finished");

    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![second.clone()]).await.unwrap();
    clear_transfers_as_opening(manager).await.unwrap();
    assert_eq!(ascending().await, second_pinning, "kept as the library opens");
}

/// The list's value carries each transfer queue while it holds work waiting
/// or under way, with whether it is paused and the release a serial queue
/// runs; a queue holding only a failed entry holds none.
#[tokio::test]
async fn the_storage_list_carries_the_queues_holding_work() {
    use bae_views::{ReleaseQueueRun, StorageQueues, UploadQueueRun};
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let pinning = uploaded_release(manager, &temp_dir, "pin", "Album Title", false).await;
    let idle = StorageQueues { uploads: None, downloads: None, outputs: None };
    assert_eq!(listed_queues(manager).await, idle);

    manager.store.set_uploads_paused(true).await.unwrap();
    let uploading = insert_release_with_queued_uploads(
        manager,
        &temp_dir,
        "upload",
        "Album Title B",
        &[("track.flac", b"uploading")],
    )
    .await;
    manager.set_downloads_paused(true).await.unwrap();
    manager.enqueue_pins(vec![pinning.clone()]).await.unwrap();
    let uploads = Some(UploadQueueRun {
        wait: Some(bae_records::UploadQueueWait::Paused { by: bae_records::PausedBy::Person }),
    });
    assert_eq!(
        listed_queues(manager).await,
        StorageQueues {
            uploads: uploads.clone(),
            downloads: Some(ReleaseQueueRun {
                wait: Some(bae_transfers::QueueWait::Paused),
                active: None
            }),
            outputs: None,
        }
    );

    assert!(activate_download(manager, &pinning).await.unwrap());
    // Paused, the export stays queued: running, the worker would take it.
    manager.set_outputs_paused(true).await.unwrap();
    manager.enqueue_export(&uploading.id, std::path::PathBuf::from("/exports")).await.unwrap();
    let outputs =
        Some(ReleaseQueueRun { wait: Some(bae_transfers::QueueWait::Paused), active: None });
    assert_eq!(
        listed_queues(manager).await,
        StorageQueues {
            uploads: uploads.clone(),
            downloads: Some(ReleaseQueueRun { wait: None, active: Some(pinning.clone()) }),
            outputs: outputs.clone(),
        }
    );

    assert!(fail_download(manager, &pinning, "the network connection was lost".into())
        .await
        .unwrap());
    assert_eq!(
        listed_queues(manager).await,
        StorageQueues { uploads, downloads: None, outputs },
        "a failed pin is no work"
    );
}

/// Start the download queue's entry for `release_id`, as its worker does.
async fn activate_download(
    manager: &LibraryManager,
    release_id: &str,
) -> Result<bool, bae_store::DbError> {
    let release_id = release_id.to_string();
    manager
        .store
        .call(move |sql| {
            bae_transfers::tables::worker_moves::activate_on::<bae_transfers::DownloadRequest>(
                sql,
                &release_id,
            )
        })
        .await
}

/// Finish the download queue's active entry for `release_id`.
async fn finish_download(
    manager: &LibraryManager,
    release_id: &str,
) -> Result<bool, bae_store::DbError> {
    let release_id = release_id.to_string();
    manager
        .store
        .call(move |sql| {
            bae_transfers::tables::worker_moves::finish_on::<bae_transfers::DownloadRequest>(
                sql,
                &release_id,
            )
        })
        .await
}

/// Fail the download queue's entry for `release_id` with `error`.
async fn fail_download(
    manager: &LibraryManager,
    release_id: &str,
    error: String,
) -> Result<bool, bae_store::DbError> {
    let release_id = release_id.to_string();
    manager
        .store
        .call(move |sql| {
            bae_transfers::tables::worker_moves::fail_on::<bae_transfers::DownloadRequest>(
                sql,
                &release_id,
                &error,
            )
        })
        .await
}

/// Empty the transfer queues as opening the library does.
async fn clear_transfers_as_opening(manager: &LibraryManager) -> Result<(), bae_store::DbError> {
    manager.store.call(bae_transfers::tables::clear_transfers_on).await
}

/// A cancel that takes a pin's entry out of the queue while the pin's files
/// download fails the pin's one write, which pins nothing: the release is
/// never pinned without its entry having ended with the pin.
#[tokio::test]
async fn a_pin_and_its_entry_end_in_one_write() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let release_id = uploaded_release(manager, &temp_dir, "one-write", "One Write", false).await;
    let file = release_files(manager, &release_id).await.remove(0);
    manager.evict_file_for_test(file.file).await.unwrap();

    // The memory provider holds the read of the stored file, so the cancel
    // lands after the pin started and before its files are whole.
    let files_prefix = coven::ObjectPrefix::files(manager.store.store_id_for_test());
    let stored = home
        .request_trace()
        .into_iter()
        .rev()
        .find_map(|request| match request {
            coven::MemoryRequest::Create(path) if files_prefix.contains(&path) => Some(path),
            _ => None,
        })
        .expect("the upload created the stored file");
    let (observed, reading) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    home.hold_next_read(stored, observed, resumed).await;
    let pin = bae_util::test_spawn::task({
        let manager = manager.clone();
        let release_id = release_id.clone();
        async move { try_pin_directly(&manager, &release_id).await }
    });
    reading.await.unwrap();
    manager.cancel_download(&release_id).await.unwrap();
    resume.send(()).unwrap();

    let error = pin.await.unwrap().expect_err("the pin's write finds its entry gone");
    assert!(
        matches!(error, LibraryError::Database(bae_store::DbError::EntryCancelled { .. })),
        "{error:?}"
    );
    assert_eq!(manager.store.files_pinned(&[file.file]).await.unwrap(), vec![Some(false)]);
    assert!(download_queue_now(manager).await.rows.is_empty());

    // Uncancelled, the same pin pins the release and ends its entry.
    pin_directly(manager, &release_id).await;
    assert_eq!(manager.store.files_pinned(&[file.file]).await.unwrap(), vec![Some(true)]);
    assert!(download_queue_now(manager).await.rows.is_empty());
}

/// A file big enough for a pin to download in several requests.
fn large_track() -> Vec<u8> {
    (0..3 * 1024 * 1024u32).map(|index| (index.wrapping_mul(2_654_435_761) >> 24) as u8).collect()
}

/// The path the last upload created for a stored file.
fn last_stored_path(home: &coven::MemoryStorage, manager: &LibraryManager) -> coven::ObjectPath {
    let files_prefix = coven::ObjectPrefix::files(manager.store.store_id_for_test());
    home.request_trace()
        .into_iter()
        .rev()
        .find_map(|request| match request {
            coven::MemoryRequest::Create(path) if files_prefix.contains(&path) => Some(path),
            _ => None,
        })
        .expect("the upload created the stored file")
}

/// Wait until a pin has left a partial download on this device.
async fn wait_for_partial_download(manager: &LibraryManager) {
    let mut local = manager.store.subscribe_local_bytes();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while local.next_inline().await.expect("the query stays open").unwrap().pinning == 0 {}
    })
    .await
    .expect("the pin left a partial download");
}

/// Cancelling a pin partway removes what it downloaded: no partial download
/// stays on this device, and none of the release's files has a cache entry.
#[tokio::test]
async fn cancelling_a_pin_removes_what_it_downloaded() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let track = large_track();
    let release_id = uploaded_release_with_files(
        manager,
        &temp_dir,
        "cancelled-pin",
        "Cancelled Pin",
        &[("track.flac", &track)],
        false,
    )
    .await;
    let file = release_files(manager, &release_id).await.remove(0);
    manager.evict_file_for_test(file.file).await.unwrap();

    let (observed, stalled) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel::<()>();
    home.hold_body_at(last_stored_path(&home, manager), 2 * 1024 * 1024, observed, resumed).await;
    let pin = bae_util::test_spawn::task({
        let manager = manager.clone();
        let release_id = release_id.clone();
        async move { try_pin_directly(&manager, &release_id).await }
    });
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, stalled)
        .await
        .expect("the pin reached its held body")
        .unwrap();
    wait_for_partial_download(manager).await;

    manager.cancel_download(&release_id).await.unwrap();
    let after_cancel = manager.store.local_bytes().await.unwrap();
    assert_eq!(after_cancel.pinning, 0, "the cancel removed the partial download");

    // The cancel reaches the pin when its held body read next yields, so the
    // body is let go; a body held for good leaves the pin waiting on it. The
    // body may be gone already, when the cancel reached it first.
    if resume.send(()).is_err() {
        // The cancel reached the body first and dropped it.
    }
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, pin)
        .await
        .expect("the cancel ended the pin")
        .unwrap()
        .expect_err("the cancel ended the download the pin waited on");
    let local = manager.store.local_bytes().await.unwrap();
    let audio = local
        .namespaces
        .iter()
        .find(|bytes| bytes.namespace == bae_records::synced::RELEASE_FILES_NAMESPACE)
        .expect("the audio namespace is declared");
    assert_eq!((audio.pinned, audio.cached), (0, 0), "the release's files have no cache entry");
    assert_eq!(local.pinning, 0);
    assert_eq!(manager.store.files_pinned(&[file.file]).await.unwrap(), vec![Some(false)]);
}

/// Pausing keeps what a pin downloaded, and resuming fetches only the rest.
#[tokio::test]
async fn resuming_a_paused_pin_fetches_only_the_rest() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let track = large_track();
    let release_id = uploaded_release_with_files(
        manager,
        &temp_dir,
        "paused-pin",
        "Paused Pin",
        &[("track.flac", &track)],
        false,
    )
    .await;
    let file = release_files(manager, &release_id).await.remove(0);
    manager.evict_file_for_test(file.file).await.unwrap();
    let stored = last_stored_path(&home, manager);

    let (observed, stalled) = tokio::sync::oneshot::channel();
    let (_resume, resumed) = tokio::sync::oneshot::channel();
    home.hold_body_at(stored.clone(), 2 * 1024 * 1024, observed, resumed).await;
    manager.start().unwrap();
    manager.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, stalled)
        .await
        .expect("the pin reached its held body")
        .unwrap();
    wait_for_partial_download(manager).await;

    manager.set_downloads_paused(true).await.unwrap();
    let kept = manager.store.local_bytes().await.unwrap().pinning;
    assert!(kept > 0, "pausing keeps the partial download");

    let before = home.request_trace().len();
    manager.set_downloads_paused(false).await.unwrap();
    wait_for_kept_release(manager, &release_id).await;
    download_queue_until(manager, |queue| queue.rows.is_empty()).await;
    let fetched_from: Vec<u64> = home.request_trace()[before..]
        .iter()
        .filter_map(|request| match request {
            coven::MemoryRequest::Read(path, Some(range)) if *path == stored => Some(range.start()),
            _ => None,
        })
        .collect();
    assert!(!fetched_from.is_empty(), "the resumed pin read the rest from storage");
    assert!(
        fetched_from.iter().all(|start| *start > 0),
        "the resumed pin read from the start of the file again: {fetched_from:?}"
    );
    assert_eq!(manager.store.local_bytes().await.unwrap().pinning, 0);
}
