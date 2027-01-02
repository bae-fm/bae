//! The Activity panel's Pinning and Moving to This Mac lines as coven
//! downloads releases: each line counts the releases of its own batch, done of
//! all that the library asked for since its kind last had none to download.

use super::*;
use crate::manager::tests::*;
use crate::test_libraries::{downloads_ended, downloads_until};
use bae_transfers::{DownloadStep, DownloadTransfer, DownloadTransferProgress};
use bae_util::test_files::TestFolder;
use coven::DownloadKind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn batch(done: u32, total: u32) -> (u32, u32) {
    (done, total)
}

/// The batch of the download line of `kind` now, as `(done, total)`; `None`
/// while it holds no release, and the line doesn't show.
async fn batch_now(manager: &LibraryManager, kind: DownloadKind) -> Option<(u32, u32)> {
    let (done, total) =
        manager.store.read(move |sql| bae_views::download_batch_on(&sql, kind)).await.unwrap();
    (total > 0).then_some((done, total))
}

/// The Pinning line's batch now.
async fn pins_now(manager: &LibraryManager) -> Option<(u32, u32)> {
    batch_now(manager, DownloadKind::Pin).await
}

/// `count` releases stored in the cloud, none of their files kept here, each
/// with bytes of its own.
///
/// A test with this many releases takes about 0.5 s for the manager and the
/// cloud connection, and about 0.15 s for each release: its rows, its upload
/// and its eviction. The counts under test are of releases that were really
/// pinned, so a test needs as many releases as it counts.
async fn pinnable_releases(test: &TestManager, count: usize) -> Vec<String> {
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud(test).await;
    let originals = TestFolder::new();
    // Every release is queued before one drain uploads them all.
    let mut releases = Vec::with_capacity(count);
    for index in 0..count {
        let bytes = format!("release-{index}-bytes").into_bytes();
        let release = insert_local_release_with_files(
            &manager.records,
            &originals,
            format!("pin-source-{index}"),
            &format!("Album Title {index}"),
            &[("track.flac", &bytes)],
        )
        .await;
        transfers.upload_release(&release.id).await.unwrap();
        releases.push(release.id);
    }
    let uploaded = transfers.drain_uploads_expecting_work().await.unwrap();
    assert_eq!(uploaded, count, "each release file uploaded");
    for release in &releases {
        for file in release_files(manager, release).await {
            manager.evict_file_for_test(file.file).await.unwrap();
        }
    }
    releases
}

/// Ask for `releases` to be pinned while the library's downloads are paused.
async fn queue_pins(manager: &LibraryManager, releases: &[String]) {
    manager.transfers.set_downloads_paused(true).await.unwrap();
    manager.transfers.enqueue_pins(releases.to_vec()).await.unwrap();
}

/// Let the library's downloads run until coven reads the one file of `release`
/// from storage, which holds the read back until the returned sender sends.
async fn run_until_reading(test: &TestManager, release: &str) -> tokio::sync::oneshot::Sender<()> {
    let manager = test.library.manager();
    let file = release_files(manager, release).await.remove(0);
    let (reached, reading) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    test.storage.hold_next_read(stored_path(manager, &file.id).await, reached, resumed).await;
    manager.transfers.set_downloads_paused(false).await.unwrap();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, reading)
        .await
        .expect("coven reads the release's file")
        .unwrap();
    resume
}

/// The Pinning line counts the releases its batch has held, a release done
/// once it is pinned whole: one of three pinned, one more asked for, the
/// batch's last release pinned ending the line, and the next pin starting a new
/// batch from zero.
#[tokio::test]
async fn a_line_counts_the_releases_done_since_its_queue_was_last_empty() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 4).await;

    queue_pins(manager, &releases[0..2]).await;
    assert_eq!(pins_now(manager).await, Some(batch(0, 2)));
    let resume = run_until_reading(&test, &releases[1]).await;
    assert_eq!(pins_now(manager).await, Some(batch(1, 2)));
    transfers.enqueue_pins(vec![releases[2].clone()]).await.unwrap();
    assert_eq!(pins_now(manager).await, Some(batch(1, 3)), "the batch only grows");

    resume.send(()).unwrap();
    downloads_ended(transfers, &releases).await.unwrap();
    assert_eq!(pins_now(manager).await, None, "every release of the batch is done");

    queue_pins(manager, &releases[3..4]).await;
    assert_eq!(pins_now(manager).await, Some(batch(0, 1)), "a new batch starts from zero");
}

/// A pin cancelled before it finished stays in its batch's count and never
/// counts done, while the batch lasts.
#[tokio::test]
async fn a_cancelled_pin_stays_in_the_count_and_never_counts_done() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 2).await;

    queue_pins(manager, &releases).await;
    transfers.cancel_download(&releases[0]).await.unwrap();
    assert_eq!(pins_now(manager).await, Some(batch(0, 2)));
    transfers.cancel_download(&releases[1]).await.unwrap();
    assert_eq!(pins_now(manager).await, None, "no pin waits: the batch is over");
}

/// Pins and moves to this device wait in one queue, but each line counts its own
/// batch: a move done counts on the moves' line alone, and a pin asked for again
/// as a move joins the moves' batch and stays in the pins' batch that it left.
#[cfg(desktop)]
#[tokio::test]
async fn pins_and_moves_to_this_device_are_counted_apart() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 4).await;

    transfers.set_downloads_paused(true).await.unwrap();
    // The test's releases have one folder name, so each goes into a folder of
    // its own.
    let move_to = async |release: &String, folder: &str| {
        let folder = temp_dir.create_folder(folder);
        transfers.move_releases_to_this_device(vec![release.clone()], &folder).await.unwrap();
    };
    move_to(&releases[0], "first").await;
    move_to(&releases[1], "second").await;
    queue_pins(manager, &releases[2..4]).await;
    let both = async || (pins_now(manager).await, batch_now(manager, DownloadKind::Move).await);
    assert_eq!(both().await, (Some(batch(0, 2)), Some(batch(0, 2))));

    let _resume = run_until_reading(&test, &releases[1]).await;
    assert_eq!(
        both().await,
        (Some(batch(0, 2)), Some(batch(1, 2))),
        "the move done counts on its own line"
    );

    transfers.set_downloads_paused(true).await.unwrap();
    downloads_until(transfers, |downloads| {
        downloads.iter().all(|download| download.step == DownloadStep::Queued)
    })
    .await;
    move_to(&releases[2], "third").await;
    assert_eq!(
        both().await,
        (Some(batch(0, 2)), Some(batch(1, 3))),
        "the pin asked for again as a move is in both batches"
    );

    transfers.cancel_download(&releases[3]).await.unwrap();
    assert_eq!(pins_now(manager).await, None, "no pin waits");
}

/// The release's whole size, as its storage row holds it.
async fn release_size(manager: &LibraryManager, release: &str) -> u64 {
    manager
        .store
        .read_row(crate::manager::StoredSizeAndMoveParams { release: release.into() })
        .await
        .unwrap()
        .total_size
}

/// The Pinning line's bar is the share of its batch's bytes pinned: none
/// while its releases wait, then the first release's share of the batch once
/// bae pins it.
#[tokio::test]
async fn the_pin_bar_fills_with_each_release_pinned() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let releases = pinnable_releases(&test, 2).await;
    let first = release_size(manager, &releases[0]).await as f64;
    let total = first + release_size(manager, &releases[1]).await as f64;
    let mut bars = manager.watch_download_bar(DownloadKind::Pin);

    queue_pins(manager, &releases).await;
    pin_bar_until(&mut bars, |bar| bar == 0.0).await;
    let _resume = run_until_reading(&test, &releases[1]).await;
    // The second release's own bytes count too, once coven has some of them.
    pin_bar_until(&mut bars, |bar| (first / total..1.0).contains(&bar)).await;
}

/// While a pin downloads, the Pinning line's bar rows list its release with
/// its size's share of the batch, and the other download line lists none.
#[tokio::test]
async fn the_pin_bar_rows_list_the_release_downloading() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let releases = pinnable_releases(&test, 2).await;
    let first = release_size(manager, &releases[0]).await as f64;
    let total = first + release_size(manager, &releases[1]).await as f64;

    queue_pins(manager, &releases).await;
    let _resume = run_until_reading(&test, &releases[0]).await;
    let pins = manager
        .store
        .read(|sql| bae_views::download_bar_on(&sql, DownloadKind::Pin))
        .await
        .unwrap();
    assert_eq!(
        pins.moving,
        [bae_views::MovingShare { key: releases[0].clone(), share: first / total }]
    );
    let moves = manager
        .store
        .read(|sql| bae_views::download_bar_on(&sql, DownloadKind::Move))
        .await
        .unwrap();
    assert_eq!(moves.moving, []);
}

/// A download line whose read failed answers no bar when its progress moves,
/// and answers a bar from the new rows once it is read again.
#[tokio::test]
async fn a_bar_whose_read_failed_waits_for_the_line_to_be_read_again() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = insert_pinnable_release(&test).await;
    let releases = std::slice::from_ref(&release);
    let fails = Arc::new(AtomicBool::new(false));
    let failing = Arc::clone(&fails);
    let rows =
        bae_views::subscribe_download_bar(&manager.store, DownloadKind::Pin).process(move |rows| {
            if failing.load(Ordering::SeqCst) {
                return Err(bae_store::DbError::Io(std::io::Error::other("the read failed")));
            }
            Ok(rows)
        });
    let transfers = bae_transfers::ReleaseTransfers::new();
    let mut bars = crate::DownloadBarWatch::of(
        DownloadKind::Pin,
        manager.store.results(rows),
        transfers.watch(),
    );
    pin_bar_until(&mut bars, |bar| bar == 0.0).await;

    fails.store(true, Ordering::SeqCst);
    queue_pins(manager, releases).await;
    let failed = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, bars.next_counted())
        .await
        .expect("the failed read is told")
        .expect("the watch stays open");
    assert!(failed.value.is_err());

    let half = DownloadTransferProgress::new(1, 2);
    transfers.set(&release, DownloadTransfer::Pin(half));
    tokio::select! {
        biased;
        told = bars.next_counted() => {
            panic!("a bar with no rows: {:?}", told.map(|told| told.value))
        }
        () = std::future::ready(()) => {}
    }

    fails.store(false, Ordering::SeqCst);
    let _resume = run_until_reading(&test, &release).await;
    pin_bar_until(&mut bars, |bar| bar == 0.5).await;
}

/// Watch the Pinning line's bar until it is a share that `accept` takes.
async fn pin_bar_until(bars: &mut crate::DownloadBarWatch, accept: impl Fn(f64) -> bool) {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let told = bars.next_counted().await.expect("the watch stays open").value.unwrap();
            if accept(told) {
                return;
            }
        }
    })
    .await
    .expect("the Pinning line's bar reaches the share it waits for");
}
