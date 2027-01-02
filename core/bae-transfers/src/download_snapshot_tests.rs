use super::*;
use std::time::Duration;

/// A download's rate is what it moved since it began over the time since, and
/// none before it moves.
#[test]
fn a_download_rate_counts_from_where_it_began() {
    let began = Duration::from_secs(100);
    let mut rate = DownloadRate::begin(began);
    let held = || DownloadTransferProgress::new(500, 1_000);
    assert_eq!(rate.measure(held(), began).throughput_bps, None);
    rate.moved(100);
    rate.moved(300);
    let later = began + Duration::from_secs(2);
    assert_eq!(rate.measure(held(), later).throughput_bps, Some(200));
}
