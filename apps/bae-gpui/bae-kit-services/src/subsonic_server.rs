use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeSettings, BridgeSubsonicNetwork, BridgeSubsonicView};
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, Entity};

use crate::{settings_read::FollowedSettings, LibrarySettings, SettingsRead};

pub struct SubsonicServer(Arc<BridgeSettings>);

impl SubsonicServer {
    pub(crate) fn bridge(settings: Arc<BridgeSettings>) -> Self {
        Self(settings)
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
