use std::{future::Future, sync::Arc};

use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{BridgeError, BridgeSettings};

/// Controls for the download (pin) queue: enqueue releases to pin, unpin them, pause or resume
/// the queue, retry failed downloads, and cancel downloads.
pub trait Downloads: Send + Sync + 'static {
    /// Enqueue releases to pin locally. They join the serial download queue; the worker drains
    /// them one at a time.
    fn queue_pins(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Unpin releases, all in one write: their files leave this device at once; each release stays
    /// in the cloud and plays from there.
    fn unpin_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + Send + 'static;
    /// Pause or resume the download queue. Pausing stops the running download at once and leaves
    /// it queued; resuming continues a pin from the bytes it kept, and starts a move to this
    /// device again from its start.
    fn set_downloads_paused(
        self: Arc<Self>,
        paused: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Cancel a release's download: drops a queued or failed entry or aborts the one in flight
    /// (the release stays cloud-only).
    fn cancel_download(
        self: Arc<Self>,
        release_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Queue one release's failed download again; other failed downloads stay failed.
    fn retry_download(
        self: Arc<Self>,
        release_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Whether Unpin asks first, a setting of this device.
    fn set_ask_before_unpinning(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// How many downloads a pin fetches at once. Takes effect the next time the library opens.
    fn set_max_concurrent_downloads(
        self: Arc<Self>,
        count: u32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

/// [`Downloads`] on the open library: a facet of its handle, over the calls of its transfers and
/// its settings.
pub struct AppHandleDownloads {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
}

impl AppHandleDownloads {
    pub(crate) fn new(transfers: Arc<BridgeTransfers>, settings: Arc<BridgeSettings>) -> Self {
        Self { transfers, settings }
    }
}

impl Downloads for AppHandleDownloads {
    async fn queue_pins(self: Arc<Self>, release_ids: Vec<String>) -> Result<(), BridgeError> {
        self.transfers.clone().queue_pin_releases(release_ids).await
    }

    async fn unpin_releases(
        self: Arc<Self>,
        release_ids: Vec<String>,
    ) -> Result<Vec<String>, BridgeError> {
        self.transfers.clone().unpin_releases(release_ids).await
    }

    async fn set_downloads_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.transfers.clone().set_downloads_paused(paused).await
    }

    async fn cancel_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.transfers.clone().cancel_download(release_id).await
    }

    async fn retry_download(self: Arc<Self>, release_id: String) -> Result<(), BridgeError> {
        self.transfers.clone().retry_download(release_id).await
    }

    async fn set_ask_before_unpinning(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_ask_before_unpinning(enabled).await
    }

    async fn set_max_concurrent_downloads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_downloads(count).await
    }
}
