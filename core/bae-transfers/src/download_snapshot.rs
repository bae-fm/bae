//! How far the release that this device downloads has come: a pin's bytes, or
//! those of a move to this device, which travel apart from the download's rows,
//! keyed by release.

use std::collections::BTreeMap;

use crate::ReleaseTransfersWatch;

#[derive(Debug, Clone, PartialEq)]
pub struct DownloadTransferProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub fraction: f64,
    /// How fast the download has gone since it began, in bytes per second;
    /// `None` until it has moved bytes.
    pub throughput_bps: Option<u64>,
}

impl DownloadTransferProgress {
    /// `bytes_done` of a release's `bytes_total` are down.
    pub fn new(bytes_done: u64, bytes_total: u64) -> Self {
        Self {
            bytes_done,
            bytes_total,
            fraction: bae_types::progress::share_done(bytes_done, bytes_total),
            throughput_bps: None,
        }
    }
}

/// What a download's rate is measured from: when it began, on coven's monotonic
/// clock (`elapsed()`), and the bytes it has moved since.
#[derive(Debug, Clone, Copy)]
pub struct DownloadRate {
    began: std::time::Duration,
    moved: u64,
}

impl DownloadRate {
    pub fn begin(now: std::time::Duration) -> Self {
        Self { began: now, moved: 0 }
    }

    /// The download moved `bytes` more.
    pub fn moved(&mut self, bytes: u64) {
        self.moved += bytes;
    }

    /// `progress` read at `now`, with the rate the download has gone at since
    /// it began; none before it moves.
    pub fn measure(
        &self,
        progress: DownloadTransferProgress,
        now: std::time::Duration,
    ) -> DownloadTransferProgress {
        let elapsed = now.checked_sub(self.began).expect("download clock regressed");
        let throughput_bps = (self.moved > 0 && !elapsed.is_zero())
            .then(|| (self.moved as f64 / elapsed.as_secs_f64()) as u64);
        DownloadTransferProgress { throughput_bps, ..progress }
    }
}

/// How far one release being moved to this device has come: the bytes of the file
/// coven is downloading into the person's folder, and of the whole release.
/// No table holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveToThisDeviceTransferProgress {
    /// The current file, once coven starts downloading it.
    pub file: Option<MoveToThisDeviceFileProgress>,
    /// The bytes of every file of the release that are down.
    pub bytes_done: u64,
    /// The bytes of every file the release downloads.
    pub bytes_total: u64,
    /// The share of the release's bytes that are down, from 0 to 1, which
    /// its bar fills to. A release with no bytes to download has none down.
    pub fraction: f64,
}

/// How far coven has downloaded the current file into the chosen folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveToThisDeviceFileProgress {
    pub file: coven::FileId,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

impl MoveToThisDeviceFileProgress {
    pub fn fraction(self) -> f64 {
        bae_types::progress::share_done(self.bytes_done, self.bytes_total)
    }
}

/// How far the active download has come, by what it does: a pin's bytes and
/// rate, or a move-to-this-device's bytes of the release and of its current file.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadTransfer {
    Pin(DownloadTransferProgress),
    MoveToThisDevice(MoveToThisDeviceTransferProgress),
}

impl DownloadTransfer {
    /// The progress of releases this delivery is pinning, by release id.
    pub fn pin_releases(
        downloads: BTreeMap<String, Self>,
    ) -> BTreeMap<String, DownloadTransferProgress> {
        downloads
            .into_iter()
            .filter_map(|(release, transfer)| match transfer {
                Self::Pin(progress) => Some((release, progress)),
                Self::MoveToThisDevice(_) => None,
            })
            .collect()
    }
}

/// One delivery of progress for releases moving to this device and the
/// files they are downloading, each keyed by what the app draws.
pub struct MoveToThisDeviceTransfers {
    pub releases: BTreeMap<String, MoveToThisDeviceTransferProgress>,
    pub files: BTreeMap<coven::FileId, f64>,
}

impl From<BTreeMap<String, DownloadTransfer>> for MoveToThisDeviceTransfers {
    fn from(downloads: BTreeMap<String, DownloadTransfer>) -> Self {
        let mut releases = BTreeMap::new();
        let mut files = BTreeMap::new();
        for (release_id, download) in downloads {
            if let DownloadTransfer::MoveToThisDevice(progress) = download {
                if let Some(file) = progress.file {
                    files.insert(file.file, file.fraction());
                }
                releases.insert(release_id, progress);
            }
        }
        Self { releases, files }
    }
}

impl ReleaseTransfersWatch<DownloadTransfer> {
    /// Follow the progress of releases this device is pinning.
    pub async fn next_pins(&mut self) -> Option<BTreeMap<String, DownloadTransferProgress>> {
        self.next().await.map(DownloadTransfer::pin_releases)
    }

    /// Follow the release and current-file progress of moves to this device.
    pub async fn next_moves_to_this_device(&mut self) -> Option<MoveToThisDeviceTransfers> {
        self.next().await.map(MoveToThisDeviceTransfers::from)
    }
}

#[cfg(test)]
#[path = "download_snapshot_tests.rs"]
mod tests;
