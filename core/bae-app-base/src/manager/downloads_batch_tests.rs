//! The Activity panel's Pinning and Moving to This Mac lines as the download
//! queue's pins and moves-to-this-device run: each line counts the releases of its own
//! batch, done of all it has held since its kind last had none waiting.

use super::*;
use crate::manager::tests::*;
use bae_transfers::{DownloadKind, DownloadTransfer, DownloadTransferProgress};
use bae_util::test_files::TestFolder;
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

/// Queue `releases` to pin with the queue paused, so the worker leaves them
/// to the test.
async fn queue_pins(manager: &LibraryManager, releases: &[String]) {
    manager.transfers.set_downloads_paused(true).await.unwrap();
    manager.transfers.enqueue_pins(releases.to_vec()).await.unwrap();
}

/// Pin `release` as the download worker does: its entry started, and ended
/// in the write that pins every file. The queue is paused again after, as
/// the test found it.
async fn pin(manager: &LibraryManager, release: &str) {
    let entry = manager.transfers.started_pin_entry_for_test(release).await;
    manager.transfers.pin_release_files_for_test(release, entry, |_| {}).await.unwrap();
    manager.transfers.set_downloads_paused(true).await.unwrap();
}

/// The Pinning line counts the releases its batch has held, a release done
/// once it is pinned whole and out of the queue: one of three pinned, one
/// more queued, the batch's last release pinned ending the line, and the
/// next pin starting a new batch from zero.
#[tokio::test]
async fn a_line_counts_the_releases_done_since_its_queue_was_last_empty() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let releases = pinnable_releases(&test, 5).await;

    queue_pins(manager, &releases[0..3]).await;
    assert_eq!(pins_now(manager).await, Some(batch(0, 3)));
    pin(manager, &releases[0]).await;
    assert_eq!(pins_now(manager).await, Some(batch(1, 3)));
    queue_pins(manager, &releases[3..4]).await;
    assert_eq!(pins_now(manager).await, Some(batch(1, 4)), "the batch only grows");

    for release in &releases[1..3] {
        pin(manager, release).await;
    }
    assert_eq!(pins_now(manager).await, Some(batch(3, 4)));
    pin(manager, &releases[3]).await;
    assert_eq!(pins_now(manager).await, None, "every release of the batch is done");

    queue_pins(manager, &releases[4..5]).await;
    assert_eq!(pins_now(manager).await, Some(batch(0, 1)), "a new batch starts from zero");
}

/// A pin cancelled before it finished stays in its batch's count and never
/// counts done, while the batch lasts.
#[tokio::test]
async fn a_cancelled_pin_stays_in_the_count_and_never_counts_done() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 3).await;

    queue_pins(manager, &releases).await;
    transfers.cancel_download(&releases[0]).await.unwrap();
    assert_eq!(pins_now(manager).await, Some(batch(0, 3)));
    pin(manager, &releases[1]).await;
    assert_eq!(pins_now(manager).await, Some(batch(1, 3)));
    transfers.cancel_download(&releases[2]).await.unwrap();
    assert_eq!(pins_now(manager).await, None, "no pin waits: the batch is over");
}

/// Pins and moves-to-this-device share the download queue but each line counts its
/// own batch: a move-to-this-device done counts only on its own line, and a failed pin
/// queued again as a move-to-this-device joins the move-to-this-device batch and stays in the
/// pin batch it left.
#[cfg(desktop)]
#[tokio::test]
async fn pins_and_moves_to_this_device_are_counted_apart() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 4).await;
    let folder = temp_dir.create_folder("local");

    queue_pins(manager, &[releases[0].clone(), releases[1].clone()]).await;
    transfers
        .move_releases_to_this_device(vec![releases[2].clone(), releases[3].clone()], &folder)
        .await
        .unwrap();
    let both = async || {
        (pins_now(manager).await, batch_now(manager, DownloadKind::MoveToThisDevice).await)
    };
    assert_eq!(both().await, (Some(batch(0, 2)), Some(batch(0, 2))));

    // The move-to-this-device of the third release, as the worker runs it: its files
    // switched to this device in the write that ends its entry. Starting it
    // resumes the queue, so the worker must have read the paused one first.
    transfers.settle_download_worker_for_test().await;
    let moved_to_this_device = releases[2].clone();
    let activated = manager
        .store
        .call(move |sql| {
            bae_transfers::tables::worker_moves::activate_on::<bae_transfers::DownloadRequest>(
                sql,
                &moved_to_this_device,
            )
        })
        .await
        .unwrap();
    assert!(activated);
    let files = release_files(manager, &releases[2]).await;
    let paths = files
        .iter()
        .map(|file| {
            let path = bae_records::stored_name::copy_path(
                crate::test_libraries::TEST_RELEASE_FOLDER,
                &file.original_filename,
            );
            (file.file, path)
        })
        .collect();
    let (_stop, stopped) = tokio::sync::watch::channel(false);
    let prepared =
        manager.store.prepare_device_only(&folder, paths, &stopped, |_| {}).await.unwrap();
    let entry = bae_transfers::tables::worker_moves::active_entry::<bae_transfers::DownloadRequest>(
        &releases[2],
    );
    manager
        .store
        .call(move |sql| {
            sql.make_device_only(prepared)?;
            entry.finish_on(sql)
        })
        .await
        .unwrap();
    transfers.set_downloads_paused(true).await.unwrap();
    assert_eq!(
        both().await,
        (Some(batch(0, 2)), Some(batch(1, 2))),
        "the move-to-this-device done counts on its own line"
    );

    let failed = releases[0].clone();
    manager
        .store
        .call(move |sql| {
            bae_transfers::tables::worker_moves::fail_on::<bae_transfers::DownloadRequest>(
                sql,
                &failed,
                &bae_diagnostics::UiError::diagnostic(
                    bae_diagnostics::UiErrorCategory::Internal,
                    "the network connection was lost",
                ),
            )
        })
        .await
        .unwrap();
    transfers.move_releases_to_this_device(vec![releases[0].clone()], &folder).await.unwrap();
    assert_eq!(
        both().await,
        (Some(batch(0, 2)), Some(batch(1, 3))),
        "the failed pin, queued again to move to this device, is in both batches"
    );

    transfers.cancel_download(&releases[1]).await.unwrap();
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
    pin_bar_until(&mut bars, 0.0).await;
    pin(manager, &releases[0]).await;
    pin_bar_until(&mut bars, first / total).await;
}

/// While a pin downloads, the Pinning line's bar rows list its release with
/// its size's share of the batch, and the other download line lists none.
#[tokio::test]
async fn the_pin_bar_rows_list_the_release_downloading() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let releases = pinnable_releases(&test, 2).await;
    let first = release_size(manager, &releases[0]).await as f64;
    let total = first + release_size(manager, &releases[1]).await as f64;

    queue_pins(manager, &releases).await;
    let _entry = transfers.started_pin_entry_for_test(&releases[0]).await;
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
        .read(|sql| bae_views::download_bar_on(&sql, DownloadKind::MoveToThisDevice))
        .await
        .unwrap();
    assert_eq!(moves.moving, []);
}

/// A download line whose read failed answers no bar when its progress moves,
/// and answers a bar from the new rows once it is read again.
#[tokio::test]
async fn a_bar_whose_read_failed_waits_for_the_line_to_be_read_again() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        "pin-source",
        "Album Title",
        &[("track.flac", b"release-bytes")],
    )
    .await
    .id;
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
    pin_bar_until(&mut bars, 0.0).await;

    fails.store(true, Ordering::SeqCst);
    queue_pins(manager, releases).await;
    let failed = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, bars.next_counted())
        .await
        .expect("the failed read is told")
        .expect("the watch stays open");
    assert!(failed.value.is_err());

    let half = DownloadTransferProgress::new(&release, 1, 2).unwrap();
    transfers.set(&release, DownloadTransfer::Pin(half));
    tokio::select! {
        biased;
        told = bars.next_counted() => {
            panic!("a bar with no rows: {:?}", told.map(|told| told.value))
        }
        () = std::future::ready(()) => {}
    }

    fails.store(false, Ordering::SeqCst);
    let _entry = test.library.transfers().started_pin_entry_for_test(&release).await;
    pin_bar_until(&mut bars, 0.5).await;
}

/// Watch the Pinning line's bar until it is `want`.
async fn pin_bar_until(bars: &mut crate::DownloadBarWatch, want: f64) {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let told = bars.next_counted().await.expect("the watch stays open").value.unwrap();
            if told == want {
                return;
            }
        }
    })
    .await
    .expect("the Pinning line's bar reaches the share it waits for");
}
