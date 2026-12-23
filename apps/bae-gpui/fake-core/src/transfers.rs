use std::{path::PathBuf, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeDownloadCounts, BridgeError, BridgeTransfersFastValueChange,
    BridgeUploadReceipt, BridgeUploadReleasesOutcome,
};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor};
use bae_gpui_bae_kit_store::{DownloadFeeds, OutboxFeeds, PulledValues};

use crate::{FakeSettings, FakeStream, OwedAnswers, PullQueue};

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

/// Records the release editor's commands. A fixture scripts the resulting reads separately.
pub struct FakeReleaseEditor {
    line: OwedAnswers,
    pub upload: Option<Result<BridgeUploadReleasesOutcome, BridgeError>>,
}

impl FakeReleaseEditor {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, upload: None }
    }
}

impl ReleaseEditor for FakeReleaseEditor {
    async fn move_releases_to_cloud(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        self.line
            .call("upload_releases", &format!("{release_ids:?}"), || match &self.upload {
                Some(answer) => answer.clone(),
                None => Ok(BridgeUploadReleasesOutcome::Complete {
                    receipt: BridgeUploadReceipt { release_ids },
                }),
            })
            .await
    }

    async fn move_releases_to_this_device(
        self: Arc<Self>,
        release_ids: Vec<String>,
        folder: PathBuf,
    ) -> Result<(), BridgeError> {
        let folder = path_bytes(&folder);
        self.line
            .call(
                "move_releases_to_this_device",
                &format!("{release_ids:?}, {folder:?}"),
                || Ok(()),
            )
            .await
    }
}

/// The fake library's [`Downloads`]: it records each command, and the two settings change the
/// fake's config as the bridge's settings do.
pub struct FakeAppHandleDownloads {
    settings: Arc<FakeSettings>,
}

impl FakeAppHandleDownloads {
    pub(super) fn new(settings: Arc<FakeSettings>) -> Self {
        Self { settings }
    }
}

impl Downloads for FakeAppHandleDownloads {
    async fn queue_pins(self: Arc<Self>, release_ids: Vec<String>) -> Result<(), BridgeError> {
        self.settings.line.call("queue_pin_releases", &format!("{release_ids:?}"), || Ok(())).await
    }

    async fn unpin_releases(self: Arc<Self>, release_ids: Vec<String>) -> Result<(), BridgeError> {
        self.settings.line.call("unpin_releases", &format!("{release_ids:?}"), || Ok(())).await
    }

    async fn set_downloads_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.settings.line.call("set_downloads_paused", &paused.to_string(), || Ok(())).await
    }

    async fn cancel_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.settings.line.call("cancel_download", &release_id, || Ok(())).await
    }

    async fn retry_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.settings.line.call("retry_download", &release_id, || Ok(())).await
    }

    async fn set_ask_before_unpinning(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.settings.config.set_ask_before_unpinning(enabled).await
    }

    async fn set_max_concurrent_downloads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        self.settings.config.set_max_concurrent_downloads(count).await
    }
}
