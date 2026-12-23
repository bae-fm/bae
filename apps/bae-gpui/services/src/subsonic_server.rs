use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeSettings, BridgeSubsonicNetwork};

/// Subsonic server settings and credentials. The password is write-only from here: it is
/// committed to the keyring and never read back.
pub trait SubsonicServer: Send + Sync + 'static {
    fn set_enabled(
        self: Arc<Self>,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_port(
        self: Arc<Self>,
        port: u32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_username(
        self: Arc<Self>,
        username: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_network(
        self: Arc<Self>,
        network: BridgeSubsonicNetwork,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_password(
        self: Arc<Self>,
        password: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

impl SubsonicServer for BridgeSettings {
    async fn set_enabled(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.set_subsonic_enabled(enabled).await
    }

    async fn set_port(self: Arc<Self>, port: u32) -> Result<(), BridgeError> {
        self.set_subsonic_port(port).await
    }

    async fn set_username(self: Arc<Self>, username: String) -> Result<(), BridgeError> {
        self.set_subsonic_username(username).await
    }

    async fn set_network(
        self: Arc<Self>,
        network: BridgeSubsonicNetwork,
    ) -> Result<(), BridgeError> {
        self.set_subsonic_network(network).await
    }

    async fn set_password(self: Arc<Self>, password: String) -> Result<(), BridgeError> {
        self.set_subsonic_password(password).await
    }
}
