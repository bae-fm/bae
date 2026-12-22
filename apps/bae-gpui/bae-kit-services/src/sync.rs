use std::sync::Arc;

use crate::S3KeyCalls;
use bae_gpui_bae_kit::{BridgeAccessKeyOutcome, BridgeCancellation};
use bae_gpui_bae_kit::{
    BridgeError, BridgeSettings, BridgeSetupCancellation, BridgeSync, BridgeSyncRetryOutcome,
};

pub struct Sync {
    sync: Arc<BridgeSync>,
    settings: Arc<BridgeSettings>,
}

impl Sync {
    pub(crate) fn bridge(sync: Arc<BridgeSync>, settings: Arc<BridgeSettings>) -> Self {
        Self { sync, settings }
    }

    pub async fn set_sync_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.sync.clone().set_sync_paused(paused).await
    }

    pub fn trigger_sync(&self) {
        self.sync.trigger_sync()
    }

    pub async fn retry_now(&self) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        self.sync.clone().retry_now().await
    }

    pub async fn retry_outbox(&self) -> Result<(), BridgeError> {
        self.sync.clone().retry_outbox().await
    }

    pub async fn cancel_release_transition(&self, release: String) -> Result<(), BridgeError> {
        self.sync.clone().cancel_release_transition(release).await
    }

    pub async fn reconnect_sync(&self) -> Result<(), BridgeError> {
        self.sync.clone().reconnect_sync().await
    }

    pub async fn set_max_concurrent_uploads(&self, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_uploads(count).await
    }

    pub async fn set_max_concurrent_downloads(&self, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_downloads(count).await
    }

    pub fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        self.sync.cancel_storage_setup()
    }

    pub async fn dismiss_undone_storage_setup(&self, operation: i64) -> Result<(), BridgeError> {
        self.sync.clone().dismiss_undone_storage_setup(operation).await
    }
}

impl S3KeyCalls for Sync {
    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        self.sync.clone().use_access_key(access_key, secret_key, cancellation).await
    }
}
