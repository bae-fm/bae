use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeCacheLimitChoice, BridgeDeviceStorage, BridgeError,
    BridgeSettings,
};
use bae_gpui_bae_kit_store::{PulledValues, SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Context, Entity};

use crate::{bridge_list_queries::values, SectionLoad, SettingsRead};

/// The calls [`DeviceStorageStore`] makes on the library's settings.
#[async_trait::async_trait]
pub trait DeviceStorageCalls: Send + Sync + 'static {
    fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>>;
    async fn clear_cache(self: Arc<Self>) -> Result<(), BridgeError>;
    async fn set_cache_limit(
        self: Arc<Self>,
        choice: BridgeCacheLimitChoice,
    ) -> Result<(), BridgeError>;
    async fn delete_data_from_before_reset(self: Arc<Self>) -> Result<(), BridgeError>;
}

#[async_trait::async_trait]
impl DeviceStorageCalls for BridgeSettings {
    fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        values!(BridgeSettings::subscribe_device_storage(self), std::convert::identity)
    }

    async fn clear_cache(self: Arc<Self>) -> Result<(), BridgeError> {
        BridgeSettings::clear_cache(self).await
    }

    async fn set_cache_limit(
        self: Arc<Self>,
        choice: BridgeCacheLimitChoice,
    ) -> Result<(), BridgeError> {
        BridgeSettings::set_cache_limit(self, choice).await
    }

    async fn delete_data_from_before_reset(self: Arc<Self>) -> Result<(), BridgeError> {
        BridgeSettings::delete_data_from_before_reset(self).await
    }
}

/// What this device keeps for the open library, read while a screen shows it, or why the read
/// failed, which the screen shows in place with Retry; and the three things that screen can do
/// about it: clear the cache, set how much audio the cache keeps, and delete the data a reset left
/// behind, whose failures go to the screen that asked.
pub struct DeviceStorageStore {
    calls: Arc<dyn DeviceStorageCalls>,
    read: Entity<SettingsRead<BridgeDeviceStorage>>,
}

impl DeviceStorageStore {
    /// `log` hears each failed read and cancellation, and `reporter` a retry after the read
    /// stopped.
    pub fn new(
        calls: Arc<dyn DeviceStorageCalls>,
        unanswered: &UnansweredCount,
        reporter: BugReports,
        log: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let read = cx.new(|_| SettingsRead::new(unanswered, reporter, log));
        cx.observe(&read, |_, _, cx| cx.notify()).detach();
        Self { calls, read }
    }

    /// What the device keeps, or why it could not be read: loading before the first answer.
    pub fn measurement<'a>(&self, cx: &'a App) -> SectionLoad<&'a BridgeDeviceStorage> {
        self.read.read(cx).state()
    }

    /// What the device keeps, while a measurement is in hand.
    pub fn storage<'a>(&self, cx: &'a App) -> Option<&'a BridgeDeviceStorage> {
        match self.measurement(cx) {
            SectionLoad::Loaded(storage) => Some(storage),
            SectionLoad::Loading | SectionLoad::Failed(_) => None,
        }
    }

    pub fn follow(&self, cx: &mut Context<Self>) {
        let calls = self.calls.clone();
        self.read.update(cx, |read, cx| read.start(move || calls.subscribe_device_storage(), cx));
    }

    pub fn suspend(&self, cx: &mut Context<Self>) -> SubscriptionEnd {
        self.read.update(cx, |read, _| read.stop())
    }

    /// Read again after a failure, while a screen follows the storage.
    pub fn retry(&self, cx: &mut Context<Self>) {
        self.read.update(cx, |read, cx| read.retry(cx));
    }

    /// Remove the cached tracks, covers and pictures; pinned releases stay.
    pub fn clear_cache(&self) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.calls.clone().clear_cache()
    }

    /// Keep at most `choice` of cached audio, removing the least recently played beyond it.
    pub fn set_cache_limit(
        &self,
        choice: BridgeCacheLimitChoice,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.calls.clone().set_cache_limit(choice)
    }

    /// Remove what Reset from cloud left on this device.
    pub fn delete_data_from_before_reset(
        &self,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.calls.clone().delete_data_from_before_reset()
    }
}
