use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, unless_released::UpdateUnlessReleased, BridgeCacheLimitChoice,
    BridgeDeviceStorage, BridgeError, BridgeSettings,
};
use bae_gpui_bae_kit_store::{
    pulled, LatestFeed, LatestSource, LatestStream, PulledValues, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity};

use crate::{SectionLoad, SettingsRead};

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
    /// Follow the share of their files that the running deletion of the data a reset left has
    /// deleted, in a stream of one value. `reporter` hears a failed pull, which is a bug.
    fn feed_before_reset_deletion(
        &self,
        reporter: BugReports,
        cx: &App,
    ) -> (LatestStream<f64>, LatestFeed<f64>);
}

#[async_trait::async_trait]
impl DeviceStorageCalls for BridgeSettings {
    fn subscribe_device_storage(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        pulled!(BridgeSettings::subscribe_device_storage(self))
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

    fn feed_before_reset_deletion(
        &self,
        reporter: BugReports,
        cx: &App,
    ) -> (LatestStream<f64>, LatestFeed<f64>) {
        LatestStream::feed(
            BridgeSettings::feed_before_reset_deletion(self),
            |change| (change.key, change.value),
            move |error, _| {
                reporter.report_bug_unless_silent(
                    "Read a deletion's share",
                    "The feed of the deletion from before a reset failed",
                    &error,
                )
            },
            cx,
        )
    }
}

/// What this device keeps for the open library, read while a screen shows it, or why the read
/// failed, which the screen shows in place with Retry; and the three things that screen can do
/// about it: clear the cache, set how much audio the cache keeps, and delete the data a reset left
/// behind, whose failures go to the screen that asked. A deletion runs on as screens come and go,
/// so the store holds it.
pub struct DeviceStorageStore {
    calls: Arc<dyn DeviceStorageCalls>,
    read: Entity<SettingsRead<BridgeDeviceStorage>>,
    /// The size, in bytes, of the data the running deletion was confirmed for.
    deleting: Option<u64>,
    /// How far the running deletion has got.
    deletion_share: LatestStream<f64>,
    _deletion_feed: LatestFeed<f64>,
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
        let (deletion_share, feed) = calls.feed_before_reset_deletion(reporter.clone(), cx);
        let read = cx.new(|_| SettingsRead::new(unanswered, reporter, log));
        cx.observe(&read, |_, _, cx| cx.notify()).detach();
        Self { calls, read, deleting: None, deletion_share, _deletion_feed: feed }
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

    /// Remove what Reset from cloud left on this device, which takes `size` bytes. The deletion
    /// shows as running from now until the returned future ends, which the caller runs.
    pub fn delete_data_from_before_reset(
        &mut self,
        size: u64,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.deleting = Some(size);
        cx.notify();
        let command = self.calls.clone().delete_data_from_before_reset();
        let (store, mut cx) = (cx.weak_entity(), cx.to_async());
        async move {
            let result = command.await;
            store.update_unless_released(&mut cx, |store, cx| {
                store.deleting = None;
                cx.notify();
            });
            result
        }
    }

    /// The size, in bytes, of the data a running deletion was confirmed for; `None` while none
    /// runs.
    pub fn deleting_before_reset(&self) -> Option<u64> {
        self.deleting
    }

    /// The share of their files the running deletion has deleted, empty until it has counted
    /// them.
    pub fn deletion_share(&self) -> LatestSource<f64> {
        self.deletion_share.only()
    }
}
