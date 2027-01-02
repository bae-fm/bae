//! What the running download's progress counts: each file this device has
//! whole, and the share of each file in flight as coven's watch tells it.

use super::*;
use std::time::Duration;

fn file(n: u128) -> coven::FileId {
    coven::FileId(uuid::Uuid::from_u128(n))
}

/// A download of `release`, of files named by number with a size and whether
/// each is whole.
fn running(download: i64, kind: DownloadKind, files: &[(u128, u64, bool)]) -> RunningDownload {
    RunningDownload {
        download,
        release_id: format!("release {download}"),
        kind,
        files: files.iter().map(|(n, size, whole)| (file(*n), (*size, *whole))).collect(),
    }
}

fn moved(n: u128, done: u64, total: u64) -> coven::TransferChange {
    let progress = coven::TransferProgress { bytes_transferred: done, bytes_total: total };
    coven::TransferChange::Updated { file: file(n), progress }
}

fn ended(n: u128, end: coven::TransferEnd) -> coven::TransferChange {
    coven::TransferChange::Removed { file: file(n), end }
}

/// How far the running download has come, a second after it began.
fn shown(progress: &DownloadProgress) -> DownloadTransfer {
    progress.transfer(Duration::from_secs(1)).expect("a download runs").1
}

/// The bytes that the running pin has, and its rate.
fn pinned(progress: &DownloadProgress) -> (u64, Option<u64>) {
    let DownloadTransfer::Pin(pin) = shown(progress) else { panic!("a pin runs") };
    (pin.bytes_done, pin.throughput_bps)
}

fn began(running: RunningDownload) -> DownloadProgress {
    let mut progress = DownloadProgress::default();
    progress.read(Some(running), Duration::ZERO);
    progress
}

/// A whole file counts its whole size. A file downloading counts the share of
/// its size that its object has moved, and a file that the watch hasn't told
/// of counts none.
#[test]
fn a_download_has_its_whole_files_and_each_running_files_share() {
    let mut progress =
        began(running(1, DownloadKind::Pin, &[(1, 1_000, true), (2, 400, false), (3, 200, false)]));
    progress.heard(vec![moved(2, 110, 440)]);
    assert_eq!(pinned(&progress).0, 1_000 + 100);
}

/// A download that stopped unfinished brought none of its file whole, so the
/// count drops what the file had moved.
fn a_download_that_ended_counts_none_of_its_file(end: coven::TransferEnd) {
    let mut progress = began(running(1, DownloadKind::Pin, &[(1, 400, false)]));
    progress.heard(vec![moved(1, 220, 440)]);
    assert_eq!(pinned(&progress).0, 200);
    progress.heard(vec![ended(1, end)]);
    assert_eq!(pinned(&progress).0, 0);
}

#[test]
fn a_download_that_failed_counts_none_of_its_file() {
    a_download_that_ended_counts_none_of_its_file(coven::TransferEnd::Failed);
}

#[test]
fn a_download_that_was_held_counts_none_of_its_file() {
    a_download_that_ended_counts_none_of_its_file(coven::TransferEnd::Held);
}

/// The watch can tell of the next download's files while the live query still
/// tells of the last one. The next download counts them once the query tells of
/// it.
#[test]
fn files_of_the_next_download_count_once_it_is_read() {
    let mut progress = began(running(1, DownloadKind::Pin, &[(1, 300, false)]));
    progress.heard(vec![moved(2, 50, 100)]);
    assert_eq!(pinned(&progress).0, 0);
    progress.read(Some(running(2, DownloadKind::Pin, &[(2, 200, false)])), Duration::ZERO);
    assert_eq!(pinned(&progress).0, 100);
}

/// A file that goes on from the bytes an earlier run left counts them as the
/// release's, and not in the rate.
#[test]
fn a_resumed_files_bytes_are_no_part_of_the_rate() {
    let mut progress = began(running(1, DownloadKind::Pin, &[(1, 1_000, false)]));
    progress.heard(vec![moved(1, 600, 1_000)]);
    assert_eq!(pinned(&progress), (600, None));
    progress.heard(vec![moved(1, 700, 1_000)]);
    assert_eq!(pinned(&progress), (700, Some(100)));
}

/// The end of a file moved the rest of it.
#[test]
fn a_file_that_finished_moved_its_rest() {
    let mut progress = began(running(1, DownloadKind::Pin, &[(1, 1_000, false)]));
    progress.heard(vec![moved(1, 0, 1_000), ended(1, coven::TransferEnd::Finished)]);
    progress.read(Some(running(1, DownloadKind::Pin, &[(1, 1_000, true)])), Duration::ZERO);
    assert_eq!(pinned(&progress), (1_000, Some(1_000)));
}

/// A release that the person cancelled and asked for again begins another rate.
#[test]
fn a_release_asked_for_again_starts_over() {
    let files = [(1, 1_000, false)];
    let mut progress = began(running(1, DownloadKind::Pin, &files));
    progress.heard(vec![moved(1, 0, 1_000), moved(1, 500, 1_000)]);
    assert_eq!(pinned(&progress).1, Some(500));
    progress.read(Some(running(2, DownloadKind::Pin, &files)), Duration::ZERO);
    assert_eq!(pinned(&progress).1, None);
}

/// A move's progress names the file that coven is downloading, beside the whole
/// release's bytes.
#[test]
fn a_move_names_the_file_it_downloads() {
    let mut progress = began(running(1, DownloadKind::Move, &[(1, 300, true), (2, 700, false)]));
    progress.heard(vec![moved(2, 50, 700)]);
    assert_eq!(
        shown(&progress),
        DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress {
            file: Some(MoveToThisDeviceFileProgress {
                file: file(2),
                bytes_done: 50,
                bytes_total: 700,
            }),
            bytes_done: 350,
            bytes_total: 1_000,
            fraction: 0.35,
        })
    );
}
