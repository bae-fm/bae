//! What the storage inspector shows of each file while a release pins.

use super::downloads_tests::fail_download;
use crate::manager::tests::*;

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
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;
    let mut rows = bae_views::LibraryViews::new(manager.store.clone())
        .subscribe_storage_inspector(Some(cloud.clone()));

    // The release as it stands before any pin: unpinned, out of the queue.
    rows_until(&mut rows, |value| value.files.iter().all(|file| file.download.is_none())).await;
    for round in 0..20 {
        transfers.enqueue_pins(vec![cloud.clone()]).await.unwrap();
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
        transfers.unpin_releases(std::slice::from_ref(&cloud)).await.unwrap();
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
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![cloud.clone()]).await.unwrap();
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

    transfers.set_downloads_paused(false).await.unwrap();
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
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let cloud = uploaded_release(manager, &temp_dir, "cloud", "Album Title B", false).await;

    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![cloud.clone()]).await.unwrap();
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
