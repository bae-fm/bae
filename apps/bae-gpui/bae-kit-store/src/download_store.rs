use bae_gpui_bae_kit::{BridgeDownloadTransferProgress, BridgeMoveToThisDeviceProgress};
use gpui::Context;

use crate::{LatestSource, LatestStream};

/// The streams of how far each release and file has downloaded during a pin or a move to this
/// device, and whether the person paused the download queue. The subscriptions write the pause and
/// fill the streams.
#[derive(Default)]
pub struct DownloadStore {
    /// None until the first read of the queue answers.
    downloads_paused: Option<bool>,
    release_progress: LatestStream<BridgeDownloadTransferProgress>,
    file_shares: LatestStream<f64>,
    move_to_this_device_transfers: LatestStream<BridgeMoveToThisDeviceProgress>,
    move_file_shares: LatestStream<f64>,
}

impl DownloadStore {
    pub fn apply_downloads_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.downloads_paused != Some(paused) {
            self.downloads_paused = Some(paused);
            cx.notify();
        }
    }

    /// Whether the person paused the download queue, none before its first read answers.
    pub fn downloads_paused(&self) -> Option<bool> {
        self.downloads_paused
    }

    /// Each downloading release's progress, which a feed fills.
    pub fn release_progress(&self) -> &LatestStream<BridgeDownloadTransferProgress> {
        &self.release_progress
    }

    /// The progress of each release moving to this device, which a feed fills.
    pub fn move_to_this_device_transfers(&self) -> &LatestStream<BridgeMoveToThisDeviceProgress> {
        &self.move_to_this_device_transfers
    }

    /// The share of each file being downloaded to keep whole, which a feed fills.
    pub fn file_shares(&self) -> &LatestStream<f64> {
        &self.file_shares
    }

    /// The progress of a downloading release.
    pub fn download_progress(&self, release: &str) -> LatestSource<BridgeDownloadTransferProgress> {
        self.release_progress.source(release)
    }

    /// The progress of a release moving to this device.
    pub fn move_to_this_device_progress(
        &self,
        release: &str,
    ) -> LatestSource<BridgeMoveToThisDeviceProgress> {
        self.move_to_this_device_transfers.source(release)
    }

    /// The share a file being downloaded to keep whole has moved.
    pub fn file_share(&self, file: &str) -> LatestSource<f64> {
        self.file_shares.source(file)
    }

    /// The share of each file of the releases moving to this device, by file id.
    pub fn move_file_shares(&self) -> &LatestStream<f64> {
        &self.move_file_shares
    }
}
