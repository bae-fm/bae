//! What a pin's progress counts: each file kept or fetched whole, the share
//! of each download in flight as coven's download watch tells it, and never
//! a file whose download failed.

use super::*;
use crate::manager::tests::*;
use std::collections::BTreeMap;

fn file(n: u128) -> coven::FileId {
    coven::FileId(uuid::Uuid::from_u128(n))
}

/// Whether each named file is kept, as a read of the release's files says.
fn kept(files: &[(&str, bool)]) -> BTreeMap<String, bool> {
    files.iter().map(|(id, kept)| (id.to_string(), *kept)).collect()
}

/// A kept file counts its whole size, as does a file whose download
/// finished and waits for the pin's write; a file downloading counts the
/// share of its size its object has moved, and a file the watch hasn't
/// told of counts none.
#[test]
fn a_pin_holds_its_kept_and_fetched_files_and_each_downloads_share() {
    let sizes: BTreeMap<String, (coven::FileId, u64)> = [
        ("kept".to_string(), (file(10), 1_000)),
        ("fetched".to_string(), (file(11), 2_000)),
        ("downloading".to_string(), (file(1), 400)),
        ("waiting".to_string(), (file(12), 200)),
    ]
    .into_iter()
    .collect();
    let mut count = PinCount::new(sizes.clone());
    assert_eq!(count.bytes(), None, "nothing is counted before the kept files are read");
    count.read(kept(&[
        ("kept", true),
        ("fetched", false),
        ("downloading", false),
        ("waiting", false),
    ]));
    count.heard(vec![
        coven::TransferChange::Updated {
            file: file(1),
            progress: coven::TransferProgress { bytes_transferred: 110, bytes_total: 440 },
        },
        coven::TransferChange::Updated {
            file: file(11),
            progress: coven::TransferProgress { bytes_transferred: 1, bytes_total: 2 },
        },
    ]);
    count.heard(vec![coven::TransferChange::Removed {
        file: file(11),
        end: coven::TransferEnd::Finished,
    }]);

    assert_eq!(count.bytes(), Some(1_000 + 2_000 + 100));
}

/// A file counts the share its download moved until the watch says how the
/// download ended, whatever reads of the kept files say meanwhile, and its
/// whole size once it finished: its bytes never fall back while the write
/// keeping it lags.
#[test]
fn a_download_counts_its_share_until_the_watch_says_it_finished() {
    let sizes: BTreeMap<String, (coven::FileId, u64)> =
        [("a".to_string(), (file(1), 400))].into_iter().collect();
    let mut count = PinCount::new(sizes.clone());
    count.read(kept(&[("a", false)]));
    count.heard(vec![coven::TransferChange::Updated {
        file: file(1),
        progress: coven::TransferProgress { bytes_transferred: 330, bytes_total: 440 },
    }]);
    assert_eq!(count.bytes(), Some(300));

    count.read(kept(&[("a", false)]));
    assert_eq!(count.bytes(), Some(300), "a read that doesn't keep the file yet");
    count.heard(vec![coven::TransferChange::Removed {
        file: file(1),
        end: coven::TransferEnd::Finished,
    }]);
    assert_eq!(count.bytes(), Some(400), "the watch says the download finished");
    count.read(kept(&[("a", false)]));
    assert_eq!(count.bytes(), Some(400), "a read before the pin's write");
}

/// The bytes a pin keeps by transfer wake always equal a count made from
/// scratch over every file, through resets, updates, finishes, ends and
/// reads of the kept files.
#[test]
fn the_running_total_equals_a_count_over_every_file() {
    let sizes: BTreeMap<String, (coven::FileId, u64)> =
        (1..=20u128).map(|n| (format!("f{n}"), (file(n), n as u64 * 1_000))).collect();
    let from_scratch = |count: &PinCount| -> u64 {
        let kept = count.kept.as_ref().unwrap();
        sizes
            .iter()
            .map(|(id, (file, size))| {
                if kept.get(id) == Some(&true) || count.fetched.contains(file) {
                    *size
                } else {
                    count.moved.get(file).map_or(0, |progress| {
                        (*size as f64 * crate::file_transfers::fraction(*progress)) as u64
                    })
                }
            })
            .sum()
    };
    let moved = |n: u128, done: u64| coven::TransferChange::Updated {
        file: file(n),
        progress: coven::TransferProgress { bytes_transferred: done, bytes_total: 100 },
    };
    let mut count = PinCount::new(sizes.clone());
    count.heard(vec![moved(1, 50)]);
    count.read(kept(&[("f2", true), ("f3", false)]));
    assert_eq!(count.bytes(), Some(from_scratch(&count)));
    let steps: Vec<Vec<coven::TransferChange>> = vec![
        vec![moved(1, 70), moved(4, 10), moved(5, 99)],
        vec![coven::TransferChange::Reset(
            [(file(6), coven::TransferProgress { bytes_transferred: 1, bytes_total: 4 })].into(),
        )],
        vec![moved(7, 30), moved(7, 60)],
        vec![coven::TransferChange::Removed { file: file(7), end: coven::TransferEnd::Finished }],
        vec![coven::TransferChange::Removed { file: file(6), end: coven::TransferEnd::Failed }],
        vec![moved(6, 100), moved(20, 5), moved(99, 40)],
    ];
    for step in steps {
        count.heard(step);
        assert_eq!(count.bytes(), Some(from_scratch(&count)));
    }
    count.read(kept(&[("f6", true), ("f7", false), ("f20", true)]));
    assert_eq!(count.bytes(), Some(from_scratch(&count)));
}

/// A download that failed, was held or was dropped brought none of its file
/// whole, so the pin counts none of it once the watch says how it ended.
#[test]
fn a_download_that_ended_unfinished_counts_none_of_its_file() {
    let sizes: BTreeMap<String, (coven::FileId, u64)> =
        [("a".to_string(), (file(1), 400))].into_iter().collect();
    for end in [coven::TransferEnd::Failed, coven::TransferEnd::Held, coven::TransferEnd::Dropped] {
        let mut count = PinCount::new(sizes.clone());
        count.read(kept(&[("a", false)]));
        count.heard(vec![coven::TransferChange::Updated {
            file: file(1),
            progress: coven::TransferProgress { bytes_transferred: 220, bytes_total: 440 },
        }]);
        assert_eq!(count.bytes(), Some(200));

        count.heard(vec![coven::TransferChange::Removed { file: file(1), end }]);
        assert_eq!(count.bytes(), Some(0), "a download that ended {end:?}");
    }
}

/// A pin's bytes never fall back as a file lands, even while its query of
/// kept files lags behind coven's download watch: the file counts its share
/// while it downloads and its whole size once kept, never nothing in between.
#[tokio::test]
async fn a_pins_bytes_never_fall_back_as_a_file_lands() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let release_id =
        uploaded_release(manager, &temp_dir, "pin-forward", "Pin Forward", false).await;
    let file = release_files(manager, &release_id).await.remove(0);
    let size = file.file_size;
    let file = manager.release_file_ref(&file.id).await.unwrap();
    manager.evict_file_for_test(file.id()).await.unwrap();
    let coven::FilePlace::Cloud { location, .. } = file.place() else {
        panic!("the uploaded file is stored");
    };

    // Hold the download one byte into the file's encrypted chunk, past its
    // 11-byte header.
    let (reached, observed) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    home.hold_body_at(
        coven::ObjectPath::file(
            manager.store.store_id_for_test(),
            location.uploader(),
            location.object(),
        ),
        12,
        reached,
        resumed,
    )
    .await;
    let (bytes_tx, mut bytes) = tokio::sync::mpsc::unbounded_channel();
    let pin = bae_util::test_spawn::task({
        let manager = test.library.manager().clone();
        let release_id = release_id.clone();
        async move {
            let entry = manager.started_pin_entry_for_test(&release_id).await;
            let plan = pin_plan(&manager, &release_id).await;
            manager
                .pin_release_files_with_progress(&release_id, &plan, entry, move |progress| {
                    bytes_tx.send(progress.bytes_done).unwrap();
                })
                .await
        }
    });
    observed.await.unwrap();
    let mut seen = Vec::new();
    while seen.last().is_none_or(|done| *done == 0) {
        seen.push(bytes.recv().await.expect("the pin counts the held download's share"));
    }

    // From here the query of kept files runs no more until the pin ends, so
    // it still says the file isn't kept after coven has the whole copy and
    // ended the download.
    let reads = manager.pin_reads_hold.hold();
    resume.send(()).unwrap();
    pin.await.unwrap().unwrap();
    drop(reads);
    while let Ok(done) = bytes.try_recv() {
        seen.push(done);
    }
    assert!(seen.windows(2).all(|pair| pair[0] <= pair[1]), "the bytes never fall back: {seen:?}");
    assert_eq!(seen.last(), Some(&size), "the pin ends holding the file");
}

/// What coven's download watch told a test of a pin's two files: how far
/// the second moved and how it ended. The watch tells a file's end only to a
/// reader that heard the file in flight, and the first file can start and
/// finish before the test first reads, so its end is checked only when heard.
struct HeardDownloads {
    whole: coven::FileId,
    failing: coven::FileId,
    failing_moved: Option<coven::TransferProgress>,
    failing_ended: Option<coven::TransferEnd>,
}

impl HeardDownloads {
    fn take(&mut self, changes: Vec<coven::TransferChange>) {
        for change in changes {
            match change {
                coven::TransferChange::Reset(all) => {
                    self.failing_moved = all.get(&self.failing).copied().or(self.failing_moved);
                }
                coven::TransferChange::Updated { file, progress } if file == self.failing => {
                    self.failing_moved = Some(progress);
                }
                coven::TransferChange::Removed { file, end } if file == self.whole => {
                    assert_eq!(end, coven::TransferEnd::Finished, "the first file's download");
                }
                coven::TransferChange::Removed { file, end } if file == self.failing => {
                    self.failing_ended = Some(end);
                }
                _ => {}
            }
        }
    }
}

/// A pin whose second file's download fails never counts that file's bytes
/// beyond the share its download moved: no progress until the pin's error
/// goes higher than the first file whole and the second's share where its
/// download was cut off.
#[tokio::test]
async fn a_failed_files_bytes_never_count() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let whole_bytes = vec![1u8; 40_000];
    let failing_bytes = vec![2u8; 200_000];
    let release = insert_local_release_with_files(
        manager,
        &temp_dir,
        "pin-failing",
        "Pin Failing",
        &[("1.flac", whole_bytes.as_slice()), ("2.flac", failing_bytes.as_slice())],
    )
    .await;
    manager.upload_release(&release.id).await.unwrap();
    manager.drain_uploads_expecting_work().await.unwrap();
    let mut files = Vec::new();
    for file in release_files(manager, &release.id).await {
        let size = file.file_size;
        let file = manager.release_file_ref(&file.id).await.unwrap();
        manager.evict_file_for_test(file.id()).await.unwrap();
        files.push((file, size));
    }
    files.sort_by_key(|(_, size)| *size);
    let [(whole, whole_size), (failing, failing_size)] = files.try_into().unwrap();
    let coven::FilePlace::Cloud { location, .. } = failing.place() else {
        panic!("the uploaded file is stored");
    };
    let failing_object = coven::ObjectPath::file(
        manager.store.store_id_for_test(),
        location.uploader(),
        location.object(),
    );

    // The failing file's download stops partway, and once let go its bytes
    // stop coming a little further on.
    let at = 100_000;
    let cut_off = at + 1_000;
    home.set_faults(coven::Faults {
        body_failures: [(failing_object.clone(), coven::BodyFailure::Interrupted(cut_off))].into(),
        ..coven::Faults::none()
    })
    .await;
    let (reached, held) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    home.hold_body_at(failing_object, at, reached, resumed).await;
    let mut downloads = manager.store.subscribe_download_file_transfers();
    let (bytes_tx, mut bytes) = tokio::sync::mpsc::unbounded_channel();
    let pin = bae_util::test_spawn::task({
        let manager = test.library.manager().clone();
        let release_id = release.id.clone();
        async move {
            let entry = manager.started_pin_entry_for_test(&release_id).await;
            let plan = pin_plan(&manager, &release_id).await;
            manager
                .pin_release_files_with_progress(&release_id, &plan, entry, move |progress| {
                    bytes_tx.send(progress.bytes_done).unwrap();
                })
                .await
        }
    });
    held.await.unwrap();

    // The failing file's download reaches its hold.
    let share = |moved: coven::TransferProgress| {
        (failing_size as f64 * crate::file_transfers::fraction(moved)) as u64
    };
    let mut heard = HeardDownloads {
        whole: whole.id(),
        failing: failing.id(),
        failing_moved: None,
        failing_ended: None,
    };
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while heard.failing_moved.is_none_or(|moved| moved.bytes_transferred < at) {
            heard.take(downloads.next().await.unwrap());
        }
    })
    .await
    .expect("the failing file reaches its hold");
    // The first file's download finishes while the failing one is held: the
    // pin counts the first file whole and the failing one's share.
    let moved_at_hold = heard.failing_moved.expect("the failing download reached its hold");
    let at_hold = whole_size + share(moved_at_hold);
    let mut seen = Vec::new();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while seen.last() != Some(&at_hold) {
            seen.push(bytes.recv().await.expect("the pin counts until it ends"));
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the pin counts {at_hold} bytes at the hold: {seen:?}"));
    // The pin counts the first file whole once its bytes have all arrived,
    // before its download checks, syncs and keeps the copy, and the failing
    // download's failure drops the pin's downloads still running: the failing
    // one goes on only once the first has ended. A watch's first read names
    // every file in flight, so a fresh one tells whether the first still is.
    let mut ends = manager.store.subscribe_download_file_transfers();
    let mut whole_in_flight = true;
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while whole_in_flight {
            for change in ends.next().await.unwrap() {
                match change {
                    coven::TransferChange::Reset(all) => {
                        whole_in_flight = all.contains_key(&whole.id());
                    }
                    coven::TransferChange::Removed { file, end } if file == whole.id() => {
                        assert_eq!(end, coven::TransferEnd::Finished, "the first file's download");
                        whole_in_flight = false;
                    }
                    _ => {}
                }
            }
        }
    })
    .await
    .expect("the first file's download ends");

    resume.send(()).unwrap();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        while heard.failing_ended.is_none() {
            heard.take(downloads.next().await.unwrap());
        }
    })
    .await
    .expect("the failing file's download ends");
    assert_eq!(heard.failing_ended, Some(coven::TransferEnd::Failed));
    pin.await.unwrap().expect_err("the failing file's download fails the pin");
    while let Ok(done) = bytes.try_recv() {
        seen.push(done);
    }
    // The watch tells changes a reader hasn't read yet together, so this
    // test may not hear the failing download's last bytes the pin heard: the
    // furthest it moved is where its body was cut off.
    let most =
        whole_size + share(coven::TransferProgress { bytes_transferred: cut_off, ..moved_at_hold });
    assert!(
        seen.iter().all(|done| *done <= most),
        "no progress counts more than {most} bytes: {seen:?}"
    );
}

/// Pin progress counts only the release's files; cover art keeps its own budget.
#[tokio::test]
async fn pin_release_counts_audio_and_keeps_cover_evictable() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let file_bytes: &[u8] = b"track-bytes";
    let cover_bytes: &[u8] = b"cover-bytes-are-longer";
    let release = insert_local_release_with_files(
        manager,
        &temp_dir,
        "unpinned-with-cover",
        "Unpinned With Cover",
        &[("track.flac", file_bytes)],
    )
    .await;
    store_test_cover(manager, &release.id, cover_bytes).await;

    manager.upload_release(&release.id).await.unwrap();
    manager.drain_uploads_expecting_work().await.unwrap();
    assert!(
        !file_pinned(manager, bae_records::synced::COVER_BROWSE_NAMESPACE, &release.id).await,
        "upload without pin leaves the cover evictable"
    );

    let expected_total = file_bytes.len() as u64;
    let mut progress = Vec::new();
    manager
        .pin_release_files_with_progress(
            &release.id,
            &pin_plan(manager, &release.id).await,
            manager.started_pin_entry_for_test(&release.id).await,
            |update| progress.push(update),
        )
        .await
        .unwrap();

    let file_id = release_files(manager, &release.id).await[0].id.clone();
    assert!(
        file_pinned(manager, bae_records::synced::RELEASE_FILES_NAMESPACE, &file_id).await,
        "the release file pinned"
    );
    assert!(
        !file_pinned(manager, bae_records::synced::COVER_BROWSE_NAMESPACE, &release.id).await,
        "the cover remains evictable"
    );
    let last = progress.last().expect("the pin reports progress");
    assert_eq!(last.bytes_done, expected_total);
    assert_eq!(
        last.bytes_total, expected_total,
        "the pane's denominator counts every file the pin fetches"
    );
    assert_eq!(last.fraction, 1.0, "the bar lands on its denominator");
}
