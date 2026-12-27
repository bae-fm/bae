use std::{future::Future, path::PathBuf, sync::Arc};

use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeUploadReleasesOutcome};

/// The release editor's commands that move releases between this device and the cloud.
pub trait ReleaseEditor: Send + Sync + 'static {
    fn move_releases_to_cloud(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<BridgeUploadReleasesOutcome, BridgeError>> + Send + 'static;
    /// Queue the releases to move to this device into a folder of their own each below
    /// `folder`, and answer with the ones queued.
    fn move_releases_to_this_device(
        self: Arc<Self>,
        release_ids: Vec<String>,
        folder: PathBuf,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + Send + 'static;
}

impl ReleaseEditor for BridgeTransfers {
    async fn move_releases_to_cloud(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> Result<BridgeUploadReleasesOutcome, BridgeError> {
        self.upload_releases(release_ids).await
    }

    async fn move_releases_to_this_device(
        self: Arc<Self>,
        release_ids: Vec<String>,
        folder: PathBuf,
    ) -> Result<Vec<String>, BridgeError> {
        BridgeTransfers::move_releases_to_this_device(self, release_ids, path_bytes(&folder)).await
    }
}
