//! The screens' live reads over the library: each follows
//! the library's state as writes, transfers and transitions change it, and
//! moves to another id or view in place.

use bae_app_base::test_libraries::{
    insert_local_release_with_files, insert_release, insert_release_with_queued_uploads,
    storage_library, test_album, test_release, TestLibrary,
};
use bae_bridge_shared::BridgeStorageRowStatus as StorageRowStatus;
use bae_records::DbRelease;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use coven::MemoryStorage;
use std::sync::Arc;

/// A test library over in-memory storage, with storage not yet set up.
async fn open_library() -> (TestLibrary, Arc<MemoryStorage>, TestFolder) {
    let dir = TestFolder::new();
    let (library, storage) = storage_library(
        dir.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    (library, storage, dir)
}

/// `count` albums titled "Album 0", "Album 1", …, each with one release.
async fn seed_albums(library: &TestLibrary, count: usize) {
    for i in 0..count {
        let mut album = test_album();
        album.title = format!("Album {i}");
        library.records().insert_album(&album).await.unwrap();
        insert_release(library.records(), &test_release(&album.id)).await;
    }
}

/// A library with storage set up and a release whose one file waits to
/// upload, and that file's id.
async fn queued_upload_library(
    folder: &str,
) -> (TestLibrary, Arc<MemoryStorage>, TestFolder, DbRelease, String) {
    let (library, storage, dir) = open_library().await;
    bae_app_base::test_libraries::connect_storage(library.manager(), library.store(), &storage)
        .await;
    let release = insert_release_with_queued_uploads(
        &library,
        &dir,
        folder,
        "Test Album",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    let file_id = library.records().get_files_for_release(&release.id).await.unwrap()[0].id.clone();
    (library, storage, dir, release, file_id)
}

/// Pull `next` until `wanted` holds of a value, failing if none ever does.
async fn until<Value, Error: std::fmt::Debug>(
    what: &str,
    mut next: impl AsyncFnMut() -> Result<Value, Error>,
    wanted: impl Fn(&Value) -> bool,
) {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            if wanted(&next().await.unwrap()) {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what}"));
}

/// Opening an album while sync runs still shows the album.
///
/// A running sync cycle keeps coven's reader busy and writes rows the album
/// detail's query reads the whole time, and no rate of either may stop the
/// query from reaching its first value: a subscription that keeps restarting
/// its read delivers neither a value nor an error, which reads on screen as a
/// spinner that never resolves. The release detail and the storage page read
/// the same way, through the same `LiveRead`.
///
/// The load here is sync-shaped without a sync loop: reads keeping coven's
/// reader connection busy so the query's read waits its turn behind them, and
/// a steady stream of writes to a row the query reads, a release of the album
/// entering and leaving the download queue. Both are paced by something
/// other than the CPU — the reads by the connection thread, the writes by a
/// timer — so this runtime stays able to schedule the deadline below, and a
/// regression fails on it instead of hanging.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn album_detail_delivers_while_sync_shaped_load_runs() {
    let (manager, _storage, temp_dir) = open_library().await;
    let album = test_album();
    manager.records().insert_album(&album).await.unwrap();
    let mut releases = Vec::new();
    for _ in 0..25 {
        let release = test_release(&album.id);
        insert_release(manager.records(), &release).await;
        releases.push(release.id);
    }

    let (stored, _) = crate::create_local_release(
        manager.manager(),
        &temp_dir,
        &temp_dir.path().join("stored"),
        &[("a.flac", b"audio")],
    )
    .await;
    let file = manager.records().get_files_for_release(&stored).await.unwrap()[0].file;

    let mut load = Vec::new();
    for _ in 0..8 {
        let db = manager.store().clone();
        let records = bae_records::test_fixtures::test_records(&db);
        let album_id = album.id.clone();
        load.push(bae_util::test_spawn::task(async move {
            loop {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "this is load on the db; each read's answer is not the point"
                )]
                let _ = records.get_releases_for_album(&album_id).await;
            }
        }));
    }
    let db = manager.store().clone();
    let queued = releases[0].clone();
    let queueing = manager.transfers().clone();
    // The library has no storage set up, so coven fails a pin that it reaches
    // before the load cancels it, which writes to the same rows.
    load.push(bae_util::test_spawn::task(async move {
        loop {
            let release = queued.clone();
            db.call(move |sql| {
                bae_transfers::queue_pins_of_file_on(sql, std::slice::from_ref(&release), file)
            })
            .await
            .unwrap();
            queueing.cancel_download(&queued).await.unwrap();
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
    }));

    let values =
        bae_bridge_albums::live_reads::subscribe_album_head(manager.manager(), manager.store());
    values.set(Some(album.id.clone())).unwrap();
    let delivered = tokio::time::timeout(HANG_GUARD, async {
        loop {
            match values.next().await {
                Ok(snapshot) if snapshot.id.is_none() => continue,
                other => return other,
            }
        }
    })
    .await;

    // Before the assertions, so a failure reports rather than leaving the
    // load running.
    for task in load {
        task.abort();
    }
    drop(values);

    let detail = delivered
        .expect("the album detail arrives while sync-shaped load runs")
        .expect("the album detail resolves")
        .value
        .expect("the album is present");
    assert_eq!(detail.album.id, album.id);
}

/// A detail view that moves to another album moves its one read: the next
/// value answers the new id, and clearing the id reads nothing.
#[tokio::test]
async fn album_detail_moves_between_albums_on_one_subscription() {
    let (manager, _storage, _temp_dir) = open_library().await;
    let mut albums = Vec::new();
    for title in ["Album One", "Album Two"] {
        let mut album = test_album();
        album.title = title.to_string();
        manager.records().insert_album(&album).await.unwrap();
        insert_release(manager.records(), &test_release(&album.id)).await;
        albums.push(album);
    }
    let values =
        bae_bridge_albums::live_reads::subscribe_album_head(manager.manager(), manager.store());
    let next_for = |id: Option<String>| {
        let values = &values;
        async move {
            loop {
                let snapshot = tokio::time::timeout(HANG_GUARD, values.next())
                    .await
                    .expect("the album detail delivers")
                    .expect("the album detail resolves");
                if snapshot.id == id {
                    return snapshot;
                }
            }
        }
    };

    let request = Some(albums[0].id.clone());
    values.set(request.clone()).unwrap();
    let first = next_for(request).await;
    assert_eq!(first.value.expect("present").album.title, "Album One");

    let request = Some(albums[1].id.clone());
    values.set(request.clone()).unwrap();
    let second = next_for(request).await;
    assert_eq!(second.value.expect("present").album.title, "Album Two");

    values.set(None).unwrap();
    assert!(next_for(None).await.value.is_none());
}

/// The album page's head follows the delete of its album: it reads none.
#[tokio::test]
async fn the_album_head_follows_the_delete_of_its_album() {
    let (manager, _storage, _temp_dir) = open_library().await;
    let album = test_album();
    manager.records().insert_album(&album).await.unwrap();
    insert_release(manager.records(), &test_release(&album.id)).await;
    let values =
        bae_bridge_albums::live_reads::subscribe_album_head(manager.manager(), manager.store());
    values.set(Some(album.id.clone())).unwrap();
    let shows = |present: bool| {
        let values = &values;
        async move {
            loop {
                let snapshot = tokio::time::timeout(HANG_GUARD, values.next())
                    .await
                    .expect("the album detail delivers")
                    .expect("the album detail resolves");
                if snapshot.id.is_some() && snapshot.value.is_some() == present {
                    return;
                }
            }
        }
    };
    shows(true).await;

    manager.manager().delete_album(&album.id).await.unwrap();

    shows(false).await;
}

/// A release's storage choices follow whether the library syncs within its one read:
/// a local release offers none until storage is set up, then offers its
/// upload, with nothing asked of the subscription in between.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_storage_band_offers_storage_once_storage_is_set_up() {
    let (manager, storage, temp_dir) = open_library().await;
    let release = insert_local_release_with_files(
        manager.records(),
        &temp_dir,
        "local-source",
        "Test Album",
        &[("a.flac", b"aaa")],
    )
    .await;
    let values = bae_bridge_albums::live_reads::subscribe_release_storage_band(
        manager.manager(),
        manager.store(),
    );
    values.set(Some(release.id.clone())).unwrap();
    let actions_until = |accept: fn(&[bae_bridge_shared::BridgeReleaseStorageAction]) -> bool| {
        let values = &values;
        async move {
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let snapshot = values.next().await.expect("the storage band resolves");
                    if let Some(band) = snapshot.value {
                        if accept(&band.storage_actions) {
                            return band.storage_actions;
                        }
                    }
                }
            })
            .await
            .expect("the storage band shows the expected storage choices")
        }
    };
    actions_until(|actions| actions.is_empty()).await;
    bae_app_base::test_libraries::connect_storage(manager.manager(), manager.store(), &storage)
        .await;
    assert_eq!(
        actions_until(|actions| !actions.is_empty()).await,
        vec![bae_bridge_shared::BridgeReleaseStorageAction::Upload]
    );
}

/// A pin reaches the storage view as it lands, from coven's pin-state watch:
/// no sync cycle runs behind this connection and no transfer reports it.
#[tokio::test]
async fn a_pin_reaches_the_storage_view_without_a_sync_cycle() {
    let (manager, storage, temp_dir) = open_library().await;
    bae_app_base::test_libraries::connect_storage(manager.manager(), manager.store(), &storage)
        .await;
    let release = insert_local_release_with_files(
        manager.records(),
        &temp_dir,
        "pin-watch",
        "Pin Watch",
        &[("track.flac", b"track-bytes")],
    )
    .await;
    manager.transfers().upload_release(&release.id).await.unwrap();
    manager.transfers().drain_uploads_expecting_work().await.unwrap();

    let services = bae_bridge::test_services::start_transfers_services(&manager).await.unwrap();
    let values = crate::storage_list::storage_top(
        &services,
        &crate::storage_list::by_title(),
        bae_bridge_transfers::BridgeStorageFilter::All,
        50,
    );
    let pinned = |value: &bae_bridge_transfers::lists::ListWindowValue| {
        crate::storage_list::storage_rows(value)
            .iter()
            .find(|row| row.release.id == release.id)
            .map(|row| row.status == StorageRowStatus::Pinned)
    };
    let first = values.next().await.unwrap();
    assert_eq!(pinned(&first), Some(false));

    manager.transfers().enqueue_pins(vec![release.id.clone()]).await.unwrap();

    loop {
        let value = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("the pin reaches the storage view")
            .unwrap();
        if pinned(&value) == Some(true) {
            break;
        }
    }
}

async fn next_storage_value(
    values: &bae_bridge_transfers::lists::LiveListWindow,
) -> bae_bridge_transfers::lists::ListWindowValue {
    tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("the storage window delivers")
        .expect("the storage window resolves")
}

/// The Storage Manager reads each window of its list as a live read of its
/// own: moving a window to a row it holds delivers the rows from there on the
/// same subscription, a new sort or filter is another list, and the filtered
/// set's count and total size are a read of their own.
#[tokio::test]
async fn a_storage_window_moves_in_place_and_the_count_is_its_own() {
    let (manager, _storage, _temp_dir) = open_library().await;
    seed_albums(&manager, 3).await;
    let services = bae_bridge::test_services::start_transfers_services(&manager).await.unwrap();
    let titles = |value: &bae_bridge_transfers::lists::ListWindowValue| {
        crate::storage_list::storage_rows(value)
            .iter()
            .map(|row| row.album.title.clone())
            .collect::<Vec<_>>()
    };
    let ascending = crate::storage_list::by_title();
    let all = bae_bridge_transfers::BridgeStorageFilter::All;
    let values = crate::storage_list::storage_top(&services, &ascending, all, 2);
    let counts = crate::storage_list::storage_count(&services, all);

    let first = next_storage_value(&values).await;
    assert_eq!(titles(&first), vec!["Album 0", "Album 1"]);
    assert_eq!(counts.next().await.unwrap().rows, 3, "one count answers every window");
    let last = first.keys.last().cloned().expect("the window holds rows");

    values.set(bae_store::ListWindow { from: Some(last), limit: 2 }).unwrap();
    let scrolled = next_storage_value(&values).await;
    assert_eq!(titles(&scrolled), vec!["Album 1", "Album 2"]);

    let descending = bae_bridge_transfers::BridgeStorageSort {
        direction: bae_bridge_shared::BridgeSortDirection::Descending,
        ..ascending
    };
    let resorted = crate::storage_list::storage_top(&services, &descending, all, 2);
    assert_eq!(titles(&next_storage_value(&resorted).await), vec!["Album 2", "Album 1"]);

    let local = bae_bridge_transfers::BridgeStorageFilter::Local;
    let local_counts = crate::storage_list::storage_count(&services, local);
    let counted = local_counts.next().await.unwrap();
    assert_eq!(counted.rows, 3, "every seeded release is local");
    assert_eq!(counted.items, counted.rows);
    assert_eq!(
        counted.extra,
        bae_bridge_transfers::BridgeTransfersListCountExtra::Storage {
            total_size: 0,
            searching: false
        }
    );
}

/// A release queued to be moved to this device reaches its storage band and
/// the Storage Manager, each read from its download queue entry: while it
/// waits the release shows it and offers no storage action, and a cancel takes
/// it out of both.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_to_this_device_entry_reaches_the_reads() {
    let (manager, storage, dir) = open_library().await;
    bae_app_base::test_libraries::connect_storage(manager.manager(), manager.store(), &storage)
        .await;
    let (release_id, _files) = crate::create_local_release(
        manager.manager(),
        &dir,
        &dir.path().join("originals"),
        &[("a.flac", b"audio")],
    )
    .await;
    manager.transfers().upload_release(&release_id).await.unwrap();
    manager.transfers().drain_uploads_expecting_work().await.unwrap();

    let services = bae_bridge::test_services::start_transfers_services(&manager).await.unwrap();
    let band = bae_bridge_albums::live_reads::subscribe_release_storage_band(
        manager.manager(),
        manager.store(),
    );
    band.set(Some(release_id.clone())).unwrap();
    let storage_browse = crate::storage_list::storage_top(
        &services,
        &crate::storage_list::by_title(),
        bae_bridge_transfers::BridgeStorageFilter::All,
        50,
    );
    let waiting = Some(StorageRowStatus::MovingToThisDevice {
        step: bae_bridge_shared::BridgeDownloadEntryStep::Queued,
    });
    let release_shows = |change: Option<StorageRowStatus>| {
        move |snapshot: &bae_bridge_shared::live_reads::DetailSnapshot<
            bae_bridge_albums::BridgeReleaseStorageBand,
        >| {
            snapshot.value.as_ref().is_some_and(|band| {
                band.change == change && band.storage_actions.is_empty() == change.is_some()
            })
        }
    };
    let row_shows = |status: StorageRowStatus| {
        move |value: &bae_bridge_transfers::lists::ListWindowValue| {
            crate::storage_list::storage_rows(value).iter().any(|row| row.status == status)
        }
    };

    until("the release shows no move-to-this-device", || band.next(), release_shows(None)).await;
    until("the row rests", || storage_browse.next(), row_shows(StorageRowStatus::InStorage)).await;

    // coven leaves the download waiting.
    manager.transfers().set_downloads_paused(true).await.unwrap();
    let folder = dir.create_folder("local");
    manager
        .transfers()
        .move_releases_to_this_device(vec![release_id.clone()], &folder)
        .await
        .unwrap();
    until(
        "the release shows the move-to-this-device",
        || band.next(),
        release_shows(waiting.clone()),
    )
    .await;
    until(
        "the row shows the move-to-this-device",
        || storage_browse.next(),
        row_shows(StorageRowStatus::MovingToThisDevice {
            step: bae_bridge_shared::BridgeDownloadEntryStep::Queued,
        }),
    )
    .await;

    manager.transfers().cancel_release_transition(&release_id).await.unwrap();
    until("the release's move-to-this-device ends", || band.next(), release_shows(None)).await;
    until("the row rests again", || storage_browse.next(), row_shows(StorageRowStatus::InStorage))
        .await;
}

/// The inspector's request for the release `release_id`, selected in the list
/// of every release.
pub(crate) fn inspecting(release_id: &str) -> bae_bridge_transfers::BridgeStorageInspectorRequest {
    bae_bridge_transfers::BridgeStorageInspectorRequest {
        filter: bae_bridge_transfers::BridgeStorageFilter::All,
        search: String::new(),
        selected: vec![release_id.to_string()],
    }
}

/// Follow the inspector until it shows a value `accept` takes.
pub(crate) async fn inspector_until(
    inspector: &bae_bridge_shared::live_reads::LiveDetail<
        bae_bridge_transfers::BridgeStorageInspector,
        bae_bridge_transfers::BridgeStorageInspectorRequest,
    >,
    accept: impl Fn(&bae_bridge_transfers::BridgeStorageInspector) -> bool,
) -> bae_bridge_transfers::BridgeStorageInspector {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let snapshot = inspector.next().await.expect("the inspector reads");
            if let Some(value) = snapshot.value.filter(|value| accept(value)) {
                break value;
            }
        }
    })
    .await
    .expect("the inspector shows the expected value")
}

/// The Storage Manager inspector shows each of its release's files beside
/// its upload while one waits, and the file whose original the upload found
/// missing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_inspector_shows_each_files_upload_and_its_missing_original() {
    let (manager, _storage, temp, release, file_id) = queued_upload_library("inspected").await;
    let inspector = bae_bridge_transfers::live_reads::subscribe_storage_inspector(
        manager.manager(),
        manager.store(),
    );
    inspector.set(Some(inspecting(&release.id))).unwrap();
    use bae_bridge_transfers::BridgeStorageInspectorTransfer as StorageInspectorTransfer;
    let waiting = inspector_until(&inspector, |value| {
        value.files.iter().any(|row| row.id == file_id && row.upload.is_some())
    })
    .await;
    assert!(waiting
        .transfers
        .iter()
        .any(|transfer| matches!(transfer, StorageInspectorTransfer::Upload { .. })));

    // The upload can't read an original that moved, so the move waits for
    // that file, which the inspector names.
    temp.remove("inspected/a.flac");
    assert_eq!(manager.transfers().drain_uploads_expecting_work().await.unwrap(), 0);
    inspector_until(&inspector, |value| {
        value.files.iter().any(|row| {
            row.id == file_id
                && row.problem == Some(bae_bridge_transfers::BridgeFileProblem::OriginalMissing)
        })
    })
    .await;
}

/// An upload storage refused waits on its own record, and the inspector
/// shows the error coven kept beside it.
#[tokio::test]
async fn the_inspector_shows_the_error_an_upload_met() {
    let (manager, storage, _temp, release, file_id) = queued_upload_library("refused").await;
    let inspector = bae_bridge_transfers::live_reads::subscribe_storage_inspector(
        manager.manager(),
        manager.store(),
    );
    inspector.set(Some(inspecting(&release.id))).unwrap();
    storage
        .set_faults(coven::Faults {
            refuse_file_uploads: 1,
            failure: coven::StorageFailure::Network,
            response: Some(500),
            ..coven::Faults::none()
        })
        .await;
    assert_eq!(manager.transfers().drain_uploads_expecting_work().await.unwrap(), 0);
    inspector_until(&inspector, |value| {
        value.files.iter().any(|row| {
            row.id == file_id
                && row
                    .upload
                    .as_ref()
                    .and_then(|upload| upload.pending.as_ref())
                    .and_then(|wait| wait.reason.detail.as_deref())
                    .is_some_and(|cause| cause.contains("500"))
        })
    })
    .await;
}
