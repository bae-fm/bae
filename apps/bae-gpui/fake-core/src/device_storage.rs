use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{diagnostics::BugReports, *};
use bae_gpui_bae_kit_services::DeviceStorageCalls;
use bae_gpui_bae_kit_store::{LatestFeed, LatestStream, PulledValues};
use gpui::App;

use crate::session_read::SessionRead;
use crate::{FakeLibrary, FakeSettings, FakeStream, OwedAnswers};

/// What this computer keeps for the open library, and the calls that free some of it.
pub struct FakeDeviceStorage {
    line: OwedAnswers,
    storage: Arc<Mutex<SessionRead<BridgeDeviceStorage>>>,
    /// The share that a deletion of the data from before a reset has reached, which its stream
    /// says as it opens.
    deletion_share: Option<f64>,
}

impl FakeDeviceStorage {
    pub(super) fn new(line: OwedAnswers, library: &FakeLibrary) -> Self {
        Self {
            line,
            storage: library.device_storage.clone(),
            deletion_share: library.deletion_share,
        }
    }

    pub fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        self.storage.lock().unwrap().subscribe(&self.line, "subscribe_device_storage")
    }

    /// Open the stream a running deletion reports its share in.
    fn feed_before_reset_deletion(&self) -> Arc<FakeStream<BeforeResetDeletionChange>> {
        let shares = FakeStream::new(&self.line, "feed_before_reset_deletion");
        if let Some(share) = self.deletion_share {
            shares.owe(Ok(vec![BeforeResetDeletionChange { key: Vec::new(), value: Some(share) }]));
        }
        shares
    }

    pub fn publish_device_storage(&self, storage: Result<BridgeDeviceStorage, BridgeError>) {
        self.storage.lock().unwrap().deliver(storage);
    }

    pub async fn clear_cache(&self) -> Result<(), BridgeError> {
        self.line
            .write("clear_cache", "", || {
                self.storage.lock().unwrap().change(|storage| {
                    storage.total -= storage.cache;
                    storage.cache = 0;
                    storage.can_clear_cache = false;
                    storage.parts.retain(|part| part.kind != BridgeStorageKind::Cache);
                    Ok(())
                })
            })
            .await
    }

    pub async fn set_cache_limit(&self, choice: BridgeCacheLimitChoice) -> Result<(), BridgeError> {
        self.line
            .write("set_cache_limit", &format!("{choice:?}"), || {
                self.storage.lock().unwrap().change(|storage| {
                    storage.cache_limit = *storage
                        .cache_limits
                        .iter()
                        .find(|limit| limit.choice == choice)
                        .ok_or_else(|| {
                            BridgeError::internal("The fixture needs the requested cache limit")
                        })?;
                    Ok(())
                })
            })
            .await
    }

    pub async fn delete_data_from_before_reset(&self) -> Result<(), BridgeError> {
        self.line
            .write("delete_data_from_before_reset", "", || {
                self.storage.lock().unwrap().change(|storage| {
                    storage.total -= storage.before_reset.take().unwrap_or_default();
                    storage.parts.retain(|part| part.kind != BridgeStorageKind::BeforeReset);
                    Ok(())
                })
            })
            .await
    }
}

#[async_trait::async_trait]
impl DeviceStorageCalls for FakeSettings {
    fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        self.device_storage.subscribe_device_storage()
    }

    async fn clear_cache(self: Arc<Self>) -> Result<(), BridgeError> {
        self.device_storage.clear_cache().await
    }

    async fn set_cache_limit(
        self: Arc<Self>,
        choice: BridgeCacheLimitChoice,
    ) -> Result<(), BridgeError> {
        self.device_storage.set_cache_limit(choice).await
    }

    async fn delete_data_from_before_reset(self: Arc<Self>) -> Result<(), BridgeError> {
        self.device_storage.delete_data_from_before_reset().await
    }

    fn feed_before_reset_deletion(
        &self,
        reporter: BugReports,
        cx: &App,
    ) -> (LatestStream<f64>, LatestFeed<f64>) {
        LatestStream::feed(
            self.device_storage.feed_before_reset_deletion(),
            |change: BeforeResetDeletionChange| (change.key, change.value),
            move |error, _| {
                reporter.report_bug_unless_silent(
                    "Read a deletion's share",
                    "The fixture's deletion feed failed",
                    &error,
                )
            },
            cx,
        )
    }
}
