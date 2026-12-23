use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeDownloadCounts, BridgeDownloadTransferProgress, BridgeError,
    BridgeMoveToThisDeviceProgress, BridgeTransfersFastValueChange, BugReporter,
};
use gpui::Context;

use crate::{
    Delivery, FastStream, LatestFeed, LatestSource, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount,
};

pub struct DownloadFeeds<S> {
    pub releases: Arc<S>,
    pub files: Arc<S>,
    pub move_releases: Arc<S>,
    pub move_files: Arc<S>,
}

pub struct DownloadStore {
    release_progress: LatestStream<BridgeDownloadTransferProgress>,
    file_shares: LatestStream<f64>,
    move_to_this_device_transfers: LatestStream<BridgeMoveToThisDeviceProgress>,
    move_file_shares: LatestStream<f64>,
    counts: Option<BridgeDownloadCounts>,
    _counts_read: ScreenSubscription,
    _releases: LatestFeed<BridgeDownloadTransferProgress>,
    _files: LatestFeed<f64>,
    _move_releases: LatestFeed<BridgeMoveToThisDeviceProgress>,
    _move_files: LatestFeed<f64>,
}

impl DownloadStore {
    pub fn new(
        feeds: DownloadFeeds<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        counts: Arc<PulledValues<BridgeDownloadCounts>>,
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let errors: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let pin_error = errors.clone();
        let file_error = errors.clone();
        let move_error = errors.clone();
        let move_file_error = errors.clone();
        let (release_progress, release_feed) = LatestStream::downloads(
            feeds.releases,
            reporter.clone(),
            move |error, _| pin_error(error),
            cx,
        );
        let (file_shares, file_feed) = LatestStream::file_shares(
            feeds.files,
            reporter.clone(),
            move |error, _| file_error(error),
            cx,
        );
        let (move_to_this_device_transfers, move_feed) = LatestStream::moves_to_this_device(
            feeds.move_releases,
            reporter.clone(),
            move |error, _| move_error(error),
            cx,
        );
        let (move_file_shares, move_file_feed) = LatestStream::file_shares(
            feeds.move_files,
            reporter,
            move |error, _| move_file_error(error),
            cx,
        );

        let mut read = ScreenSubscription::default();
        let on_cancel = errors.clone();
        read.start_filtered(
            counts,
            unanswered,
            cx,
            move |store: &mut Self, answer| match answer {
                Ok(counts) if store.counts.as_ref() == Some(&counts) => Delivery::Unchanged,
                Ok(counts) => {
                    store.counts = Some(counts);
                    Delivery::Changed
                }
                Err(error) => {
                    errors(error);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel(error),
        );

        Self {
            release_progress,
            file_shares,
            move_to_this_device_transfers,
            move_file_shares,
            counts: None,
            _counts_read: read,
            _releases: release_feed,
            _files: file_feed,
            _move_releases: move_feed,
            _move_files: move_file_feed,
        }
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

    pub fn counts(&self) -> Option<&BridgeDownloadCounts> {
        self.counts.as_ref()
    }
}
