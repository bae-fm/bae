//! How the downloads list shows and counts a pin that waits for an original on
//! the computer that keeps the library.

use super::*;
use crate::types::BridgeDownloadState;
use bae_app_base::test_libraries::kept_computer::{KeepingComputer, NewDevice};
use bae_app_base::test_libraries::{insert_local_release_with_files, on_app_runtime};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// Wait until the list has one entry, whose state `wanted` accepts.
async fn until_the_pin_is(store: &Store, wanted: impl Fn(&BridgeDownloadState) -> bool) {
    let mut list = subscribe_download_window(store, ListWindow::top(10));
    let reached = async {
        loop {
            let read = list.next_inline().await.expect("the query stays open").result.unwrap();
            if matches!(read.rows.as_slice(), [(row, _key)] if wanted(&row.state)) {
                break;
            }
        }
    };
    tokio::time::timeout(HANG_GUARD, reached).await.expect("the pin reaches the state");
}

/// The Pinning screen's summary of the list.
async fn summary(store: &Store) -> Vec<(String, u64)> {
    let counts = subscribe_download_counts(store).next_inline().await.expect("open").unwrap();
    counts.pin_summary.into_iter().map(|part| (part.key, part.count)).collect()
}

/// The pin counts as waiting while the library has its release. Once the
/// release is gone no file has a name to show, so its row reads Queued and the
/// summary counts it as queued. coven's next try finds no such file, and the pin
/// fails.
#[test]
fn a_pin_waiting_for_an_original_counts_as_its_row_reads() {
    on_app_runtime(async {
        let computer = KeepingComputer::before_setup(
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        )
        .await;
        let music = TestFolder::new();
        let release = insert_local_release_with_files(
            computer.device.library.records(),
            &music,
            "album",
            "Album Title",
            &[("track.flac", b"audio")],
        )
        .await;
        computer.keep().await;
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        music.remove("album/track.flac");

        let store = laptop.library.store();
        let transfers = laptop.library.transfers();
        transfers.enqueue_pins(vec![release.id.clone()]).await.unwrap();
        let waiting = |state: &_| matches!(state, BridgeDownloadState::Waiting { .. });
        until_the_pin_is(store, waiting).await;
        // Asking for a pin reports that the computer may answer, and that can
        // end the wait for a second try. While downloads are paused coven
        // tries nothing, so the delete meets a pin that waits.
        transfers.set_downloads_paused(true).await.unwrap();
        tokio::time::timeout(HANG_GUARD, store.parked()).await.expect("no try runs");
        until_the_pin_is(store, waiting).await;
        assert_eq!(summary(store).await, [("core.queue.waiting_to_pin".to_string(), 1)]);

        assert!(laptop.library.manager().delete_release(&release.id).await.unwrap());

        until_the_pin_is(store, |state| *state == BridgeDownloadState::Queued).await;
        assert_eq!(summary(store).await, [("core.queue.queued_to_pin".to_string(), 1)]);

        transfers.set_downloads_paused(false).await.unwrap();
        transfers.retry_download(&release.id).await.unwrap();
        until_the_pin_is(store, |state| matches!(state, BridgeDownloadState::Failed { .. })).await;
        laptop.close().await;
        computer.close().await;
    });
}
