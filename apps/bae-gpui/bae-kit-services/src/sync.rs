use std::sync::Arc;

use crate::S3KeyCalls;
use bae_gpui_bae_kit::{BridgeAccessKeyOutcome, BridgeCancellation};
use bae_gpui_bae_kit::{
    BridgeError, BridgeSettings, BridgeSetupCancellation, BridgeSync, BridgeSyncRetryOutcome,
};

/// The calls [`Sync`] makes on the library's sync.
#[async_trait::async_trait]
pub trait SyncCalls: Send + std::marker::Sync + 'static {
    async fn set_sync_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError>;
    fn trigger_sync(&self);
    async fn retry_now(self: Arc<Self>) -> Result<BridgeSyncRetryOutcome, BridgeError>;
    async fn retry_outbox(self: Arc<Self>) -> Result<(), BridgeError>;
    async fn cancel_release_transition(self: Arc<Self>, release: String)
        -> Result<(), BridgeError>;
    async fn reconnect_sync(self: Arc<Self>) -> Result<(), BridgeError>;
    fn cancel_storage_setup(&self) -> BridgeSetupCancellation;
    async fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> Result<(), BridgeError>;
    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError>;
}

/// The calls [`Sync`] makes on the library's settings.
#[async_trait::async_trait]
pub trait TransferLimitCalls: Send + std::marker::Sync + 'static {
    async fn set_max_concurrent_uploads(self: Arc<Self>, count: u32) -> Result<(), BridgeError>;
    async fn set_max_concurrent_downloads(self: Arc<Self>, count: u32) -> Result<(), BridgeError>;
}

#[async_trait::async_trait]
impl SyncCalls for BridgeSync {
    async fn set_sync_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        BridgeSync::set_sync_paused(self, paused).await
    }

    fn trigger_sync(&self) {
        BridgeSync::trigger_sync(self)
    }

    async fn retry_now(self: Arc<Self>) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        BridgeSync::retry_now(self).await
    }

    async fn retry_outbox(self: Arc<Self>) -> Result<(), BridgeError> {
        BridgeSync::retry_outbox(self).await
    }

    async fn cancel_release_transition(
        self: Arc<Self>,
        release: String,
    ) -> Result<(), BridgeError> {
        BridgeSync::cancel_release_transition(self, release).await
    }

    async fn reconnect_sync(self: Arc<Self>) -> Result<(), BridgeError> {
        BridgeSync::reconnect_sync(self).await
    }

    fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        BridgeSync::cancel_storage_setup(self)
    }

    async fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> Result<(), BridgeError> {
        BridgeSync::dismiss_undone_storage_setup(self, operation).await
    }

    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        BridgeSync::use_access_key(self, access_key, secret_key, cancellation).await
    }
}

#[async_trait::async_trait]
impl TransferLimitCalls for BridgeSettings {
    async fn set_max_concurrent_uploads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        BridgeSettings::set_max_concurrent_uploads(self, count).await
    }

    async fn set_max_concurrent_downloads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        BridgeSettings::set_max_concurrent_downloads(self, count).await
    }
}

pub struct Sync {
    sync: Arc<dyn SyncCalls>,
    settings: Arc<dyn TransferLimitCalls>,
}

impl Sync {
    pub fn new(sync: Arc<dyn SyncCalls>, settings: Arc<dyn TransferLimitCalls>) -> Self {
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
