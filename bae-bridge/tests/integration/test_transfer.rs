//! File attachment, uploads, pins, and local copies through the library manager.
//! Coven uses MemoryStorage for cloud reads and writes; bae owns the release
//! transitions, their progress, and their subscribed storage values.

use bae_bridge_transfers::BridgeStorageFilter as StorageFilter;
use bae_records::GallerySource;
use bae_transfers::TransferProgress;
use bae_types::picture_slot::{PictureFit, PictureSlot};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_views::album_detail::ReleaseStorageState;
use std::path::Path;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

async fn setup(tmp: &TestFolder) -> bae_app_base::test_libraries::TestLibrary {
    bae_app_base::test_libraries::open_test_library(tmp.path()).await
}

async fn setup_with_cloud(tmp: &TestFolder) -> bae_app_base::test_libraries::TestLibrary {
    let (library, storage) = bae_app_base::test_libraries::storage_library(
        tmp.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    bae_app_base::test_libraries::connect_storage(library.manager(), library.store(), &storage)
        .await;
    library
}

/// Get a Remote (cloud-only, not pinned) release whose files sit in `cloud`:
/// create it Local, attach its files, and finish the uploads.
async fn create_remote_release(
    mgr: &bae_app_base::test_libraries::TestLibrary,
    db: &bae_store::Store,
    folder: &TestFolder,
    source_dir: &Path,
    files: &[(&str, &[u8])],
) -> String {
    let (release_id, named) =
        crate::create_local_release(mgr.manager(), folder, source_dir, files).await;
    mgr.transfers().upload_release(&release_id).await.unwrap();
    let count = mgr.transfers().drain_uploads_expecting_work().await.unwrap();
    assert_eq!(count, named.len(), "all files uploaded");
    assert_eq!(
        crate::release_storage(db, &release_id).await,
        ReleaseStorageState::InStorage { pinned: false },
        "Remote (cloud-only) after the drain"
    );
    release_id
}

/// Drain a transfer receiver to its terminal event.
async fn collect_progress(mut rx: bae_transfers::TransferProgressFeed) -> Vec<TransferProgress> {
    let mut events = Vec::new();
    while let Some(event) = rx.recv().await {
        let terminal =
            matches!(event, TransferProgress::Complete { .. } | TransferProgress::Failed { .. });
        events.push(event);
        if terminal {
            break;
        }
    }
    events
}

/// Pin `release_id` as the download worker does: its queue entry started, the
/// pin ending it in its write. Returns the events the pin reported and how it
/// ended.
async fn pin_with_events(
    library: &bae_app_base::test_libraries::TestLibrary,
    release_id: &str,
) -> (Vec<TransferProgress>, Result<bae_transfers::Finished, bae_transfers::TransferError>) {
    let transfers = library.transfers();
    let entry = transfers.started_pin_entry_for_test(release_id).await;
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = events.clone();
    let (_, running) = transfers
        .start_pin_transfer(release_id.to_string(), entry, |progress| async move {
            *sink.lock().unwrap() = collect_progress(progress).await;
            Ok(())
        })
        .await
        .unwrap();
    let outcome = running.finish().await;
    let events = std::mem::take(&mut *events.lock().unwrap());
    (events, outcome)
}

/// Wait until the list shows the release as `expected` says where its files
/// are.
async fn expect_storage_state(
    subscription: &bae_bridge_transfers::lists::LiveListWindow,
    release_id: &str,
    expected: ReleaseStorageState,
) {
    let status = match expected {
        ReleaseStorageState::OnThisComputer { .. } | ReleaseStorageState::OnOtherDevice(_) => {
            panic!("these tests have one device, and the cloud keeps its library")
        }
        ReleaseStorageState::OnOneDevice => bae_bridge_shared::BridgeStorageRowStatus::OnOneDevice,
        ReleaseStorageState::InStorage { pinned: false } => {
            bae_bridge_shared::BridgeStorageRowStatus::InStorage
        }
        ReleaseStorageState::InStorage { pinned: true } => {
            bae_bridge_shared::BridgeStorageRowStatus::Pinned
        }
    };
    loop {
        let value = tokio::time::timeout(HANG_GUARD, subscription.next())
            .await
            .expect("storage subscription delivers a value")
            .expect("storage projection resolves");
        if crate::storage_list::storage_rows(&value)
            .iter()
            .any(|row| row.release.id == release_id && row.status == status)
        {
            return;
        }
    }
}

// ---------------------------------------------------------------------------
// The upload enqueue is counted before the drain
// ---------------------------------------------------------------------------

/// An upload attaches the release's files and queues their uploads, which
/// the release's queue count reads the instant the upload returns — before
/// any byte drains — so the upload shows up at once rather than only after
/// it finishes.
#[tokio::test]
async fn uploads_are_counted_before_drain() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let source = tmp.path().join("src");
    let (release_id, named) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &source,
        &[("01.flac", b"aaaaaaaa"), ("02.flac", b"bbbbbbbbbbbb")],
    )
    .await;

    // Enqueue upload through the real coven path; do NOT drain.
    mgr.transfers().upload_release(&release_id).await.unwrap();

    assert_eq!(
        mgr.transfers().count_pending_uploads_for_release(&release_id).await.unwrap(),
        named.len() as i64,
        "every file is queued immediately after upload"
    );
}

// ---------------------------------------------------------------------------
// Host-provided cover file via coven's local store
// ---------------------------------------------------------------------------

/// A cover is a host-provided file: its bytes go to coven's local store
/// store and coven owns the copy. While the release is Local the cover lives in
/// coven's local store and `read_image_bytes` serves its bytes through the image
/// reference — no cloud round-trip and no bae path into coven's store.
#[tokio::test]
async fn test_cover_file_stored_via_local_files_is_readable() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup(&tmp).await;
    let (release_id, _f) =
        crate::create_local_release(mgr.manager(), &tmp, &tmp.path().join("src"), &[]).await;

    // No cover row yet → no bytes.
    assert!(
        bae_app_base::test_libraries::read_cover_image_bytes(&mgr, &release_id).await.is_none(),
        "no cover before one is stored"
    );

    // Store the cover bytes and `covers` row in one coven batch, exactly as
    // import / change_cover does.
    let bytes = b"cover-jpeg-bytes";
    mgr.manager()
        .write_test_cover(bae_records::test_fixtures::test_cover(&release_id, bytes))
        .await
        .unwrap();

    // read_image_bytes serves it from coven's local store, byte-for-byte.
    let read = bae_app_base::test_libraries::read_cover_image_bytes(&mgr, &release_id)
        .await
        .expect("cover resolves to bytes once stored");
    assert_eq!(read, bytes, "the stored cover reads back byte-for-byte");
}

// ---------------------------------------------------------------------------
// Pin / unpin success — through coven's cache
// ---------------------------------------------------------------------------

/// A release's detail carries its download control's state, read from its
/// entry in the download queue.
#[tokio::test]
async fn a_release_detail_says_where_its_download_stands() {
    use bae_bridge_albums::BridgeReleaseDownloadStatus as ReleaseDownloadStatus;
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let db = mgr.store().clone();
    let release_id =
        create_remote_release(&mgr, &db, &tmp, &tmp.path().join("src"), &[("a.flac", b"bytes-a")])
            .await;
    let status = |db: bae_store::Store, release_id: String| async move {
        bae_bridge_albums::reads::release_storage::find_release_storage_band(&db, &release_id)
            .await
            .unwrap()
            .expect("the library holds the release")
            .download_status
    };
    assert_eq!(
        status(db.clone(), release_id.clone()).await,
        Some(ReleaseDownloadStatus::Available)
    );

    mgr.transfers().set_downloads_paused(true).await.unwrap();
    mgr.transfers().enqueue_pins(vec![release_id.clone()]).await.unwrap();
    assert_eq!(status(db.clone(), release_id.clone()).await, Some(ReleaseDownloadStatus::Queued));
}

/// Pin a Remote cloud-only release: coven fetches its files from the cloud into
/// the pinned cache, so it reads as (Remote, pinned). Its progress counts
/// against the release's whole size, never goes back, and reaches that size
/// before the pin completes. Which steps it reports before that depends on
/// how coven's download watch races the query of kept files, so none is
/// asserted.
#[tokio::test]
async fn test_pin_remote_fetches_into_pinned_cache() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let db = mgr.store().clone();
    let release_id = create_remote_release(
        &mgr,
        &db,
        &tmp,
        &tmp.path().join("src"),
        &[("a.flac", b"pin-bytes-a"), ("b.flac", b"pin-bytes-b")],
    )
    .await;

    let (events, outcome) = pin_with_events(&mgr, &release_id).await;
    outcome.expect("pin task completes");
    let Some((TransferProgress::Complete { .. }, before)) = events.split_last() else {
        panic!("a pin completes: {events:?}");
    };
    let progress: Vec<_> = before
        .iter()
        .map(|event| match event {
            TransferProgress::Progress { progress } => progress,
            other => panic!("only progress before completion: {other:?}"),
        })
        .collect();
    assert!(
        progress.iter().all(|progress| progress.bytes_total == 22),
        "progress counts against the release's size: {progress:?}"
    );
    assert!(
        progress.windows(2).all(|pair| pair[0].bytes_done <= pair[1].bytes_done),
        "progress never goes back: {progress:?}"
    );
    assert_eq!(
        progress.last().map(|progress| progress.bytes_done),
        Some(22),
        "the pin reports every byte before it completes"
    );
    assert_eq!(
        crate::release_storage(&db, &release_id).await,
        ReleaseStorageState::InStorage { pinned: true }
    );
}

/// A release's storage band shows it pinned once its files are, and
/// unpinned again once they aren't.
#[tokio::test]
async fn the_storage_band_follows_a_releases_pin() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let release_id = create_remote_release(
        &mgr,
        mgr.store(),
        &tmp,
        &tmp.path().join("src"),
        &[("a.flac", b"follow-bytes")],
    )
    .await;
    let release =
        bae_bridge_albums::live_reads::subscribe_release_storage_band(mgr.manager(), mgr.store());
    release.set(Some(release_id.clone())).unwrap();
    let shown = |pinned: bool| {
        let release = &release;
        async move {
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let value = release.next().await.expect("the storage band resolves");
                    if value.value.is_some_and(|band| {
                        band.storage_state
                            == bae_bridge_albums::BridgeReleaseStorageState::InStorage { pinned }
                    }) {
                        break;
                    }
                }
            })
            .await
            .unwrap_or_else(|_| panic!("the storage band never showed pinned = {pinned}"));
        }
    };
    shown(false).await;

    pin_with_events(&mgr, &release_id).await.1.expect("pin task completes");
    shown(true).await;

    mgr.transfers().unpin_releases(std::slice::from_ref(&release_id)).await.unwrap();
    shown(false).await;
}

/// Unpin a Remote pinned release: coven moves its files out of the pinned cache
/// into the evictable cache, so it reads as (Remote, not pinned).
#[tokio::test]
async fn test_unpin_remote_drops_from_pinned_cache() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let db = mgr.store().clone();
    let release_id = create_remote_release(
        &mgr,
        &db,
        &tmp,
        &tmp.path().join("src"),
        &[("a.flac", b"unpin-bytes")],
    )
    .await;

    pin_with_events(&mgr, &release_id).await.1.expect("pin task completes");
    assert_eq!(
        crate::release_storage(&db, &release_id).await,
        ReleaseStorageState::InStorage { pinned: true }
    );

    mgr.transfers().unpin_releases(std::slice::from_ref(&release_id)).await.unwrap();
    assert_eq!(
        crate::release_storage(&db, &release_id).await,
        ReleaseStorageState::InStorage { pinned: false }
    );
}

// ---------------------------------------------------------------------------
// Reading a release file surfaces a missing original as an error
// ---------------------------------------------------------------------------

/// Reading a Local release whose original file vanished returns an error.
#[tokio::test]
async fn test_missing_external_source_maps_to_error() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup(&tmp).await;
    let source_dir = tmp.path().join("src");
    let (release_id, _f) =
        crate::create_local_release(mgr.manager(), &tmp, &source_dir, &[("a.flac", b"present")])
            .await;
    let file =
        mgr.manager().get_files_for_release(&release_id).await.unwrap().into_iter().next().unwrap();

    // The user moved or deleted their original file.
    tmp.remove(source_dir.join("a.flac"));

    let result = mgr
        .manager()
        .read_gallery_bytes(
            &release_id,
            &GallerySource::ReleaseFile { file_id: file.id },
            PictureSlot { pixels: 1800, fit: PictureFit::Contain },
        )
        .await;
    assert!(result.is_err(), "a vanished external source must surface a read error");
}

// ---------------------------------------------------------------------------
// Transition completions deliver new storage values
// ---------------------------------------------------------------------------

/// A drained upload and audio detachment both change the subscribed Storage
/// Manager value without a separate library event or another read from the UI.
#[tokio::test]
async fn transition_completions_deliver_storage_values() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let source_dir = tmp.path().join("src");
    let (release_id, _named) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &source_dir,
        &[("a.flac", b"round-trip-bytes")],
    )
    .await;
    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();
    let values = crate::storage_list::storage_top(
        &services,
        &crate::storage_list::by_title(),
        StorageFilter::All,
        50,
    );
    expect_storage_state(&values, &release_id, ReleaseStorageState::OnOneDevice).await;

    mgr.transfers().upload_release(&release_id).await.unwrap();
    mgr.transfers().drain_uploads_expecting_work().await.unwrap();
    expect_storage_state(&values, &release_id, ReleaseStorageState::InStorage { pinned: false })
        .await;

    let dest = tmp.create_folder("brought-back");
    mgr.transfers().move_releases_to_this_device(vec![release_id.clone()], &dest).await.unwrap();
    expect_storage_state(&values, &release_id, ReleaseStorageState::OnOneDevice).await;
}

/// The Storage Manager's inspector shows, and its actions act on, a release
/// only while the list holds it: the list answers with the id of each
/// selected release it holds wherever it sits, in a window or not, and a
/// selected release whose upload finishes leaves the Local list and the
/// answer together.
#[tokio::test]
async fn selected_releases_leave_the_local_list_with_their_upload() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let (first, _) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &tmp.path().join("first"),
        &[("a.flac", b"first")],
    )
    .await;
    let (second, _) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &tmp.path().join("second"),
        &[("b.flac", b"second")],
    )
    .await;
    mgr.transfers().upload_release(&first).await.unwrap();
    mgr.transfers().upload_release(&second).await.unwrap();

    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();
    let selected: std::collections::BTreeSet<String> =
        [first.clone(), second.clone()].into_iter().collect();
    // One row on screen, so one selected release sits outside it.
    let values = crate::storage_list::storage_top(
        &services,
        &crate::storage_list::by_title(),
        StorageFilter::Local,
        1,
    );
    let counts = crate::storage_list::storage_count(&services, StorageFilter::Local);
    let selection = crate::storage_list::storage_selection(&services, StorageFilter::Local);
    selection.set(selected.clone()).unwrap();

    let window = tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("storage window delivers")
        .expect("storage window resolves");
    let shown = crate::storage_list::storage_rows(&window);
    assert_eq!(counts.next().await.unwrap().rows, 2);
    assert_eq!(shown.len(), 1);
    let queued = next_held_with(&selection, 2).await;
    let selected_ids = queued.release_ids.into_iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        selected_ids, selected,
        "a selected release outside every window is still in the list"
    );

    mgr.transfers().drain_uploads_expecting_work().await.unwrap();
    loop {
        let counted = tokio::time::timeout(HANG_GUARD, counts.next())
            .await
            .expect("the count follows the uploads")
            .unwrap();
        if counted.rows == 0 {
            // The wait ends only on an answer that holds none of them: an
            // uploaded release is no longer in the Local list.
            next_selection_with(&selection, |value| value.held.is_none()).await;
            break;
        }
    }
}

/// Wait for the next value of `selection` in which the list holds `count` of
/// the selected releases, and return what it holds.
async fn next_held_with(
    selection: &bae_bridge_transfers::live_reads::LiveStorageSelection,
    count: usize,
) -> bae_bridge_transfers::BridgeHeldStorageSelection {
    next_selection_with(selection, |value| {
        value.held.as_ref().is_some_and(|held| held.release_ids.len() == count)
    })
    .await
    .held
    .expect("the accepted value holds releases")
}

/// Wait for the next value of `selection` that `holds` accepts, and return
/// it.
async fn next_selection_with(
    selection: &bae_bridge_transfers::live_reads::LiveStorageSelection,
    holds: impl Fn(&bae_bridge_transfers::BridgeStorageSelection) -> bool,
) -> bae_bridge_transfers::BridgeStorageSelection {
    loop {
        let value = tokio::time::timeout(HANG_GUARD, selection.next())
            .await
            .expect("storage selection delivers a value")
            .expect("storage selection resolves");
        if holds(&value) {
            return value;
        }
    }
}

/// The Storage Manager offers a selection only the storage actions every
/// selected release allows, and the list's value says which those are,
/// whether or not each selected release sits in a window.
#[tokio::test]
async fn a_selection_is_offered_the_actions_all_its_releases_allow() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let pinned = create_remote_release(
        &mgr,
        mgr.store(),
        &tmp,
        &tmp.path().join("pinned"),
        &[("a.flac", b"pinned")],
    )
    .await;
    let unpinned = create_remote_release(
        &mgr,
        mgr.store(),
        &tmp,
        &tmp.path().join("unpinned"),
        &[("b.flac", b"unpinned")],
    )
    .await;
    pin_with_events(&mgr, &pinned).await.1.expect("pin task completes");

    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();
    let selection = crate::storage_list::storage_selection(&services, StorageFilter::All);
    let select = |selected: &[&String]| {
        selection.set(selected.iter().map(|id| (*id).clone()).collect()).unwrap();
    };
    select(&[&pinned, &unpinned]);

    use bae_bridge_shared::BridgeReleaseStorageAction::{MoveToThisDevice, Pin};
    let both = next_held_with(&selection, 2).await;
    assert_eq!(
        both.actions,
        [MoveToThisDevice],
        "a pinned and an unpinned release share only detaching their audio"
    );

    select(&[&unpinned]);
    let one = next_held_with(&selection, 1).await;
    assert_eq!(one.actions, [Pin, MoveToThisDevice]);
}

/// The ids of the rows of the next window `values` delivers.
async fn next_storage_ids(values: &bae_bridge_transfers::lists::LiveListWindow) -> Vec<String> {
    let value = tokio::time::timeout(HANG_GUARD, values.next())
        .await
        .expect("the storage window delivers")
        .expect("the storage window resolves");
    crate::storage_list::storage_rows(&value).iter().map(|row| row.release.id.clone()).collect()
}

/// A release of `size` bytes, uploaded: the Storage Manager lists it as in
/// storage.
async fn uploaded_release_of(
    mgr: &bae_app_base::test_libraries::TestLibrary,
    tmp: &TestFolder,
    name: &str,
    size: usize,
) -> String {
    let (id, _) = crate::create_local_release(
        mgr.manager(),
        tmp,
        &tmp.path().join(name),
        &[("a.flac", &vec![0u8; size])],
    )
    .await;
    mgr.transfers().upload_release(&id).await.unwrap();
    mgr.transfers().drain_uploads_expecting_work().await.unwrap();
    id
}

/// `filter` lists the releases of a library it shows, and counts and sizes
/// them: the library holds two uploaded releases, of 100 and 50 bytes, and one
/// of 1,000 bytes only on this device. `shown` picks the releases `filter`
/// shows from the uploaded ones and the local one.
async fn the_filter_lists_counts_and_sizes(
    filter: StorageFilter,
    shown: fn([String; 2], String) -> Vec<String>,
    size: u64,
) {
    use bae_bridge_transfers::BridgeTransfersListCountExtra;
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let uploaded = uploaded_release_of(&mgr, &tmp, "remote", 100).await;
    let other_uploaded = uploaded_release_of(&mgr, &tmp, "other-remote", 50).await;
    let (local, _) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &tmp.path().join("local"),
        &[("a.flac", &vec![0u8; 1_000])],
    )
    .await;
    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();
    let mut expected = shown([uploaded, other_uploaded], local);

    let values =
        crate::storage_list::storage_top(&services, &crate::storage_list::by_title(), filter, 50);
    let mut listed = next_storage_ids(&values).await;
    listed.sort();
    expected.sort();
    assert_eq!(listed, expected);
    let counted = crate::storage_list::storage_count(&services, filter).next().await.unwrap();
    assert_eq!(counted.rows as usize, expected.len());
    assert_eq!(
        counted.extra,
        BridgeTransfersListCountExtra::Storage { total_size: size, searching: false }
    );
}

#[tokio::test]
async fn the_all_filter_lists_counts_and_sizes_every_release() {
    the_filter_lists_counts_and_sizes(
        StorageFilter::All,
        |[first, second], local| vec![first, second, local],
        1_150,
    )
    .await;
}

#[tokio::test]
async fn the_local_filter_lists_counts_and_sizes_the_releases_on_this_device_only() {
    the_filter_lists_counts_and_sizes(StorageFilter::Local, |_, local| vec![local], 1_000).await;
}

#[tokio::test]
async fn the_uploaded_filter_lists_counts_and_sizes_the_uploaded_releases() {
    the_filter_lists_counts_and_sizes(StorageFilter::Remote, |uploaded, _| uploaded.to_vec(), 150)
        .await;
}

/// Sorting by storage puts the releases waiting or downloading to be pinned
/// first, then the local ones, then the cloud-only ones, each row showing
/// where it sorts; descending reverses it, and each filter keeps the order
/// among the releases it shows.
#[tokio::test]
async fn sorting_by_storage_orders_the_rows_by_where_their_files_are() {
    use bae_bridge_shared::BridgeSortDirection;
    use bae_bridge_shared::{BridgeDownloadEntryStep, BridgeStorageRowStatus};
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let cloud = uploaded_release_of(&mgr, &tmp, "cloud", 10).await;
    let pinning = uploaded_release_of(&mgr, &tmp, "pinning", 10).await;
    let (local, _) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &tmp.path().join("local"),
        &[("a.flac", b"local")],
    )
    .await;
    mgr.transfers().set_downloads_paused(true).await.unwrap();
    mgr.transfers().enqueue_pins(vec![pinning.clone()]).await.unwrap();
    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();

    let sorted = |direction, filter| {
        let sort = bae_bridge_transfers::BridgeStorageSort {
            field: bae_bridge_transfers::BridgeStorageSortField::Storage,
            direction,
        };
        crate::storage_list::storage_top(&services, &sort, filter, 50)
    };
    let ascending = vec![pinning.clone(), local.clone(), cloud.clone()];
    let all = sorted(BridgeSortDirection::Ascending, StorageFilter::All);
    let value = tokio::time::timeout(HANG_GUARD, all.next()).await.unwrap().unwrap();
    let rows = crate::storage_list::storage_rows(&value);
    assert_eq!(rows.iter().map(|row| row.release.id.clone()).collect::<Vec<_>>(), ascending);
    assert_eq!(
        rows.iter().map(|row| row.status.clone()).collect::<Vec<_>>(),
        vec![
            BridgeStorageRowStatus::Pinning { step: BridgeDownloadEntryStep::Queued },
            BridgeStorageRowStatus::OnOneDevice,
            BridgeStorageRowStatus::InStorage,
        ],
        "each row shows where it sorts"
    );
    let mut descending = ascending.clone();
    descending.reverse();
    assert_eq!(
        next_storage_ids(&sorted(BridgeSortDirection::Descending, StorageFilter::All)).await,
        descending
    );
    assert_eq!(
        next_storage_ids(&sorted(BridgeSortDirection::Ascending, StorageFilter::Local)).await,
        vec![local.clone()]
    );
    assert_eq!(
        next_storage_ids(&sorted(BridgeSortDirection::Ascending, StorageFilter::Remote)).await,
        vec![pinning.clone(), cloud.clone()]
    );
}

/// A selection of releases offers only cancelling while one of them is
/// mid-transition (its files wait to upload), and what every one of them
/// offers once it has uploaded.
#[tokio::test]
async fn a_selection_with_a_release_mid_upload_offers_only_cancelling() {
    bae_util::test_logs::install();
    let tmp = TestFolder::new();
    let mgr = setup_with_cloud(&tmp).await;
    let (release, _) = crate::create_local_release(
        mgr.manager(),
        &tmp,
        &tmp.path().join("queued"),
        &[("a.flac", b"bytes-a")],
    )
    .await;
    mgr.transfers().upload_release(&release).await.unwrap();
    let services = bae_bridge::test_services::start_transfers_services(&mgr).await.unwrap();
    let selection = crate::storage_list::storage_selection(&services, StorageFilter::All);
    selection.set(std::iter::once(release.clone()).collect()).unwrap();

    let queued = next_held_with(&selection, 1).await;
    assert!(queued.actions.is_empty());
    assert!(queued.cancel_only, "files wait to upload: the selection offers only Cancel");

    mgr.transfers().drain_uploads_expecting_work().await.unwrap();
    loop {
        let held = next_held_with(&selection, 1).await;
        if !held.cancel_only {
            assert!(held
                .actions
                .contains(&bae_bridge_shared::BridgeReleaseStorageAction::MoveToThisDevice));
            break;
        }
    }
}
