use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeServerStatus, BridgeSettings};

pub struct Automation(Arc<BridgeSettings>);

impl Automation {
    pub(crate) fn bridge(settings: Arc<BridgeSettings>) -> Self {
        Self(settings)
    }

    pub async fn set_config(&self, enabled: bool, port: u16) -> Result<(), BridgeError> {
        self.0.clone().set_mcp_server_config(enabled, port).await
    }

    pub async fn status(&self) -> Result<BridgeServerStatus, BridgeError> {
        self.0.clone().get_mcp_server_status().await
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
