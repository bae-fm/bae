//! What the Storage Manager inspector shows of each file while a release pins,
//! and counts while it moves to this device.

use crate::test_live_reads::{inspecting, inspector_until as shown_until};
use bae_app_base::test_libraries::{
    all_files_kept, connect_storage, insert_local_release_with_files, storage_library, TestLibrary,
};
use bae_bridge_shared::live_reads::LiveDetail;
use bae_bridge_transfers::{
    BridgeDownloadKind, BridgeFileDownload, BridgeStorageInspector, BridgeStorageInspectorRequest,
    BridgeStorageInspectorTransfer,
};
use bae_transfers::tables::worker_moves;
use bae_transfers::DownloadRequest;
use bae_util::test_files::TestFolder;

/// A library with one release, its one file uploaded and not pinned.
async fn library_with_uploaded_release() -> (TestLibrary, String, TestFolder) {
    let folder = TestFolder::new();
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    let release = insert_local_release_with_files(
        library.records(),
        &folder,
        "cloud",
        "Album Title B",
        &[("track.flac", b"track-bytes")],
    )
    .await;
    library.transfers().upload_release(&release.id).await.unwrap();
    assert_eq!(library.transfers().drain_uploads_expecting_work().await.unwrap(), 1);
    (library, release.id, folder)
}

/// The inspector of `release_id`, read live.
fn inspector_of(
    library: &TestLibrary,
    release_id: &str,
) -> LiveDetail<BridgeStorageInspector, BridgeStorageInspectorRequest> {
    let inspector = bae_bridge_transfers::live_reads::subscribe_storage_inspector(
        library.manager(),
        library.store(),
    );
    inspector.set(Some(inspecting(release_id))).unwrap();
    inspector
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
    let (library, release_id, _folder) = library_with_uploaded_release().await;
    let inspector = inspector_of(&library, &release_id);
    let transfers = library.transfers();

    // The release as it stands before any pin: unpinned, out of the queue.
    shown_until(&inspector, |value| value.files.iter().all(|file| file.download.is_none())).await;
    for round in 0..20 {
        transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
        // The read sends only what changes, so every value after the pin is
        // queued holds the rule; a download can finish before a value shows
        // the release in the queue, so none has to.
        let value = shown_until(&inspector, |value| value.transfers.is_empty()).await;
        assert!(
            all_files_kept(library.manager(), &release_id).await,
            "round {round}: out of the download queue with a file not kept: {value:?}"
        );

        // Out of the queue the inspector shows no pin whether this device
        // keeps the files or not, so the unpin changes nothing it sends.
        transfers.unpin_releases(std::slice::from_ref(&release_id)).await.unwrap();
    }
}

/// A release's file says whether this device keeps it whole, and while the
/// release waits in the download queue the inspector shows each file's pin
/// and counts them; once the download has kept every file it leaves the
/// queue, and the inspector shows no pin but each file kept.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_inspector_shows_each_files_pin_while_the_release_pins() {
    let (library, release_id, _folder) = library_with_uploaded_release().await;
    let transfers = library.transfers();

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let inspector = inspector_of(&library, &release_id);
    let pinning = shown_until(&inspector, |value| !value.transfers.is_empty()).await;
    let waiting = BridgeFileDownload::Waiting { kind: BridgeDownloadKind::Pin };
    assert!(pinning.files.iter().all(|file| file.download.as_ref() == Some(&waiting)));
    let [BridgeStorageInspectorTransfer::Download { summary: Some(summary), .. }] =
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

    transfers.set_downloads_paused(false).await.unwrap();
    let pinned = shown_until(&inspector, |value| value.transfers.is_empty()).await;
    assert!(pinned.files.iter().all(|file| file.download.is_none()));
    assert!(
        all_files_kept(library.manager(), &release_id).await,
        "the finished pin kept every file"
    );
}

/// While a release waits to move to this device, the inspector counts its
/// files waiting to move.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_inspector_counts_the_files_a_move_to_this_device_waits_on() {
    let (library, release_id, folder) = library_with_uploaded_release().await;
    let transfers = library.transfers();

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.move_releases_to_this_device(vec![release_id.clone()], folder.path()).await.unwrap();
    let inspector = inspector_of(&library, &release_id);
    let moving = shown_until(&inspector, |value| !value.transfers.is_empty()).await;

    let [BridgeStorageInspectorTransfer::Download { summary: Some(summary), .. }] =
        moving.transfers.as_slice()
    else {
        panic!("the moving release's download counts its files: {:?}", moving.transfers);
    };
    assert_eq!(
        summary
            .iter()
            .map(|count| (count.label.key.as_str(), count.label.count))
            .collect::<Vec<_>>(),
        vec![("core.queue.queued_to_move_to_this_device", 1)],
    );
}

/// After a pin's download fails, the inspector shows no file's pin and no
/// count, and still lists the download with its error so that the person can
/// retry it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_pin_shows_no_file_pins() {
    let (library, release_id, _folder) = library_with_uploaded_release().await;
    let transfers = library.transfers();

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let inspector = inspector_of(&library, &release_id);
    shown_until(&inspector, |value| value.files.iter().all(|file| file.download.is_some())).await;

    let failing = release_id.clone();
    let failure = bae_diagnostics::UiError::diagnostic(
        bae_diagnostics::UiErrorCategory::Internal,
        "the network connection was lost",
    );
    assert!(library
        .store()
        .call(move |sql| worker_moves::fail_on::<DownloadRequest>(sql, &failing, &failure))
        .await
        .unwrap());
    let failed =
        shown_until(&inspector, |value| value.files.iter().all(|file| file.download.is_none()))
            .await;
    assert!(matches!(
        failed.transfers.as_slice(),
        [BridgeStorageInspectorTransfer::Download { summary: None, .. }]
    ));
}
