use std::{path::Path, sync::Arc};

use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeSettings, BridgeUploadReleasesOutcome};

#[derive(Clone)]
pub struct Downloads {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
}

impl Downloads {
    pub(crate) fn bridge(transfers: Arc<BridgeTransfers>, settings: Arc<BridgeSettings>) -> Self {
        Self { transfers, settings }
    }

    pub async fn queue_pin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.transfers.clone().queue_pin_releases(ids).await
    }

    pub async fn unpin_releases(&self, ids: Vec<String>) -> Result<(), BridgeError> {
        self.transfers.clone().unpin_releases(ids).await
    }

    pub async fn upload_releases(
        &self,
        ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        self.transfers.clone().upload_releases(ids).await
    }

    pub async fn move_releases_to_this_device(
        &self,
        ids: Vec<String>,
        folder: &Path,
    ) -> Result<(), BridgeError> {
        self.transfers.clone().move_releases_to_this_device(ids, path_bytes(folder)).await
    }

    pub async fn set_downloads_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.transfers.clone().set_downloads_paused(paused).await
    }

    pub async fn cancel_download(&self, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().cancel_download(release).await
    }

    pub async fn retry_download(&self, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().retry_download(release).await
    }

    pub async fn set_ask_before_unpinning(&self, enabled: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_ask_before_unpinning(enabled).await
    }

    pub async fn set_max_concurrent_downloads(&self, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_downloads(count).await
    }
}
