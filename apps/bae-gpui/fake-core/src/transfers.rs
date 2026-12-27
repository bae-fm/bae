use std::{path::PathBuf, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeDownloadCounts, BridgeError, BridgeQueueWait, BridgeTransfersFastValueChange,
    BridgeUploadReleasesOutcome,
};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeSettings, FakeStream, OwedAnswers, PullQueue};

type FastTransfers = FakeStream<BridgeTransfersFastValueChange>;

pub struct FakeDownloads {
    pub counts: Arc<PullQueue<BridgeDownloadCounts>>,
    pub releases: Arc<FastTransfers>,
}

impl FakeDownloads {
    pub fn new(line: &OwedAnswers) -> Self {
        Self {
            counts: PullQueue::new(line, "subscribe_download_counts"),
            releases: FakeStream::new(line, "feed_download_transfers"),
        }
    }

    pub fn subscribe_counts(&self) -> Arc<PulledValues<BridgeDownloadCounts>> {
        PulledValues::map(self.counts.clone(), std::convert::identity)
    }
}

pub struct FakeOutbox {
    pub releases: Arc<FastTransfers>,
    pub total: Arc<FastTransfers>,
    pub files: Arc<FastTransfers>,
}

impl FakeOutbox {
    pub fn new(line: &OwedAnswers) -> Self {
        Self {
            releases: FakeStream::new(line, "feed_outbox_transfers"),
            total: FakeStream::new(line, "feed_outbox_transfers.total"),
            files: FakeStream::new(line, "feed_upload_file_shares"),
        }
    }
}

/// Records the release editor's commands. A fixture scripts the resulting reads separately.
pub struct FakeReleaseEditor {
    line: OwedAnswers,
    pub upload: Option<Result<BridgeUploadReleasesOutcome, BridgeError>>,
    /// Whether each release a command names stopped offering its action before core's write,
    /// so the command runs on none.
    pub runs_on_nothing: bool,
}

impl FakeReleaseEditor {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, upload: None, runs_on_nothing: false }
    }

    /// The releases of `release_ids` that a command runs on.
    fn ran_on(&self, release_ids: Vec<String>) -> Vec<String> {
        if self.runs_on_nothing {
            Vec::new()
        } else {
            release_ids
        }
    }
}

impl ReleaseEditor for FakeReleaseEditor {
    async fn move_releases_to_cloud(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        let asked = format!("{release_ids:?}");
        let release_ids = self.ran_on(release_ids);
        self.line
            .write("upload_releases", &asked, || match &self.upload {
                Some(answer) => answer.clone(),
                None => Ok(BridgeUploadReleasesOutcome { release_ids, refusals: Vec::new() }),
            })
            .await
    }

    async fn move_releases_to_this_device(
        self: Arc<Self>,
        release_ids: Vec<String>,
        folder: PathBuf,
    ) -> Result<Vec<String>, BridgeError> {
        let folder = path_bytes(&folder);
        let asked = format!("{release_ids:?}, {folder:?}");
        let ran_on = self.ran_on(release_ids);
        self.line.write("move_releases_to_this_device", &asked, || Ok(ran_on)).await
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
        let refusal = self.settings.library.pin_refusal.clone();
        self.settings
            .line
            .write("queue_pin_releases", &format!("{release_ids:?}"), || {
                refusal.map_or(Ok(()), Err)
            })
            .await
    }

    async fn unpin_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> Result<Vec<String>, BridgeError> {
        let asked = format!("{release_ids:?}");
        let nothing = self.settings.library.unpin_runs_on_nothing;
        let unpinned = if nothing { Vec::new() } else { release_ids };
        self.settings.line.write("unpin_releases", &asked, || Ok(unpinned)).await
    }

    async fn set_downloads_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.settings
            .line
            .write("set_downloads_paused", &paused.to_string(), || {
                self.settings.library.download_counts.lock().unwrap().change(|counts| {
                    counts.wait = paused.then_some(BridgeQueueWait::Paused);
                    counts.paused = paused;
                    Ok(())
                })
            })
            .await
    }

    async fn cancel_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.settings.line.write("cancel_download", &release_id, || Ok(())).await
    }

    async fn retry_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.settings.line.write("retry_download", &release_id, || Ok(())).await
    }

    async fn set_ask_before_unpinning(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.settings.config.set_ask_before_unpinning(enabled).await
    }

    async fn set_max_concurrent_downloads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        self.settings.config.set_max_concurrent_downloads(count).await
    }
}
