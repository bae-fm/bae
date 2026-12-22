use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeSettings};
use bae_gpui_bae_kit_store::PulledValues;

/// The calls [`LibraryNameStore`] makes on the library's settings.
#[async_trait::async_trait]
pub trait LibraryNameCalls: Send + Sync + 'static {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>>;
    async fn library_name(self: Arc<Self>) -> Result<String, BridgeError>;
    async fn rename_library(self: Arc<Self>, name: String) -> Result<(), BridgeError>;
}

#[async_trait::async_trait]
impl LibraryNameCalls for BridgeSettings {
    fn subscribe_library_name(&self) -> Arc<PulledValues<String>> {
        let read = BridgeSettings::subscribe_library_name(self);
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    async fn library_name(self: Arc<Self>) -> Result<String, BridgeError> {
        BridgeSettings::library_name(self).await
    }

    async fn rename_library(self: Arc<Self>, name: String) -> Result<(), BridgeError> {
        BridgeSettings::rename_library(self, name).await
    }
}

#[derive(Clone)]
pub struct LibraryNameStore(Arc<dyn LibraryNameCalls>);

impl LibraryNameStore {
    pub fn new(calls: Arc<dyn LibraryNameCalls>) -> Self {
        Self(calls)
    }

    pub fn subscribe(&self) -> Arc<PulledValues<String>> {
        self.0.subscribe_library_name()
    }

    pub async fn current(&self) -> Result<String, BridgeError> {
        self.0.clone().library_name().await
    }

    pub async fn rename(&self, name: String) -> Result<(), BridgeError> {
        self.0.clone().rename_library(name).await
    }
}
