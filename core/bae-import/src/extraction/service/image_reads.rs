//! How many pictures bae reads at once, across every pass: four, and two while
//! a scan of a watched folder runs. A scan is what puts folders into Import, so
//! while it runs the picture reads leave it more of the drive and of the cores.

use crate::scan_counts::ScansRunningWatch;
use std::sync::Arc;
use tokio::sync::{watch, Mutex};

/// How many images the analyzer reads at once while no scan runs. The platform
/// analyzer is not serial: on a Mac with the app's Vision settings, 40 album
/// images took 6.5 s read one at a time (0.16 s each) and 3.1 s read four at a
/// time. Only that was measured, and each read holds a decoded scan, so
/// candidates identified at once share the limit rather than each having its
/// own.
pub(crate) const IMAGES_IN_FLIGHT: usize = 4;

/// How many images the analyzer reads at once while a scan runs. The number is
/// a choice, half of [`IMAGES_IN_FLIGHT`].
const IMAGES_IN_FLIGHT_WHILE_SCANNING: usize = 2;

/// The limit that every pass's image reads share: [`IMAGES_IN_FLIGHT`], and
/// [`IMAGES_IN_FLIGHT_WHILE_SCANNING`] while a scan runs. A read starts with a
/// [`ReadPermit`] once fewer reads than the limit are under way.
pub(super) struct ImageReads {
    under_way: Arc<watch::Sender<usize>>,
    /// Held by the read that starts next. The others wait for it in the order
    /// they asked.
    next: Mutex<()>,
    scans: ScansRunningWatch,
}

/// One image read under way, until it is dropped.
pub(super) struct ReadPermit {
    under_way: Arc<watch::Sender<usize>>,
}

impl ImageReads {
    pub(super) fn new(scans: ScansRunningWatch) -> Self {
        Self { under_way: Arc::new(watch::Sender::new(0)), next: Mutex::new(()), scans }
    }

    /// Wait until one more read may start.
    pub(super) async fn acquire(&self) -> ReadPermit {
        let _next = self.next.lock().await;
        let mut under_way = self.under_way.subscribe();
        let mut scans = self.scans.clone();
        loop {
            let scanning = scans.is_running();
            if let Some(permit) = self.permit_within(limit(scanning)) {
                return permit;
            }
            tokio::select! {
                ended = under_way.changed() => ended.expect("this holds the count's sender"),
                // `false` says that the scans' counter is gone, and with it
                // every later scan.
                true = scans.until(!scanning) => {}
            }
        }
    }

    /// The permit of one read, or `None` when the limit is reached or another
    /// read is ahead of it.
    pub(super) fn try_acquire(&self) -> Option<ReadPermit> {
        let _next = self.next.try_lock().ok()?;
        self.permit_within(limit(self.scans.is_running()))
    }

    fn permit_within(&self, limit: usize) -> Option<ReadPermit> {
        let counted = self.under_way.send_if_modified(|under_way| {
            let free = *under_way < limit;
            *under_way += usize::from(free);
            free
        });
        counted.then(|| ReadPermit { under_way: self.under_way.clone() })
    }
}

impl Drop for ReadPermit {
    fn drop(&mut self) {
        self.under_way.send_modify(|under_way| *under_way -= 1);
    }
}

fn limit(scanning: bool) -> usize {
    if scanning {
        IMAGES_IN_FLIGHT_WHILE_SCANNING
    } else {
        IMAGES_IN_FLIGHT
    }
}

#[cfg(test)]
#[path = "image_reads_tests.rs"]
mod tests;
