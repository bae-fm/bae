//! The permits that a scan takes out of use. The runtime runs one task at a
//! time, so a yield lets the task that holds them back run to its next wait.

use super::*;
use crate::scan_counts::ScanCounter;
use std::collections::HashSet;
use std::path::PathBuf;
use tokio::task::yield_now;

#[tokio::test]
async fn a_scan_takes_permits_for_as_long_as_it_runs() {
    let reads = Arc::new(Semaphore::new(IMAGES_IN_FLIGHT));
    let scans = ScanCounter::new();
    let holding =
        bae_util::test_spawn::task(hold_back_during_scans(reads.clone(), scans.watch_running()));
    let scanning = || scans.scanning(HashSet::from([PathBuf::from("/watched")]));
    let scanned = || scans.scanning(HashSet::new());
    let all = IMAGES_IN_FLIGHT as u32;

    // The reads under way keep their permits, and the scan gets its own as
    // they end.
    let under_way = reads.clone().acquire_many_owned(all).await.unwrap();
    scanning();
    yield_now().await;
    drop(under_way);
    assert_eq!(reads.available_permits(), IMAGES_IN_FLIGHT_WHILE_SCANNING);

    scanned();
    yield_now().await;
    assert_eq!(reads.available_permits(), IMAGES_IN_FLIGHT);

    // A scan that ends before it has the permits gives up the wait.
    let under_way = reads.clone().acquire_many_owned(all).await.unwrap();
    scanning();
    yield_now().await;
    scanned();
    yield_now().await;
    drop(under_way);
    assert_eq!(reads.available_permits(), IMAGES_IN_FLIGHT);

    drop(scans);
    holding.await.expect("the task ends with the scans' counter");
}
