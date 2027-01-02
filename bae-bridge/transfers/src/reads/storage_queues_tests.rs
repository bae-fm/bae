//! The Storage Manager's transfer queue reads: each queue gives a value while
//! it holds work, with what holds it back and the release a serial queue runs.

use super::{subscribe_download_queue, subscribe_output_queue, subscribe_upload_queue};
use crate::types::{BridgeQueueWait, BridgeTransferWait};
use bae_app_base::test_libraries::{
    connect_storage, insert_local_release_with_files, insert_release_with_queued_uploads,
    storage_library,
};
use bae_util::test_files::TestFolder;

/// Each queue's value is none while it holds nothing, and while it holds work
/// names what holds it back and the release it runs.
#[tokio::test]
async fn each_queue_gives_a_value_only_while_it_holds_work() {
    let folder = TestFolder::new();
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    let store = library.store();
    let transfers = library.transfers();

    assert_eq!(subscribe_upload_queue(store).next_inline().await.unwrap().unwrap(), None);
    assert_eq!(subscribe_download_queue(store).next_inline().await.unwrap().unwrap(), None);
    assert_eq!(subscribe_output_queue(store).next_inline().await.unwrap().unwrap(), None);

    // A release in the cloud for the pin queue to hold, then the queues paused.
    let pinned = insert_local_release_with_files(
        library.records(),
        &folder,
        "pinned",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    transfers.upload_release(&pinned.id).await.unwrap();
    transfers.drain_uploads_expecting_work().await.unwrap();
    library.store().set_uploads_paused(true).await.unwrap();
    transfers.set_downloads_paused(true).await.unwrap();
    transfers.set_outputs_paused(true).await.unwrap();
    let uploading = insert_release_with_queued_uploads(
        &library,
        &folder,
        "uploading",
        "Album Title B",
        &[("b.flac", &vec![b'b'; 1000])],
    )
    .await;
    transfers.enqueue_pins(vec![pinned.id.clone()]).await.unwrap();
    transfers.enqueue_export(&uploading.id, std::path::PathBuf::from("/exports")).await.unwrap();

    let uploads = subscribe_upload_queue(store).next_inline().await.unwrap().unwrap().unwrap();
    assert_eq!(uploads.wait, Some(BridgeTransferWait::Paused));
    assert!(uploads.paused, "the person paused the upload queue");
    let downloads = subscribe_download_queue(store).next_inline().await.unwrap().unwrap().unwrap();
    assert_eq!(
        downloads.wait,
        Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused })
    );
    assert!(downloads.paused);
    assert_eq!(downloads.active, None, "a paused queue runs no release");
    let outputs = subscribe_output_queue(store).next_inline().await.unwrap().unwrap().unwrap();
    assert_eq!(outputs.wait, Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }));
    assert!(outputs.paused);
    assert_eq!(outputs.active, None);
}

/// An upload queue that only stopped sync holds reads as waiting paused, and
/// not as paused by the person.
#[tokio::test]
async fn a_stopped_sync_holds_the_upload_queue_the_person_did_not_pause() {
    let folder = TestFolder::new();
    let (library, storage) = storage_library(
        folder.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    connect_storage(library.manager(), library.store(), &storage).await;
    insert_release_with_queued_uploads(
        &library,
        &folder,
        "held",
        "Album Title",
        &[("a.flac", &vec![b'a'; 1000])],
    )
    .await;
    library.manager().stop_sync().await.unwrap();
    library.store().set_uploads_paused(false).await.unwrap();

    let uploads =
        subscribe_upload_queue(library.store()).next_inline().await.unwrap().unwrap().unwrap();
    assert_eq!(uploads.wait, Some(BridgeTransferWait::Paused));
    assert!(!uploads.paused, "the person did not pause the upload queue");
}
