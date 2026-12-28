//! The activity indicator and the Activity panel's transfer lines, as the
//! apps' reads give them.

use super::*;
use crate::{
    bridge_activity_mark, BridgeActivityMark, BridgeActivityRing, BridgeDownloadQueueActivity,
    BridgeMetadataActivity, BridgeRingLine, BridgeSyncIndicator, BridgeTransferBatch,
    BridgeUploadQueueActivity,
};
#[cfg(desktop)]
use bae_app_base::test_libraries::{
    connect_storage, insert_local_release_with_files, storage_library_with_installation,
};
use bae_diagnostics::{Diagnostics, FullDiskListener, UiError, UiErrorCategory};
use bae_records::test_fixtures::storage_listing::{write_library, RELEASE_EARLY, RELEASE_LATE};
use bae_store::live_results::LiveResults;
use bae_views::test_storage::{
    queue_upload, run_on_library_with_storage, run_on_library_with_storage_on,
    write_releases_with_files,
};

fn batch(done: u32, total: u32) -> BridgeTransferBatch {
    BridgeTransferBatch { done, total }
}

/// The first value of a live read.
async fn first<T: Clone + PartialEq + Send + 'static>(
    mut read: LiveResults<coven::LiveQuery<T, DbError>>,
) -> T {
    read.next().await.expect("the query stays open").unwrap()
}

/// The ring that fills as far as `line`'s bar.
fn fills(line: BridgeRingLine) -> Option<BridgeActivityRing> {
    Some(BridgeActivityRing::Fills { line })
}

async fn indicator_now(store: &Store) -> BridgeSyncIndicator {
    first(store.results(subscribe_sync_indicator(store))).await
}

async fn uploads_now(store: &Store) -> Option<BridgeUploadQueueActivity> {
    first(store.results(subscribe_uploading_line(store))).await
}

async fn line_now(store: &Store, kind: DownloadKind) -> Option<BridgeDownloadQueueActivity> {
    first(store.results(subscribe_download_line(store, kind))).await
}

/// The two releases of `storage_listing`, the earlier one moved to the cloud
/// with its one file queued to upload.
async fn queue_a_release(store: &Store, originals: &bae_util::test_files::TestFolder) {
    write_releases_with_files(store, originals).await;
    queue_upload(store, RELEASE_EARLY).await;
}

/// A library with nothing queued, moving or wrong: the indicator is absent,
/// and no transfer line shows. Uploads are paused, and a queue holds nothing
/// back with no line to say so, so the indicator isn't held.
#[test]
fn a_settled_library_is_quiet() {
    run_on_library_with_storage(bae_app_base::SCHEMA, async |store, _storage, _originals| {
        let indicator = indicator_now(store).await;
        assert_eq!(
            indicator,
            BridgeSyncIndicator {
                ring: None,
                held: false,
                metadata_waiting: false,
                failure: None,
                full_disk: None
            }
        );
        assert_eq!(uploads_now(store).await, None);
        assert_eq!(line_now(store, DownloadKind::Pin).await, None);
        assert_eq!(line_now(store, DownloadKind::MoveToThisDevice).await, None);
    });
}

/// The indicator shows the pause symbol while the Uploading line shows what
/// holds its queue and no bytes move. A send starting shows the ring, filling
/// by the Uploading line, and ends the line's wait, and the line goes once the
/// send ends.
#[test]
fn the_indicator_and_the_uploading_line_follow_a_held_queue_and_its_send() {
    run_on_library_with_storage(bae_app_base::SCHEMA, async |store, storage, originals| {
        queue_a_release(store, originals).await;
        let indicator = indicator_now(store).await;
        assert!(indicator.held && indicator.ring.is_none(), "{indicator:?}");
        assert_eq!(
            uploads_now(store).await,
            Some(BridgeUploadQueueActivity {
                batch: batch(0, 1),
                wait: Some(BridgeUploadQueueWait::Paused),
                paused: true,
            })
        );

        let mut indicator = store.results(subscribe_sync_indicator(store));
        let mut line = store.results(subscribe_uploading_line(store));
        // Held in flight until the reads answer for it.
        let (started, created) = tokio::sync::oneshot::channel();
        let (resume, resumed) = tokio::sync::oneshot::channel();
        storage
            .hold_next_creation(
                coven::ObjectPrefix::files(store.store_id_for_test()),
                started,
                resumed,
            )
            .await;
        store.set_uploads_paused(false).await.unwrap();
        created.await.unwrap();
        bae_app_base::followed::value_matching(&mut indicator, |next| {
            next.ring == fills(BridgeRingLine::Uploading) && !next.held
        })
        .await;
        assert_eq!(
            bae_app_base::followed::value_matching(&mut line, |next| {
                next.as_ref().is_some_and(|line| line.wait.is_none())
            })
            .await,
            Some(BridgeUploadQueueActivity { batch: batch(0, 1), wait: None, paused: false })
        );
        resume.send(()).unwrap();
        while bae_app_base::followed::value_matching(&mut line, |_| true).await.is_some() {}
    });
}

/// The ring fills by the Downloading metadata line while people's data
/// downloads, and does not show while the downloads only wait, which it says apart from a held queue. The
/// Downloading metadata line counts the people done, shows the wait, and goes
/// once nobody is left.
#[tokio::test]
async fn the_indicator_and_the_metadata_line_follow_the_downloads_and_their_wait() {
    const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
    let (store, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&store);
    bae_records::test_fixtures::library::RecordsFixture::new()
        .artist(PERSON, "Some Name")
        .write(&records)
        .await;
    let mut indicator = store.results(subscribe_sync_indicator(&store));
    let mut line = store.results(subscribe_downloading_metadata_line(&store));

    records.queue_people_for_test(&[PERSON.to_string()]).await;
    let downloading = bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == fills(BridgeRingLine::DownloadingMetadata)
    })
    .await;
    assert!(!downloading.held && !downloading.metadata_waiting, "{downloading:?}");
    assert_eq!(
        bae_app_base::followed::value_matching(&mut line, Option::is_some).await,
        Some(BridgeMetadataActivity { batch: batch(0, 1), share: 0.0, wait: None })
    );

    records.set_musicbrainz_busy_for_test(PERSON).await;
    let waiting =
        bae_app_base::followed::value_matching(&mut indicator, |next| next.metadata_waiting).await;
    assert!(waiting.ring.is_none() && !waiting.held, "{waiting:?}");
    assert_eq!(bridge_activity_mark(waiting.clone(), false), None);
    assert_eq!(bridge_activity_mark(waiting, true), Some(BridgeActivityMark::Pause));
    assert_eq!(
        bae_app_base::followed::value_matching(&mut line, |next| {
            next.as_ref().is_some_and(|line| line.wait.is_some())
        })
        .await,
        Some(BridgeMetadataActivity {
            batch: batch(0, 1),
            share: 0.0,
            wait: Some(BridgeMetadataWait::MusicBrainzBusy),
        })
    );

    records
        .store_download_for_test(
            PERSON,
            bae_catalogs::person_fill::PersonRecords { musicbrainz: None, discogs: None },
            bae_catalogs::person_fill::FetchedPerson::default(),
        )
        .await;
    bae_app_base::followed::value_matching(&mut line, Option::is_none).await;
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring.is_none() && !next.metadata_waiting
    })
    .await;
}

/// The indicator names a full disk that stopped a write, and leaves it to
/// sync's failure while that is a full disk too.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
#[tokio::test]
async fn the_indicator_names_a_full_disk_once() {
    let (store, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let mut indicator = store.results(subscribe_sync_indicator(&store));
    let writer = bae_sync_status::FullDiskWriter::new(
        store.clone(),
        Diagnostics::noop(),
        tokio::runtime::Handle::current(),
    );
    writer.full_disk("no space left");
    let named =
        bae_app_base::followed::value_matching(&mut indicator, |next| next.full_disk.is_some())
            .await;
    let full = UiError::diagnostic(UiErrorCategory::DiskFull, "no space left");
    assert_eq!(named.full_disk, Some(BridgeError::from_core(full)));

    bae_sync_status::SyncStatus::new(store.clone())
        .record_sync_start_failure(UiError::diagnostic(UiErrorCategory::DiskFull, "at start"))
        .await
        .unwrap();
    let both =
        bae_app_base::followed::value_matching(&mut indicator, |next| next.failure.is_some()).await;
    assert_eq!(both.full_disk, None);
}

/// An open library over a test database holding the two releases of
/// `storage_listing`, with its download queue paused, so the worker leaves
/// each entry to the test.
async fn library_with_paused_downloads(
) -> (bae_app_base::test_libraries::TestLibrary, bae_util::test_files::TestFolder) {
    let (store, dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    write_library(&bae_records::test_fixtures::test_records(&store)).await;
    let library = bae_app_base::test_libraries::TestLibrary::open(
        store,
        bae_app_dir::AppDir::under_home(dir.path()).unwrap(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    library.transfers().set_downloads_paused(true).await.unwrap();
    (library, dir)
}

/// A library over storage with one release to move to this device and, behind
/// it, one to pin, both queued on the paused download queue.
#[cfg(desktop)]
struct PinAndMoveQueued {
    library: bae_app_base::test_libraries::TestLibrary,
    storage: std::sync::Arc<coven::MemoryStorage>,
    /// Through which the test changes the device's network.
    installation: coven::Coven,
    /// The release the move brings back, stored in the cloud.
    moved: String,
    dir: bae_util::test_files::TestFolder,
}

#[cfg(desktop)]
async fn pin_and_move_queued() -> PinAndMoveQueued {
    let dir = bae_util::test_files::TestFolder::new();
    let (library, storage, installation) = storage_library_with_installation(
        dir.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    let local = insert_local_release_with_files(
        library.records(),
        &dir,
        "pinned",
        "Album Title A",
        &[("a.flac", b"a")],
    )
    .await;
    // Only a release in storage offers a move to this device.
    let stored = insert_local_release_with_files(
        library.records(),
        &dir,
        "stored",
        "Album Title B",
        &[("b.flac", b"b")],
    )
    .await;
    let transfers = library.transfers();
    transfers.upload_release(&stored.id).await.unwrap();
    assert_eq!(transfers.drain_uploads_expecting_work().await.unwrap(), 1);
    transfers.set_downloads_paused(true).await.unwrap();
    let queued = transfers
        .move_releases_to_this_device(vec![stored.id.clone()], &dir.create_folder("local"))
        .await
        .unwrap();
    assert_eq!(queued, vec![stored.id.clone()]);
    transfers.enqueue_pins(vec![local.id]).await.unwrap();
    transfers.settle_download_worker_for_test().await;
    PinAndMoveQueued { library, storage, installation, moved: stored.id, dir }
}

/// Pins and moves to this device share the download queue: each line counts
/// its own releases, and both carry the queue's one hold, which holds the
/// indicator.
#[cfg(desktop)]
#[tokio::test]
async fn both_download_lines_carry_the_queues_hold() {
    let PinAndMoveQueued { library, .. } = pin_and_move_queued().await;

    let held = Some(BridgeDownloadQueueActivity {
        batch: batch(0, 1),
        wait: Some(BridgeQueueWait::Paused),
        paused: true,
    });
    assert_eq!(line_now(library.store(), DownloadKind::Pin).await, held);
    assert_eq!(line_now(library.store(), DownloadKind::MoveToThisDevice).await, held);
    let indicator = indicator_now(library.store()).await;
    assert!(indicator.held && indicator.ring.is_none(), "{indicator:?}");
}

/// The ring fills by the first line that moves, in the panel's order: a move
/// that downloads while a pin waits, ahead of the people downloading, and a
/// release's file being sent ahead of both. A line whose bytes move while its
/// queue is held does not fill the ring.
#[cfg(desktop)]
#[tokio::test]
async fn the_ring_fills_by_the_first_line_that_moves() {
    const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
    let PinAndMoveQueued { library, storage, installation, moved, dir } =
        pin_and_move_queued().await;
    let store = library.store();
    let records = library.records();
    let transfers = library.transfers();
    bae_records::test_fixtures::library::RecordsFixture::new()
        .artist(PERSON, "Some Name")
        .write(records)
        .await;
    records.queue_people_for_test(&[PERSON.to_string()]).await;
    let mut indicator = store.results(subscribe_sync_indicator(store));
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == fills(BridgeRingLine::DownloadingMetadata)
    })
    .await;

    // The worker runs the move, whose download storage holds until the test
    // ends, so the move stays active through each change below. The hold is one
    // byte into the file's encrypted chunk, past its 11-byte header.
    let file = records.get_files_for_release(&moved).await.unwrap().remove(0);
    let manager = library.manager();
    let reference = manager.release_file_ref_for_test(&file.id).await.unwrap();
    manager.evict_file_for_test(file.file).await.unwrap();
    let coven::FilePlace::Cloud { location, .. } = reference.place() else {
        panic!("the uploaded file is stored");
    };
    let (reached, downloading) = tokio::sync::oneshot::channel();
    let (_held, released) = tokio::sync::oneshot::channel();
    storage
        .hold_body_at(
            coven::ObjectPath::file(
                store.store_id_for_test(),
                location.uploader(),
                location.object(),
            ),
            12,
            reached,
            released,
        )
        .await;
    transfers.set_downloads_paused(false).await.unwrap();
    downloading.await.unwrap();
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == fills(BridgeRingLine::MovingToThisDevice)
    })
    .await;
    assert_eq!(
        line_now(store, DownloadKind::Pin).await,
        Some(BridgeDownloadQueueActivity { batch: batch(0, 1), wait: None, paused: false })
    );

    // The move still downloads while the network is gone, which holds both
    // queues: it moves, in no line.
    installation.lose_network();
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == Some(BridgeActivityRing::Turns)
    })
    .await;
    installation.join_network(false);
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == fills(BridgeRingLine::MovingToThisDevice)
    })
    .await;

    let sent =
        insert_local_release_with_files(records, &dir, "sent", "Album C", &[("c", b"c")]).await;
    let (started, created) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    storage
        .hold_next_creation(coven::ObjectPrefix::files(store.store_id_for_test()), started, resumed)
        .await;
    transfers.upload_release(&sent.id).await.unwrap();
    // The library's uploads run when a test drains them.
    let (uploaded, ()) = tokio::join!(transfers.drain_uploads_expecting_work(), async {
        created.await.unwrap();
        bae_app_base::followed::value_matching(&mut indicator, |next| {
            next.ring == fills(BridgeRingLine::Uploading)
        })
        .await;
        // A pause holds the upload queue while the file is still being sent.
        store.set_uploads_paused(true).await.unwrap();
        bae_app_base::followed::value_matching(&mut indicator, |next| {
            next.ring == fills(BridgeRingLine::MovingToThisDevice)
        })
        .await;
        resume.send(()).unwrap();
    });
    assert_eq!(uploaded.unwrap(), 1);
}

/// While a cover is uploaded and a release's files wait for a retry, the
/// Syncing changes line shows and the ring fills as far as its bar.
#[test]
fn a_cover_being_uploaded_while_a_releases_files_wait_fills_by_syncing_changes() {
    // Stopped, so the file's retry never comes.
    let clock: coven::ClockRef = std::sync::Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    run_on_library_with_storage_on(
        clock,
        bae_app_base::SCHEMA,
        async |store, storage, originals| {
            write_releases_with_files(store, originals).await;
            storage
                .set_faults(coven::Faults {
                    refuse_file_uploads: 1,
                    failure: coven::StorageFailure::Network,
                    response: Some(500),
                    ..coven::Faults::none()
                })
                .await;
            queue_upload(store, RELEASE_EARLY).await;
            store.set_uploads_paused(false).await.unwrap();
            let mut line = store.results(subscribe_uploading_line(store));
            bae_app_base::followed::value_matching(&mut line, |next| {
                next.as_ref().is_some_and(|line| {
                    matches!(line.wait, Some(BridgeUploadQueueWait::Retrying { .. }))
                })
            })
            .await;

            let (started, created) = tokio::sync::oneshot::channel();
            let (resume, resumed) = tokio::sync::oneshot::channel();
            storage
                .hold_next_creation(
                    coven::ObjectPrefix::files(store.store_id_for_test()),
                    started,
                    resumed,
                )
                .await;
            let records = bae_records::test_fixtures::test_records(store);
            bae_records::test_fixtures::write_cover(&records, RELEASE_LATE, "cover").await;
            created.await.unwrap();
            let mut indicator = store.results(subscribe_sync_indicator(store));
            bae_app_base::followed::value_matching(&mut indicator, |next| {
                next.ring == fills(BridgeRingLine::SyncingChanges)
            })
            .await;
            let mut syncing = store.results(subscribe_syncing(store));
            bae_app_base::followed::value_matching(&mut syncing, |next| next.syncing).await;
            resume.send(()).unwrap();
        },
    );
}

/// Bytes arriving for a download leave the indicator and its line as they
/// were, so neither read sends a new value; the download's start and its end
/// each do.
#[tokio::test]
async fn download_bytes_send_no_new_sync_activity() {
    let (library, _dir) = library_with_paused_downloads().await;
    let store = library.store();
    let transfers = library.transfers();
    let progress = |bytes_done| {
        bae_transfers::DownloadTransfer::Pin(
            bae_transfers::DownloadTransferProgress::new(RELEASE_EARLY, bytes_done, 7).unwrap(),
        )
    };
    let mut indicator = store.results(subscribe_sync_indicator(store));
    let mut pins = store.results(subscribe_download_line(store, DownloadKind::Pin));
    assert_eq!(bae_app_base::followed::value_matching(&mut pins, |_| true).await, None);

    transfers.enqueue_pins(vec![RELEASE_EARLY.into()]).await.unwrap();
    transfers.settle_download_worker_for_test().await;
    let pending = bae_util::test_spawn::task(std::future::pending::<()>());
    assert!(transfers
        .downloads_for_test()
        .activate_for_test(RELEASE_EARLY, pending.abort_handle(), progress(0))
        .await
        .unwrap());
    bae_app_base::followed::value_matching(&mut indicator, |next| {
        next.ring == fills(BridgeRingLine::Pinning)
    })
    .await;
    assert_eq!(
        bae_app_base::followed::value_matching(&mut pins, |next| {
            next.as_ref().is_some_and(|line| !line.paused)
        })
        .await,
        Some(BridgeDownloadQueueActivity { batch: batch(0, 1), wait: None, paused: false })
    );

    // Neither read sends a value for the bytes.
    let next_indicator = indicator.next();
    let next_pins = pins.next();
    tokio::pin!(next_indicator, next_pins);
    for bytes_done in [3, 7] {
        assert!(transfers
            .downloads_for_test()
            .set_active_progress(RELEASE_EARLY, progress(bytes_done)));
        let polled = tokio::task::unconstrained(std::future::poll_fn(|cx| {
            std::task::Poll::Ready((
                std::future::Future::poll(next_indicator.as_mut(), cx).is_pending(),
                std::future::Future::poll(next_pins.as_mut(), cx).is_pending(),
            ))
        }))
        .await;
        assert_eq!(polled, (true, true), "{bytes_done} bytes sent an activity");
    }
    // The cancel ends the movement and the line through the entry's removal
    // and the worker's drain, each a write of its own, and a query can rerun
    // between them: the test waits for the value that ends each.
    transfers.cancel_download(RELEASE_EARLY).await.unwrap();
    let mut fresh = store.results(subscribe_sync_indicator(store));
    bae_app_base::followed::value_matching(&mut fresh, |next| next.ring.is_none()).await;
    let mut fresh = store.results(subscribe_download_line(store, DownloadKind::Pin));
    bae_app_base::followed::value_matching(&mut fresh, |next| next.is_none()).await;
    pending.abort();
}
