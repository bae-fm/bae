use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeCacheLimitChoice, BridgeDeviceStorage, BridgeError, BridgeSettings};
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::Context;

#[derive(Default)]
pub struct DeviceStorageStore {
    storage: Option<BridgeDeviceStorage>,
    read: ScreenSubscription,
}

impl DeviceStorageStore {
    pub fn storage(&self) -> Option<&BridgeDeviceStorage> {
        self.storage.as_ref()
    }

    pub fn follow(
        &mut self,
        source: Arc<PulledValues<BridgeDeviceStorage>>,
        count: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) {
        let on_error = Rc::new(on_error);
        let on_cancel = on_error.clone();
        self.read.start_filtered(
            source,
            count,
            cx,
            move |store, answer| match answer {
                Ok(storage) if store.storage.as_ref() == Some(&storage) => Delivery::Unchanged,
                Ok(storage) => {
                    store.storage = Some(storage);
                    Delivery::Changed
                }
                Err(error) => {
                    on_error(error);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel(error),
        );
    }

    pub fn suspend(&mut self) -> SubscriptionEnd {
        self.read.stop()
    }
}

#[derive(Clone)]
pub struct DeviceStorage(Arc<BridgeSettings>);

impl DeviceStorage {
    pub(crate) fn bridge(settings: Arc<BridgeSettings>) -> Self {
        Self(settings)
    }

    pub fn subscribe(&self) -> Arc<PulledValues<BridgeDeviceStorage>> {
        let source = self.0.subscribe_device_storage();
        let cancel = source.clone();
        PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
    }

    pub async fn clear_cache(&self) -> Result<(), BridgeError> {
        self.0.clone().clear_cache().await
    }

    pub async fn set_cache_limit(&self, choice: BridgeCacheLimitChoice) -> Result<(), BridgeError> {
        self.0.clone().set_cache_limit(choice).await
    }

    pub async fn delete_data_from_before_reset(&self) -> Result<(), BridgeError> {
        self.0.clone().delete_data_from_before_reset().await
    }
}
