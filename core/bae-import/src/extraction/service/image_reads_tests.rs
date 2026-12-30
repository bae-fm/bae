//! The limit on image reads, with and without a scan. The runtime runs one task
//! at a time, so a yield lets a waiting read run to its next wait.

use super::*;
use crate::scan_counts::ScanCounter;
use std::collections::HashSet;
use std::path::PathBuf;
use tokio::task::{yield_now, JoinHandle};

fn scan(scans: &ScanCounter) {
    scans.scanning(HashSet::from([PathBuf::from("/watched")]));
}

fn end_scan(scans: &ScanCounter) {
    scans.scanning(HashSet::new());
}

/// Start each read that may start now.
fn start_reads(reads: &ImageReads) -> Vec<ReadPermit> {
    std::iter::from_fn(|| reads.try_acquire()).collect()
}

/// A read that waits until it may start.
async fn waiting_read(reads: &Arc<ImageReads>) -> JoinHandle<ReadPermit> {
    let reads = reads.clone();
    let waiting = bae_util::test_spawn::task(async move { reads.acquire().await });
    yield_now().await;
    assert!(!waiting.is_finished(), "the limit is reached, so the read waits");
    waiting
}

#[tokio::test]
async fn fewer_reads_run_at_once_while_a_scan_runs() {
    let scans = ScanCounter::new();
    let reads = ImageReads::new(scans.watch_running());
    assert_eq!(start_reads(&reads).len(), IMAGES_IN_FLIGHT);
    scan(&scans);
    assert_eq!(start_reads(&reads).len(), IMAGES_IN_FLIGHT_WHILE_SCANNING);
    end_scan(&scans);
    assert_eq!(start_reads(&reads).len(), IMAGES_IN_FLIGHT);
}

/// The reads under way as a scan starts count towards its limit, for a read
/// that waited before the scan too.
#[tokio::test]
async fn a_scan_that_starts_holds_reads_back_until_few_are_under_way() {
    let scans = ScanCounter::new();
    let reads = Arc::new(ImageReads::new(scans.watch_running()));
    let mut under_way = start_reads(&reads);
    let waiting = waiting_read(&reads).await;
    scan(&scans);
    while under_way.len() > IMAGES_IN_FLIGHT_WHILE_SCANNING {
        under_way.pop();
        yield_now().await;
        assert!(!waiting.is_finished(), "{} reads are under way", under_way.len());
    }
    under_way.pop();
    waiting.await.unwrap();
}

/// A read that waits during a scan starts as the scan ends, while the reads
/// before it are under way.
#[tokio::test]
async fn a_scan_that_ends_lets_a_waiting_read_start() {
    let scans = ScanCounter::new();
    let reads = Arc::new(ImageReads::new(scans.watch_running()));
    scan(&scans);
    let _under_way = start_reads(&reads);
    let waiting = waiting_read(&reads).await;
    end_scan(&scans);
    waiting.await.unwrap();
}

/// A read that waits as the scans' counter goes still starts.
#[tokio::test]
async fn a_read_outwaits_the_scans_counter() {
    let scans = ScanCounter::new();
    let reads = Arc::new(ImageReads::new(scans.watch_running()));
    let under_way = start_reads(&reads);
    let waiting = waiting_read(&reads).await;
    drop(scans);
    yield_now().await;
    drop(under_way);
    waiting.await.unwrap();
}

/// Reads that wait start in the order they asked, also when a scan starts and
/// ends meanwhile.
#[tokio::test]
async fn waiting_reads_keep_their_order_across_a_scan() {
    let scans = ScanCounter::new();
    let reads = Arc::new(ImageReads::new(scans.watch_running()));
    let mut under_way = start_reads(&reads);

    let (started, mut order) = tokio::sync::mpsc::unbounded_channel();
    for asked in 0..3 {
        let (reads, started) = (reads.clone(), started.clone());
        bae_util::test_spawn::task(async move {
            started.send((asked, reads.acquire().await)).unwrap();
        });
        yield_now().await;
    }
    scan(&scans);
    yield_now().await;
    end_scan(&scans);
    yield_now().await;

    for expected in 0..3 {
        under_way.pop();
        let (asked, permit) = order.recv().await.unwrap();
        assert_eq!(asked, expected);
        under_way.insert(0, permit);
    }
}
