use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeDownloadCounts, BridgeTransfersFastValueChange};
use bae_gpui_bae_kit_store::{DownloadFeeds, OutboxFeeds, PulledValues};

use crate::{FakeStream, OwedAnswers, PullQueue};

type FastTransfers = FakeStream<BridgeTransfersFastValueChange>;

pub struct FakeDownloads {
    pub counts: Arc<PullQueue<BridgeDownloadCounts>>,
    pub feeds: DownloadFeeds<FastTransfers>,
}

impl FakeDownloads {
    pub fn new(line: &OwedAnswers) -> Self {
        Self {
            counts: PullQueue::new(line, "subscribe_download_counts"),
            feeds: DownloadFeeds {
                releases: FakeStream::new(line, "feed_download_transfers"),
                files: FakeStream::new(line, "feed_pin_file_shares"),
                move_releases: FakeStream::new(line, "feed_move_to_this_device_transfers"),
                move_files: FakeStream::new(line, "feed_move_to_this_device_transfers.files"),
            },
        }
    }

    pub fn subscribe_counts(&self) -> Arc<PulledValues<BridgeDownloadCounts>> {
        PulledValues::map(self.counts.clone(), std::convert::identity)
    }
}

pub struct FakeOutbox {
    pub pause: Arc<PullQueue<bool>>,
    pub feeds: OutboxFeeds<FastTransfers>,
}

impl FakeOutbox {
    pub fn new(line: &OwedAnswers) -> Self {
        Self {
            pause: PullQueue::new(line, "subscribe_uploads_paused"),
            feeds: OutboxFeeds {
                releases: FakeStream::new(line, "feed_outbox_transfers"),
                total: FakeStream::new(line, "feed_outbox_transfers.total"),
                files: FakeStream::new(line, "feed_upload_file_shares"),
            },
        }
    }

    pub fn subscribe_uploads_paused(&self) -> Arc<PulledValues<bool>> {
        PulledValues::map(self.pause.clone(), std::convert::identity)
    }
}
