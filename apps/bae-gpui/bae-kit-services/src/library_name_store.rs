use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeSettings};
use bae_gpui_bae_kit_store::PulledValues;

#[derive(Clone)]
pub struct LibraryNameStore(Arc<BridgeSettings>);

impl LibraryNameStore {
    pub(crate) fn bridge(settings: Arc<BridgeSettings>) -> Self {
        Self(settings)
    }

    pub fn subscribe(&self) -> Arc<PulledValues<String>> {
        let read = self.0.subscribe_library_name();
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    pub async fn current(&self) -> Result<String, BridgeError> {
        self.0.clone().library_name().await
    }

    pub async fn rename(&self, name: String) -> Result<(), BridgeError> {
        self.0.clone().rename_library(name).await
    }
}
