use std::{path::Path, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeDownloadCounts, BridgeError, BridgeTransfersFastValueChange,
    BridgeUploadReceipt, BridgeUploadReleasesOutcome,
};
use bae_gpui_bae_kit_services::DownloadCommands;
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

/// Records transfer commands. A fixture scripts the resulting reads separately.
pub struct FakeTransferCommands {
    line: OwedAnswers,
    pub upload: Option<Result<BridgeUploadReleasesOutcome, BridgeError>>,
    pub unpin_preference: Result<(), BridgeError>,
}

impl FakeTransferCommands {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, upload: None, unpin_preference: Ok(()) }
    }
}

impl DownloadCommands for FakeTransferCommands {
    async fn queue_pin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.line.call("queue_pin_releases", &format!("{ids:?}"), || Ok(())).await
    }

    async fn unpin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.line.call("unpin_releases", &format!("{ids:?}"), || Ok(())).await
    }

    async fn upload_releases(
        &self,
        ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        self.line
            .call("upload_releases", &format!("{ids:?}"), || match &self.upload {
                Some(answer) => answer.clone(),
                None => Ok(BridgeUploadReleasesOutcome::Complete {
                    receipt: BridgeUploadReceipt { release_ids: ids },
                }),
            })
            .await
    }

    async fn move_releases_to_this_device(
        &self,
        ids: Vec<String>,
        folder: &Path,
    ) -> Result<(), BridgeError> {
        let folder = path_bytes(folder);
        self.line
            .call("move_releases_to_this_device", &format!("{ids:?}, {folder:?}"), || Ok(()))
            .await
    }

    async fn set_downloads_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.line.call("set_downloads_paused", &paused.to_string(), || Ok(())).await
    }

    async fn cancel_download(&self, release: String) -> Result<(), BridgeError> {
        self.line.call("cancel_download", &release, || Ok(())).await
    }

    async fn retry_download(&self, release: String) -> Result<(), BridgeError> {
        self.line.call("retry_download", &release, || Ok(())).await
    }

    async fn set_ask_before_unpinning(&self, enabled: bool) -> Result<(), BridgeError> {
        self.line
            .call("set_ask_before_unpinning", &enabled.to_string(), || {
                self.unpin_preference.clone()
            })
            .await
    }

    async fn set_max_concurrent_downloads(&self, count: u32) -> Result<(), BridgeError> {
        self.line.call("set_max_concurrent_downloads", &count.to_string(), || Ok(())).await
    }
}
