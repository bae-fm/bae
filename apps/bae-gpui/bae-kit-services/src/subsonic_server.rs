use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeSettings, BridgeSubsonicNetwork, BridgeSubsonicView};
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, Entity};

use crate::{settings_read::FollowedSettings, LibrarySettings, SettingsRead};

/// The calls [`SubsonicServer`] makes on the library's settings.
#[async_trait::async_trait]
pub trait SubsonicCalls: Send + Sync + 'static {
    async fn set_subsonic_enabled(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError>;
    async fn set_subsonic_port(self: Arc<Self>, port: u32) -> Result<(), BridgeError>;
    async fn set_subsonic_username(self: Arc<Self>, username: String) -> Result<(), BridgeError>;
    async fn set_subsonic_network(
        self: Arc<Self>,
        network: BridgeSubsonicNetwork,
    ) -> Result<(), BridgeError>;
    async fn set_subsonic_password(self: Arc<Self>, password: String) -> Result<(), BridgeError>;
}

#[async_trait::async_trait]
impl SubsonicCalls for BridgeSettings {
    async fn set_subsonic_enabled(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        BridgeSettings::set_subsonic_enabled(self, enabled).await
    }

    async fn set_subsonic_port(self: Arc<Self>, port: u32) -> Result<(), BridgeError> {
        BridgeSettings::set_subsonic_port(self, port).await
    }

    async fn set_subsonic_username(self: Arc<Self>, username: String) -> Result<(), BridgeError> {
        BridgeSettings::set_subsonic_username(self, username).await
    }

    async fn set_subsonic_network(
        self: Arc<Self>,
        network: BridgeSubsonicNetwork,
    ) -> Result<(), BridgeError> {
        BridgeSettings::set_subsonic_network(self, network).await
    }

    async fn set_subsonic_password(self: Arc<Self>, password: String) -> Result<(), BridgeError> {
        BridgeSettings::set_subsonic_password(self, password).await
    }
}

pub struct SubsonicServer(Arc<dyn SubsonicCalls>);

impl SubsonicServer {
    pub fn new(calls: Arc<dyn SubsonicCalls>) -> Self {
        Self(calls)
    }

    pub async fn set_enabled(&self, enabled: bool) -> Result<(), BridgeError> {
        self.0.clone().set_subsonic_enabled(enabled).await
    }

    pub async fn set_port(&self, port: u32) -> Result<(), BridgeError> {
        self.0.clone().set_subsonic_port(port).await
    }

    pub async fn set_username(&self, username: String) -> Result<(), BridgeError> {
        self.0.clone().set_subsonic_username(username).await
    }

    pub async fn set_network(&self, network: BridgeSubsonicNetwork) -> Result<(), BridgeError> {
        self.0.clone().set_subsonic_network(network).await
    }

    pub async fn set_password(&self, password: String) -> Result<(), BridgeError> {
        self.0.clone().set_subsonic_password(password).await
    }
}

pub struct SubsonicStore(FollowedSettings<BridgeSubsonicView>);

impl SubsonicStore {
    pub(crate) fn new(
        settings: &impl LibrarySettings,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        Self(FollowedSettings::start(
            None,
            settings.subscribe_subsonic(),
            unanswered,
            Rc::new(on_error),
            cx,
        ))
    }

    pub fn view(&self) -> &Entity<SettingsRead<BridgeSubsonicView>> {
        self.0.value()
    }

    pub fn stop(&mut self) -> SubscriptionEnd {
        self.0.stop()
    }
}
