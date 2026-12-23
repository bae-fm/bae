use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeServerStatus, BridgeSettings};
use bae_gpui_bae_kit_store::PulledValues;

/// The calls [`Automation`] makes on the library's settings.
#[async_trait::async_trait]
pub trait AutomationCalls: Send + Sync + 'static {
    async fn set_mcp_server_config(
        self: Arc<Self>,
        enabled: bool,
        port: u16,
    ) -> Result<(), BridgeError>;
    fn subscribe_mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>>;
    async fn get_mcp_token(self: Arc<Self>) -> Result<String, BridgeError>;
    fn generate_mcp_token(&self) -> String;
    async fn set_mcp_token(self: Arc<Self>, token: String) -> Result<(), BridgeError>;
}

#[async_trait::async_trait]
impl AutomationCalls for BridgeSettings {
    async fn set_mcp_server_config(
        self: Arc<Self>,
        enabled: bool,
        port: u16,
    ) -> Result<(), BridgeError> {
        BridgeSettings::set_mcp_server_config(self, enabled, port).await
    }

    fn subscribe_mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        let read = BridgeSettings::subscribe_mcp_server_status(self);
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    async fn get_mcp_token(self: Arc<Self>) -> Result<String, BridgeError> {
        BridgeSettings::get_mcp_token(self).await
    }

    fn generate_mcp_token(&self) -> String {
        BridgeSettings::generate_mcp_token(self)
    }

    async fn set_mcp_token(self: Arc<Self>, token: String) -> Result<(), BridgeError> {
        BridgeSettings::set_mcp_token(self, token).await
    }
}

pub struct Automation(Arc<dyn AutomationCalls>);

impl Automation {
    pub fn new(calls: Arc<dyn AutomationCalls>) -> Self {
        Self(calls)
    }

    pub async fn set_config(&self, enabled: bool, port: u16) -> Result<(), BridgeError> {
        self.0.clone().set_mcp_server_config(enabled, port).await
    }

    /// What the server is doing: the first value at once, then one each time
    /// the server starts, stops or fails.
    pub fn subscribe_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        self.0.subscribe_mcp_server_status()
    }

    pub async fn token(&self) -> Result<String, BridgeError> {
        self.0.clone().get_mcp_token().await
    }

    pub fn generate_token(&self) -> String {
        self.0.generate_mcp_token()
    }

    pub async fn set_token(&self, token: String) -> Result<(), BridgeError> {
        self.0.clone().set_mcp_token(token).await
    }
}
