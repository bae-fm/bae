use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeReleaseUploadTransfer,
    BridgeTransfersFastValueChange, BridgeUploadTransfer,
};
use gpui::{App, Context};

use crate::{FastStream, LatestFeed, LatestSource, LatestStream};

/// Whether uploads are paused, and the streams of how far and how fast they go. The subscriptions
/// write the pause and fill the streams.
pub struct OutboxStore {
    uploads_paused: bool,
    file_shares: LatestStream<f64>,
    release_progress: LatestStream<BridgeReleaseUploadTransfer>,
    files_being_sent: LatestStream<BridgeUploadTransfer>,
}

impl OutboxStore {
    pub fn new(uploads_paused: bool) -> Self {
        Self {
            uploads_paused,
            file_shares: LatestStream::default(),
            release_progress: LatestStream::default(),
            files_being_sent: LatestStream::default(),
        }
    }

    pub fn apply_uploads_paused(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.uploads_paused != paused {
            self.uploads_paused = paused;
            cx.notify();
        }
    }

    /// Fill the releases' and the total's streams from one read of the outbox's transfers, telling
    /// `on_error` each failed read.
    pub fn feed_transfers<S: FastStream<Change = BridgeTransfersFastValueChange>>(
        &self,
        releases: Arc<S>,
        total: Arc<S>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + Clone + 'static,
        cx: &App,
    ) -> (LatestFeed<BridgeReleaseUploadTransfer>, LatestFeed<BridgeUploadTransfer>) {
        let releases = self.release_progress.fed(releases, reporter.clone(), on_error.clone(), cx);
        (releases, self.files_being_sent.fed(total, reporter, on_error, cx))
    }

    pub fn uploads_paused(&self) -> bool {
        self.uploads_paused
    }

    /// The share of each file being sent, which a feed fills.
    pub fn file_shares(&self) -> &LatestStream<f64> {
        &self.file_shares
    }

    /// The transfer of a release with files being sent.
    pub fn upload_progress(&self, release: &str) -> LatestSource<BridgeReleaseUploadTransfer> {
        self.release_progress.source(release)
    }

    /// The share a file being sent has moved.
    pub fn file_share(&self, file: &str) -> LatestSource<f64> {
        self.file_shares.source(file)
    }

    /// The files being sent together, while any is.
    pub fn total_progress(&self) -> LatestSource<BridgeUploadTransfer> {
        self.files_being_sent.only()
    }
}
