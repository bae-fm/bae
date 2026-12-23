use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeServerStatus, BridgeSettings};
use bae_gpui_bae_kit_store::PulledValues;

/// Automation server settings and credentials. A token's value is answered for copying and
/// replacing it, and is kept by no store.
pub trait Automation: Send + Sync + 'static {
    fn set_mcp_server_config(
        self: Arc<Self>,
        enabled: bool,
        port: u16,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// What the MCP server is doing, now and as it changes.
    fn mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>>;
    fn get_mcp_token(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
    fn generate_mcp_token(&self) -> String;
    fn set_mcp_token(
        self: Arc<Self>,
        token: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

impl Automation for BridgeSettings {
    async fn set_mcp_server_config(
        self: Arc<Self>,
        enabled: bool,
        port: u16,
    ) -> Result<(), BridgeError> {
        BridgeSettings::set_mcp_server_config(self, enabled, port).await
    }

    fn mcp_server_status(&self) -> Arc<PulledValues<BridgeServerStatus>> {
        let read = self.subscribe_mcp_server_status();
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
