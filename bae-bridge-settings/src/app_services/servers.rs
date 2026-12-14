//! The MCP and Subsonic servers' settings and status, which only the desktop
//! runs.

use bae_app_desktop::{DesktopConfigError, ServerStatus, SubsonicView};
use bae_preferences::{McpConfig, PreferencesError, SecretError, SubsonicNetwork};

use crate::SettingsServices;

impl SettingsServices {
    pub(crate) async fn mcp_server_status(&self) -> ServerStatus {
        self.servers.mcp_server_status().await
    }

    pub(crate) async fn set_mcp_config(&self, config: McpConfig) -> Result<(), DesktopConfigError> {
        self.servers.set_mcp_config(config).await
    }

    /// The Subsonic server as Settings shows it, now and as it changes.
    pub(crate) fn subscribe_subsonic(&self) -> bae_store::live_query::LiveValues<SubsonicView> {
        self.servers.subscribe_subsonic()
    }

    pub(crate) async fn set_subsonic_enabled(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.servers.set_subsonic_enabled(enabled).await
    }

    pub(crate) async fn set_subsonic_port(&self, port: u32) -> Result<(), PreferencesError> {
        self.servers.set_subsonic_port(port).await
    }

    pub(crate) async fn set_subsonic_username(
        &self,
        username: String,
    ) -> Result<(), PreferencesError> {
        self.servers.set_subsonic_username(username).await
    }

    pub(crate) async fn set_subsonic_network(
        &self,
        network: SubsonicNetwork,
    ) -> Result<(), PreferencesError> {
        self.servers.set_subsonic_network(network).await
    }

    pub(crate) async fn set_subsonic_password(&self, password: &str) -> Result<(), SecretError> {
        self.servers.set_subsonic_password(password).await
    }
}
