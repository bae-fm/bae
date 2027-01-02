//! The releases that the library downloads, which coven queues and runs: what
//! a pin asks for and passes over, pausing, cancelling and retrying one, a
//! connection that drops, and how the storage list shows a release that
//! downloads.

use super::*;
use crate::manager::tests::*;
use crate::test_libraries::{downloads_ended, downloads_until, pin_and_wait};
use bae_records::TransferWait;
use bae_transfers::download_rows::ListedDownload;
use bae_transfers::{DownloadStep, QueueWait};
use bae_util::test_files::TestFolder;
use coven::DownloadKind;

/// Each release that the library downloads, in the order asked, with where it
/// stands.
async fn steps_now(manager: &LibraryManager) -> Vec<(String, DownloadStep)> {
    downloads_now(manager)
        .await
        .into_iter()
        .map(|download| (download.release_id, download.step))
        .collect()
}

fn failed(download: &ListedDownload) -> bool {
    matches!(download.step, DownloadStep::Failed { .. })
}

/// Have storage refuse this device's access to the one file of `release_id`,
/// which fails its download: trying again can't help.
async fn refuse_reads(test: &TestManager, release_id: &str) {
    let file = release_files(test.library.manager(), release_id).await.remove(0);
    let refused = stored_path(test.library.manager(), &file.id).await;
    test.storage
        .set_faults(coven::Faults {
            read_failures: [(refused, coven::StorageFailure::Authentication)].into(),
            ..coven::Faults::none()
        })
        .await;
}

/// A second pin of a release that waits to be pinned adds no download, a
/// download says how many files and bytes its release has, and a cancel takes
/// it out.
#[tokio::test]
async fn a_release_has_one_pin_until_it_is_cancelled() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let release_id = insert_pinnable_release(&test).await;
    transfers.set_downloads_paused(true).await.unwrap();

    for _ in 0..2 {
        transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
        assert_eq!(
            downloads_now(manager).await,
            [ListedDownload {
                release_id: release_id.clone(),
                file_count: 1,
                total_size: b"track-bytes".len() as u64,
                kind: DownloadKind::Pin,
                step: DownloadStep::Queued,
            }]
        );
    }

    transfers.cancel_download(&release_id).await.unwrap();
    assert_eq!(downloads_now(manager).await, []);
}

/// A pin of a release that this device pins whole already asks for no download.
#[tokio::test]
async fn a_pin_passes_over_a_release_pinned_whole() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();

    // A genuinely pinned release: made Remote with pin, so its file lands in
    // coven's offline cache.
    connect_test_cloud(&test).await;
    let release_id = uploaded_release(manager, &temp_dir, "pinned", "Test Album", true).await;
    assert_eq!(
        storage_state_of(manager, &release_id).await,
        bae_records::ReleaseStorageState::InStorage { pinned: true },
        "the offline-cached file makes it read as pinned"
    );

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    assert!(downloads_now(manager).await.is_empty());
}

/// A pin request queues, in the order asked, each release it can, in one
/// write: the write skips a repeat and one already queued, and `enqueue_pins`
/// refuses an unknown id and queues the rest.
#[tokio::test]
async fn a_pin_request_queues_what_it_can_in_the_order_asked() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let first = insert_pinnable_release(&test).await;
    let source = TestFolder::new();
    let second = uploaded_release(manager, &source, source.path(), "Album Title", false).await;
    transfers.set_downloads_paused(true).await.unwrap();
    let unknown = "4b9f0e0e-7d3a-4f2a-9c51-1f0c2b3a4d5e".to_string();

    let refused = transfers
        .enqueue_pins(vec![second.clone(), unknown.clone(), first.clone(), second.clone()])
        .await
        .unwrap_err();

    assert!(
        matches!(&refused, bae_transfers::TransferError::ReleaseMissing { release_id, .. } if *release_id == unknown),
        "enqueue_pins refuses the unknown release: {refused}"
    );

    assert_eq!(
        downloads_now(manager)
            .await
            .into_iter()
            .map(|download| download.release_id)
            .collect::<Vec<_>>(),
        [second, first]
    );
}

/// A pin of a local release fails as it runs: storage has none of its files.
#[tokio::test]
async fn a_pin_of_a_local_release_fails() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let release = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        "local-source",
        "Test Album",
        &[("a.flac", b"aaa")],
    )
    .await;

    pin_and_wait(&manager.transfers, &release.id).await.unwrap_err();
}

/// A release stored in the cloud by a library that coven uploads for, whose one
/// track takes more parts than coven reads at once, so a download that stalls
/// partway has parts left to ask for.
async fn stored_in_parts(test: &TestManager, originals: &TestFolder) -> String {
    let manager = test.library.manager();
    let release = insert_local_release_with_files(
        &manager.records,
        originals,
        "parts",
        "Album Title",
        &[("track.flac", &track_of(8))],
    )
    .await;
    test.library.transfers().upload_release(&release.id).await.unwrap();
    wait_for_landed_upload(manager, &release.id).await;
    release.id
}

/// Drop the connection of the download of `release_id`, which stalled partway
/// through `stored`, and check that the download shows no error: it waits, the
/// queue says when coven tries it again, and once storage answers it goes on by
/// itself from the bytes it has.
async fn goes_on_after_the_connection_drops(
    test: &TestManager,
    clock: &coven::FixedClock,
    release_id: &str,
    stored: &coven::ObjectPath,
    resume: tokio::sync::oneshot::Sender<()>,
) {
    let manager = test.library.manager();
    test.storage
        .set_faults(coven::Faults {
            read_failures: [(stored.clone(), coven::StorageFailure::Network)].into(),
            ..coven::Faults::none()
        })
        .await;
    resume.send(()).unwrap();

    let mut wait = bae_transfers::queue_counts::subscribe_download_wait(&manager.store);
    let held = read_until(&mut wait, |wait| wait.is_some()).await;
    let Some(QueueWait::Transfer(TransferWait::Retrying { at_ms })) = held else {
        panic!("the queue says when coven tries the download again: {held:?}");
    };
    assert_eq!(steps_now(manager).await, [(release_id.to_string(), DownloadStep::Queued)]);

    test.storage.set_faults(coven::Faults::none()).await;
    let before = test.storage.request_trace().len();
    let at = std::time::Duration::from_millis(u64::try_from(at_ms).unwrap());
    clock.set(std::time::UNIX_EPOCH + at);
    downloads_ended(test.library.transfers(), &[release_id.to_string()]).await.unwrap();
    let starts = read_starts(&test.storage, before, stored);
    assert!(
        starts.iter().all(|start| *start > 0),
        "the download read from the start of the file again: {starts:?}"
    );
}

#[tokio::test]
async fn a_pin_whose_connection_drops_goes_on_by_itself() {
    let (test, temp_dir, clock) = library_on_a_stopped_clock().await;
    let release_id = stored_in_parts(&test, &temp_dir).await;
    let (stored, resume) = pin_until_stalled(&test, &release_id).await;
    goes_on_after_the_connection_drops(&test, &clock, &release_id, &stored, resume).await;
    assert!(all_files_kept(test.library.manager(), &release_id).await);
}

#[tokio::test]
async fn a_move_to_this_device_whose_connection_drops_goes_on_by_itself() {
    let (test, temp_dir, clock) = library_on_a_stopped_clock().await;
    let release_id = stored_in_parts(&test, &temp_dir).await;
    let transfers = test.library.transfers();
    let held = hold_partway(&test, &release_id, "track.flac").await;
    let mut watch = transfers.watch_download_transfers();
    let folder = temp_dir.create_folder("local");
    transfers.move_releases_to_this_device(vec![release_id.clone()], &folder).await.unwrap();
    let (stored, resume) = held.stalled().await;
    let partway = watch.until(|moves| {
        matches!(
            moves.get(&release_id),
            Some(bae_transfers::DownloadTransfer::MoveToThisDevice(moved)) if moved.bytes_done > 0
        )
    });
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, partway).await.unwrap().unwrap();

    goes_on_after_the_connection_drops(&test, &clock, &release_id, &stored, resume).await;
    assert_moved(test.library.manager(), &release_id, &folder, &track_of(8)).await;
}

/// The one track of `release_id` is on this device alone, in the release's
/// folder below `folder`, with the bytes `track`.
async fn assert_moved(
    manager: &LibraryManager,
    release_id: &str,
    folder: &std::path::Path,
    track: &[u8],
) {
    assert!(release_files(manager, release_id).await.iter().all(|file| !file.stored));
    let copy = folder.join(crate::test_libraries::TEST_RELEASE_FOLDER).join("track.flac");
    assert!(std::fs::read(copy).unwrap() == track, "the copy has the track's bytes");
}

/// Where each read of `stored` since request `before` started.
fn read_starts(
    storage: &coven::MemoryStorage,
    before: usize,
    stored: &coven::ObjectPath,
) -> Vec<u64> {
    let starts: Vec<u64> = storage.request_trace()[before..]
        .iter()
        .filter_map(|request| match request {
            coven::MemoryRequest::Read(path, range) if path == stored => {
                Some(range.as_ref().map_or(0, |range| range.start()))
            }
            _ => None,
        })
        .collect();
    assert!(!starts.is_empty(), "the download read the rest from storage");
    starts
}

/// A release on `device` stored in the cloud, with sync stopped after its upload.
async fn stored_before_sync_stopped(
    device: &crate::test_libraries::TestDevice,
    originals: &TestFolder,
) -> String {
    let release = insert_local_release_with_files(
        device.records(),
        originals,
        "left",
        "Album Title",
        &[("track.flac", b"track-bytes")],
    )
    .await;
    device.transfers().upload_release(&release.id).await.unwrap();
    wait_for_landed_upload(device.manager(), &release.id).await;
    device.stop_sync().await;
    release.id
}

/// Check that the download of `release_id`, asked for while sync is stopped,
/// waits for sync and doesn't fail, then quit and open the library again, and
/// wait for the download to finish.
async fn finishes_after_a_quit(device: &mut crate::test_libraries::TestDevice, release_id: &str) {
    let mut wait = bae_transfers::queue_counts::subscribe_download_wait(device.store());
    read_until(&mut wait, |wait| *wait == Some(QueueWait::Transfer(TransferWait::Paused))).await;
    let waiting = [(release_id.to_string(), DownloadStep::Queued)];
    assert_eq!(steps_now(device.manager()).await, waiting);
    drop(wait);

    device.reopen_with(crate::SCHEMA).await;

    downloads_ended(device.transfers(), &[release_id.to_string()]).await.unwrap();
}

#[test]
fn a_pin_left_at_quit_finishes_once_the_library_opens() {
    crate::test_libraries::run_first_device_test(async |device| {
        let originals = TestFolder::new();
        let release_id = stored_before_sync_stopped(device, &originals).await;
        device.transfers().enqueue_pins(vec![release_id.clone()]).await.unwrap();
        finishes_after_a_quit(device, &release_id).await;
        assert!(all_files_kept(device.manager(), &release_id).await);
    });
}

#[test]
fn a_move_to_this_device_left_at_quit_finishes_once_the_library_opens() {
    crate::test_libraries::run_first_device_test(async |device| {
        let (originals, folder) = (TestFolder::new(), TestFolder::new());
        let release_id = stored_before_sync_stopped(device, &originals).await;
        let moves = vec![release_id.clone()];
        device.transfers().move_releases_to_this_device(moves, folder.path()).await.unwrap();
        finishes_after_a_quit(device, &release_id).await;
        assert_moved(device.manager(), &release_id, folder.path(), b"track-bytes").await;
    });
}

/// A pin that storage refuses fails with the reason and stays. Retry tries
/// it again, by itself or with each one that failed, and once storage takes
/// the access it pins the release.
#[tokio::test]
async fn a_failed_pin_is_tried_again_when_asked() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let release_id = insert_pinnable_release(&test).await;
    let releases = std::slice::from_ref(&release_id);
    refuse_reads(&test, &release_id).await;

    let refused = pin_and_wait(transfers, &release_id).await.unwrap_err();
    let bae_diagnostics::UiError::Diagnostic { category, .. } = *refused;
    assert_eq!(
        category,
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::Authentication)
    );
    assert!(downloads_now(manager).await.iter().all(failed));
    transfers.retry_download(&release_id).await.unwrap();
    downloads_ended(transfers, releases).await.unwrap_err();

    test.storage.set_faults(coven::Faults::none()).await;
    transfers.retry_downloads().await.unwrap();
    downloads_ended(transfers, releases).await.unwrap();
    assert!(all_files_kept(manager, &release_id).await);
}

/// The library's downloads wait while the device has no usable network, and go
/// on when the network returns.
#[tokio::test]
async fn a_pin_waits_while_the_network_is_down() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let release_id = insert_pinnable_release(&test).await;

    test.installation.lose_network();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let mut wait = bae_transfers::queue_counts::subscribe_download_wait(&manager.store);
    read_until(&mut wait, |wait| *wait == Some(QueueWait::Transfer(TransferWait::Offline))).await;
    assert_eq!(steps_now(manager).await, [(release_id.clone(), DownloadStep::Queued)]);

    test.installation.join_network(false);
    downloads_ended(transfers, std::slice::from_ref(&release_id)).await.unwrap();
    assert!(all_files_kept(manager, &release_id).await);
}

/// A release of this library, stored in the cloud, on a device that moves files
/// only over unmetered networks and is on a metered one.
async fn stored_release_on_a_metered_network() -> (TestManager, TestFolder, String) {
    let (test, temp_dir) = setup_test_manager().await;
    let release_id = insert_pinnable_release(&test).await;
    test.library.manager().store.set_unmetered_only(true).await.unwrap();
    test.installation.set_network_metered(true);
    (test, temp_dir, release_id)
}

/// A pin waits for an unmetered network while the person moves files only on
/// those: its release reads queued, and the queue says that it waits for Wi-Fi.
#[tokio::test]
async fn a_pin_waits_for_an_unmetered_network() {
    let (test, _temp_dir, release_id) = stored_release_on_a_metered_network().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();

    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let mut wait = bae_transfers::queue_counts::subscribe_download_wait(&manager.store);
    read_until(&mut wait, |wait| *wait == Some(QueueWait::Transfer(TransferWait::Metered))).await;
    assert_eq!(steps_now(manager).await, [(release_id.clone(), DownloadStep::Queued)]);

    test.installation.set_network_metered(false);
    downloads_ended(transfers, std::slice::from_ref(&release_id)).await.unwrap();
    assert!(all_files_kept(manager, &release_id).await);
}

/// A move to this device goes on over a metered network, whatever the person
/// chose for uploads and pins.
#[tokio::test]
async fn a_move_to_this_device_goes_on_over_a_metered_network() {
    let (test, temp_dir, release_id) = stored_release_on_a_metered_network().await;
    let transfers = test.library.transfers();
    let folder = temp_dir.create_folder("local");

    transfers.move_releases_to_this_device(vec![release_id.clone()], &folder).await.unwrap();

    downloads_ended(transfers, std::slice::from_ref(&release_id)).await.unwrap();
    let files = release_files(test.library.manager(), &release_id).await;
    assert!(files.iter().all(|file| !file.stored));
}

/// Pinning a release whose download failed has coven pin it again in its
/// place, ahead of one asked for after it, with its error gone.
#[tokio::test]
async fn pinning_a_failed_download_queues_it_again_in_its_place() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let first = insert_pinnable_release(&test).await;
    let source = TestFolder::new();
    let later = uploaded_release(manager, &source, source.path(), "Album Title", false).await;
    refuse_reads(&test, &first).await;
    pin_and_wait(transfers, &first).await.unwrap_err();
    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![later.clone()]).await.unwrap();

    transfers.enqueue_pins(vec![first.clone()]).await.unwrap();

    assert_eq!(
        steps_now(manager).await,
        [(first, DownloadStep::Queued), (later, DownloadStep::Queued)]
    );
}

/// A release shows as pinning while its pin waits or runs, and as failed
/// while it failed, each in the write that changes the pin. A cancel and the
/// end of the pin show it where its files are, and a change of its album
/// changes none of it.
#[tokio::test]
async fn a_release_is_pinning_while_its_pin_waits_or_runs() {
    use crate::manager::listed_releases_tests::listed_releases;
    use bae_views::fragments::StoragePlace;
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let release_id = insert_pinnable_release(&test).await;
    let place = || async { listed_releases(manager).await.remove(0).place };
    assert_eq!(place().await, StoragePlace::InStorage);

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    assert_eq!(place().await, StoragePlace::Pinning, "waiting");
    manager
        .records
        .save_release_metadata_for_test(&release_id, |rows| {
            rows.album.title = "Album Title Renamed".to_string()
        })
        .await
        .unwrap();
    assert_eq!(place().await, StoragePlace::Pinning, "renamed");

    refuse_reads(&test, &release_id).await;
    transfers.set_downloads_paused(false).await.unwrap();
    downloads_until(transfers, |downloads| downloads.iter().all(failed)).await;
    assert_eq!(place().await, StoragePlace::Failed);

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.retry_downloads().await.unwrap();
    assert_eq!(place().await, StoragePlace::Pinning, "retried");
    transfers.cancel_download(&release_id).await.unwrap();
    assert_eq!(place().await, StoragePlace::InStorage, "cancelled");

    test.storage.set_faults(coven::Faults::none()).await;
    transfers.set_downloads_paused(false).await.unwrap();
    pin_and_wait(transfers, &release_id).await.unwrap();
    assert_eq!(place().await, StoragePlace::Pinned);
}

/// The Storage Manager lists each transfer queue while it has work waiting or
/// under way, with whether it is paused and the release it runs; downloads that
/// failed are no work.
#[tokio::test]
async fn the_storage_list_carries_the_queues_holding_work() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let pinning = insert_pinnable_release(&test).await;
    let idle = ListedQueues { uploads: None, downloads: None, outputs: None };
    assert_eq!(listed_queues(manager).await, idle);

    let uploading = insert_release_with_queued_uploads(
        &test.library,
        &temp_dir,
        "upload",
        "Album Title B",
        &[("track.flac", b"uploading")],
    )
    .await;
    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![pinning.clone()]).await.unwrap();
    // Paused, the export stays queued: running, the worker would take it.
    transfers.set_outputs_paused(true).await.unwrap();
    transfers.enqueue_export(&uploading.id, std::path::PathBuf::from("/exports")).await.unwrap();
    let held = ListedQueues {
        uploads: Some(UploadQueueRun {
            wait: Some(bae_records::TransferWait::Paused),
            paused: true,
        }),
        downloads: Some(ReleaseQueueRun {
            wait: Some(QueueWait::Transfer(TransferWait::Paused)),
            active: None,
        }),
        outputs: Some(ReleaseQueueRun {
            wait: Some(QueueWait::Transfer(TransferWait::Paused)),
            active: None,
        }),
    };
    assert_eq!(listed_queues(manager).await, held);

    let file = release_files(manager, &pinning).await.remove(0);
    let (reached, running) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel::<()>();
    test.storage.hold_next_read(stored_path(manager, &file.id).await, reached, resumed).await;
    transfers.set_downloads_paused(false).await.unwrap();
    running.await.unwrap();
    assert_eq!(
        listed_queues(manager).await.downloads,
        Some(ReleaseQueueRun { wait: None, active: Some(pinning.clone()) })
    );

    transfers.set_downloads_paused(true).await.unwrap();
    refuse_reads(&test, &pinning).await;
    drop(resume);
    transfers.set_downloads_paused(false).await.unwrap();
    downloads_until(transfers, |downloads| downloads.iter().all(failed)).await;
    assert_eq!(listed_queues(manager).await, ListedQueues { downloads: None, ..held });
}

/// The bytes of a track of `mebibytes` MiB, which coven reads from storage in
/// parts of about one each.
fn track_of(mebibytes: u32) -> Vec<u8> {
    (0..mebibytes * 1024 * 1024)
        .map(|index| (index.wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect()
}

/// What coven keeps on this device, once `accept` takes it.
async fn local_bytes_until(
    manager: &LibraryManager,
    accept: impl Fn(&coven::LocalBytes) -> bool,
) -> coven::LocalBytes {
    let mut local = manager.store.subscribe_local_bytes();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let bytes = local.next_inline().await.expect("the query stays open").unwrap();
            if accept(&bytes) {
                break bytes;
            }
        }
    })
    .await
    .expect("this device comes to keep the expected bytes")
}

/// A release stored in the cloud whose pin has stopped at two thirds of its one
/// large file, which storage sends no more of, and where storage has the file.
async fn partly_pinned(
    test: &TestManager,
    temp_dir: &TestFolder,
) -> (String, coven::ObjectPath, tokio::sync::oneshot::Sender<()>) {
    let manager = test.library.manager();
    connect_test_cloud(test).await;
    let track = track_of(3);
    let files: [(&str, &[u8]); 1] = [("track.flac", &track)];
    let release_id =
        uploaded_release_with_files(manager, temp_dir, "partly", "Partly Pinned", &files, false)
            .await;
    let (stored, resume) = pin_until_stalled(test, &release_id).await;
    (release_id, stored, resume)
}

/// A file whose next download storage stops sending after its first 2 MiB.
struct HeldFile {
    stored: coven::ObjectPath,
    stalled: tokio::sync::oneshot::Receiver<()>,
    resume: tokio::sync::oneshot::Sender<()>,
}

impl HeldFile {
    /// Wait until the download stalls: where storage has the file, and what
    /// lets storage send the rest.
    async fn stalled(self) -> (coven::ObjectPath, tokio::sync::oneshot::Sender<()>) {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, self.stalled)
            .await
            .expect("the download reached its held body")
            .unwrap();
        (self.stored, self.resume)
    }
}

/// Have storage stop sending the file `name` of `release_id` partway, with none
/// of the file kept here.
async fn hold_partway(test: &TestManager, release_id: &str, name: &str) -> HeldFile {
    let manager = test.library.manager();
    let files = release_files(manager, release_id).await;
    let file = files.iter().find(|file| file.original_filename == name).expect("the file");
    manager.evict_file_for_test(file.file).await.unwrap();
    let stored = stored_path(manager, &file.id).await;
    let (reached, stalled) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    test.storage.hold_body_at(stored.clone(), 2 * 1024 * 1024, reached, resumed).await;
    HeldFile { stored, stalled, resume }
}

/// Pin a release stored in the cloud until coven has the first 2 MiB of its
/// file `track.flac` and storage sends no more of it: where storage has the
/// file, and what lets storage send the rest.
async fn pin_until_stalled(
    test: &TestManager,
    release_id: &str,
) -> (coven::ObjectPath, tokio::sync::oneshot::Sender<()>) {
    let manager = test.library.manager();
    let held = hold_partway(test, release_id, "track.flac").await;
    manager.transfers.enqueue_pins(vec![release_id.to_string()]).await.unwrap();
    let stalled = held.stalled().await;
    local_bytes_until(manager, |local| local.pinning > 0).await;
    stalled
}

/// Cancelling a pin partway removes what it downloaded: no partial download
/// stays on this device, and none of the release's files is pinned.
#[tokio::test]
async fn cancelling_a_pin_removes_what_it_downloaded() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let (release_id, _stored, _resume) = partly_pinned(&test, &temp_dir).await;

    manager.transfers.cancel_download(&release_id).await.unwrap();

    let local = local_bytes_until(manager, |local| local.pinning == 0).await;
    let audio = local
        .namespaces
        .iter()
        .find(|bytes| bytes.namespace == bae_records::synced::RELEASE_FILES_NAMESPACE)
        .expect("the audio namespace is declared");
    assert_eq!(audio.pinned, 0);
    assert_eq!(downloads_now(manager).await, []);
    assert!(!all_files_kept(manager, &release_id).await);
}

/// Pausing keeps what a pin downloaded, and resuming fetches the rest alone.
#[tokio::test]
async fn resuming_a_paused_pin_fetches_only_the_rest() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let (release_id, stored, _resume) = partly_pinned(&test, &temp_dir).await;

    transfers.set_downloads_paused(true).await.unwrap();
    downloads_until(transfers, |downloads| downloads[0].step == DownloadStep::Queued).await;
    let kept = manager.store.local_bytes().await.unwrap().pinning;
    assert!(kept > 0, "pausing keeps the partial download");

    let before = test.storage.request_trace().len();
    transfers.set_downloads_paused(false).await.unwrap();
    downloads_ended(transfers, std::slice::from_ref(&release_id)).await.unwrap();
    assert!(all_files_kept(manager, &release_id).await);
    let starts = read_starts(&test.storage, before, &stored);
    assert!(
        starts.iter().all(|start| *start > 0),
        "the resumed pin read from the start of the file again: {starts:?}"
    );
    assert_eq!(manager.store.local_bytes().await.unwrap().pinning, 0);
}

/// A pin that runs of a release of two files: coven has the first whole, and
/// storage sends no more of the second.
struct PinWithOneFileWhole {
    release_id: String,
    /// The id of each of the release's files.
    first: String,
    second: String,
    /// The size of the first file, which is larger than what coven has of the
    /// second.
    whole: u64,
    _resume: tokio::sync::oneshot::Sender<()>,
}

async fn pin_with_one_file_whole(test: &TestManager, temp_dir: &TestFolder) -> PinWithOneFileWhole {
    let manager = test.library.manager();
    connect_test_cloud(test).await;
    let (whole, partway) = (track_of(3), track_of(4));
    let release_id = uploaded_release_with_files(
        manager,
        temp_dir,
        "two-files",
        "Album Title",
        &[("first.flac", &whole), ("track.flac", &partway)],
        false,
    )
    .await;
    let files = release_files(manager, &release_id).await;
    let named = |name| files.iter().find(|file| file.original_filename == name).unwrap().clone();
    let (first, second) = (named("first.flac"), named("track.flac"));
    manager.evict_file_for_test(first.file).await.unwrap();
    let mut moving = manager.store.subscribe_download_file_transfers();
    let (_stored, resume) = pin_until_stalled(test, &release_id).await;
    let landed = async {
        loop {
            let changes = moving.next().await.expect("the store is open");
            if changes.iter().any(|change| {
                matches!(
                    change,
                    coven::TransferChange::Removed { file, end: coven::TransferEnd::Finished }
                        if *file == first.file
                )
            }) {
                break;
            }
        }
    };
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, landed).await.unwrap();
    PinWithOneFileWhole {
        release_id,
        first: first.id,
        second: second.id,
        whole: whole.len() as u64,
        _resume: resume,
    }
}

/// A file of a pin that coven has whole is done while the rest of the release
/// downloads, before the write that pins them together.
#[tokio::test]
async fn a_pins_whole_file_is_done_while_the_rest_downloads() {
    use bae_transfers::file_downloads::FileDownloadStage::{Done, Downloading};
    let (test, temp_dir) = setup_test_manager().await;
    let pin = pin_with_one_file_whole(&test, &temp_dir).await;

    let store = &test.library.manager().store;
    let mut files = bae_transfers::file_downloads::subscribe_file_downloads(store, &pin.release_id);
    let shown = read_until(&mut files, |_| true).await;

    assert_eq!(
        [&pin.first, &pin.second].map(|file| shown[file]),
        [(DownloadKind::Pin, Done), (DownloadKind::Pin, Downloading)]
    );
}

/// A file that coven has downloaded whole counts in the release's progress from
/// the first the app hears after a pause, before coven reaches the file again.
#[tokio::test]
async fn a_resumed_pin_counts_the_files_it_has_whole() {
    let (test, temp_dir) = setup_test_manager().await;
    let transfers = test.library.transfers();
    let PinWithOneFileWhole { release_id, whole, .. } =
        &pin_with_one_file_whole(&test, &temp_dir).await;
    transfers.set_downloads_paused(true).await.unwrap();
    downloads_until(transfers, |downloads| downloads[0].step == DownloadStep::Queued).await;
    let held = hold_partway(&test, release_id, "track.flac").await;
    let mut watch = transfers.watch_download_transfers();
    watch.until(|pins| pins.is_empty()).await.unwrap();

    transfers.set_downloads_paused(false).await.unwrap();
    let resumed = tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        watch.until(|pins| !pins.is_empty()),
    );
    let Some(bae_transfers::DownloadTransfer::Pin(pin)) =
        resumed.await.unwrap().unwrap().remove(release_id)
    else {
        panic!("the pin goes on");
    };
    assert!(pin.bytes_done >= *whole, "{pin:?}");
    drop(held);
}
