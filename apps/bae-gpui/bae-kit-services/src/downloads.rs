use std::{future::Future, path::Path, sync::Arc};

use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeSettings, BridgeUploadReleasesOutcome};

pub trait DownloadCommands {
    fn queue_pin_releases(
        &self,
        ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn unpin_releases(
        &self,
        ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn upload_releases(
        &self,
        ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgeUploadReleasesOutcome, BridgeError>> + Send;

    fn move_releases_to_this_device(
        &self,
        ids: Vec<String>,
        folder: &Path,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn set_downloads_paused(
        &self,
        paused: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn cancel_download(
        &self,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn retry_download(
        &self,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn set_ask_before_unpinning(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;

    fn set_max_concurrent_downloads(
        &self,
        count: u32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

#[derive(Clone)]
pub struct Downloads {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
}

impl Downloads {
    pub(crate) fn bridge(transfers: Arc<BridgeTransfers>, settings: Arc<BridgeSettings>) -> Self {
        Self { transfers, settings }
    }
}

impl DownloadCommands for Downloads {
    async fn queue_pin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.transfers.clone().queue_pin_releases(ids).await
    }

    async fn unpin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.transfers.clone().unpin_releases(ids).await
    }

    async fn upload_releases(
        &self,
        ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        self.transfers.clone().upload_releases(ids).await
    }

    async fn move_releases_to_this_device(
        &self,
        ids: Vec<String>,
        folder: &Path,
    ) -> Result<(), BridgeError> {
        self.transfers.clone().move_releases_to_this_device(ids, path_bytes(folder)).await
    }

    async fn set_downloads_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.transfers.clone().set_downloads_paused(paused).await
    }

    async fn cancel_download(&self, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().cancel_download(release).await
    }

    async fn retry_download(&self, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().retry_download(release).await
    }

    async fn set_ask_before_unpinning(&self, enabled: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_ask_before_unpinning(enabled).await
    }

    async fn set_max_concurrent_downloads(&self, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_downloads(count).await
    }
}
