use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeReleaseUploadTransfer, BridgeTransfersFastValueChange, BridgeUploadTransfer,
    BugReporter,
};
use gpui::Context;

use crate::{
    Delivery, FastStream, LatestFeed, LatestSource, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount,
};

pub struct OutboxFeeds<S> {
    pub releases: Arc<S>,
    pub total: Arc<S>,
    pub files: Arc<S>,
}

pub struct OutboxStore {
    release_progress: LatestStream<BridgeReleaseUploadTransfer>,
    file_shares: LatestStream<f64>,
    files_being_sent: LatestStream<BridgeUploadTransfer>,
    uploads_paused: bool,
    _pause_read: ScreenSubscription,
    _releases: LatestFeed<BridgeReleaseUploadTransfer>,
    _total: LatestFeed<BridgeUploadTransfer>,
    _files: LatestFeed<f64>,
}

impl OutboxStore {
    pub fn new(
        initial_uploads_paused: bool,
        feeds: OutboxFeeds<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        paused: Arc<PulledValues<bool>>,
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let errors: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let release_error = errors.clone();
        let total_error = errors.clone();
        let file_error = errors.clone();
        let (release_progress, release_feed) = LatestStream::release_uploads(
            feeds.releases,
            reporter.clone(),
            move |error, _| release_error(error),
            cx,
        );
        let (files_being_sent, total_feed) = LatestStream::upload_total(
            feeds.total,
            reporter.clone(),
            move |error, _| total_error(error),
            cx,
        );
        let (file_shares, file_feed) =
            LatestStream::file_shares(feeds.files, reporter, move |error, _| file_error(error), cx);

        let mut read = ScreenSubscription::default();
        let on_cancel = errors.clone();
        read.start_filtered(
            paused,
            unanswered,
            cx,
            move |store: &mut Self, answer| match answer {
                Ok(paused) if store.uploads_paused == paused => Delivery::Unchanged,
                Ok(paused) => {
                    store.uploads_paused = paused;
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
            files_being_sent,
            file_shares,
            uploads_paused: initial_uploads_paused,
            _pause_read: read,
            _releases: release_feed,
            _total: total_feed,
            _files: file_feed,
        }
    }

    pub fn uploads_paused(&self) -> bool {
        self.uploads_paused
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
