//! How many pictures bae reads at once, across every pass: four, and two while
//! a scan of a watched folder runs. A scan is what puts folders into Import, so
//! while it runs the picture reads leave it more of the drive and of the cores.

use crate::scan_counts::ScansRunningWatch;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// How many images the analyzer reads at once while no scan runs. The platform
/// analyzer is not serial: on a Mac with the app's Vision settings, 40 album
/// images took 6.5 s read one at a time (0.16 s each) and 3.1 s read four at a
/// time. Only that was measured, and each read holds a decoded scan, so
/// candidates identified at once share the limit rather than each having its
/// own.
pub(crate) const IMAGES_IN_FLIGHT: usize = 4;

/// How many images the analyzer reads at once while a scan runs. The number is
/// a choice, half of [`IMAGES_IN_FLIGHT`].
pub(crate) const IMAGES_IN_FLIGHT_WHILE_SCANNING: usize = 2;

/// Hold back, for as long as `scans` says that a scan runs, the permits of
/// `reads` that a scan takes out of use. Ends once the scans' counter is gone.
pub(super) async fn hold_back_during_scans(reads: Arc<Semaphore>, mut scans: ScansRunningWatch) {
    let held_back = (IMAGES_IN_FLIGHT - IMAGES_IN_FLIGHT_WHILE_SCANNING) as u32;
    while scans.until(true).await {
        // Waiting for the permits puts this ahead of the reads asked for from
        // now on, so it gets them as the reads under way end. A scan that ends
        // first gives up the wait.
        let held = tokio::select! {
            held = reads.clone().acquire_many_owned(held_back) => {
                Some(held.expect("the image-read permits are never closed"))
            }
            _ = scans.until(false) => None,
        };
        if !scans.until(false).await {
            return;
        }
        drop(held);
    }
}

#[cfg(test)]
#[path = "image_reads_tests.rs"]
mod tests;
