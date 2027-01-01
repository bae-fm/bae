//! The desktop's servers over an open library: their settings, secrets and
//! status.

use std::path::PathBuf;
use std::sync::Arc;

use bae_app_base::{LibraryManager, OpenLibrary};
use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_mcp::{Automation, McpServerController};
use bae_networks::{AddressChanges, ChosenNetwork};
use bae_own_computer::{Keeping, LocalNetwork};
use bae_preferences::{McpConfig, PreferencesError};
use bae_subsonic::SubsonicView;
use bae_subsonic::{SubsonicLibrary, SubsonicServerController};
use bae_util::server::{ServerError, ServerStatus};
use bae_util::task_failure::caught;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;

pub struct DesktopServices {
    manager: LibraryManager,
    preferences: bae_preferences::PreferencesRow,
    /// The servers' secrets, which a password change writes.
    secrets: bae_preferences::ServerSecrets,
    mcp_controller: McpServerController,
    subsonic_controller: SubsonicServerController,
    /// What serves the library to its other devices, while this computer keeps
    /// it.
    keeping: Keeping,
    /// What follows the servers' settings and the machine's addresses.
    followers: OwnedTasks,
}

/// A rejected service-config change: either the config itself (validation, or
/// the write to disk) or the running server refusing to come up on it.
#[derive(Debug, thiserror::Error)]
pub enum DesktopConfigError {
    #[error("{0}")]
    Config(PreferencesError),
    #[error("{}", .0.detail())]
    Server(ServerError),
}

impl DesktopServices {
    /// Start the MCP and Subsonic servers the config enables, and keep them in
    /// step with later config changes, and serve the library to its other
    /// devices while this computer keeps it, by the preferences in the file at
    /// `serving_preferences` and announced on `local_network`. `has_relay` says
    /// whether the builder that opened the library has a relay. A server that
    /// can't run says so in its status. A panic in a server, a request or a
    /// config change is reported to `diagnostics`.
    pub(crate) async fn start(
        library: &OpenLibrary,
        serving_preferences: PathBuf,
        local_network: LocalNetwork,
        has_relay: bool,
        runtime: Handle,
        diagnostics: Diagnostics,
    ) -> Self {
        let automation = Automation::new(
            library.store().clone(),
            library.manager().library_path(),
            library.import().clone(),
            library.release_editor().clone(),
            library.transfers().clone(),
        );
        let token_secrets = library.secrets().clone();
        let controller = McpServerController::new(
            automation,
            Arc::new(move || {
                let token_secrets = token_secrets.clone();
                Box::pin(async move {
                    token_secrets.ensure_mcp_token().await.map_err(|e| e.to_string())
                })
            }),
            diagnostics.clone(),
        );

        // The Subsonic server's runtime credential is the config username plus
        // the keyring password; the provider supplies the password, and the
        // username rides on each applied `SubsonicConfig`.
        let password_secrets = library.secrets().clone();
        let subsonic_controller = SubsonicServerController::new(
            SubsonicLibrary::new(
                library.store().clone(),
                library.records().clone(),
                library.files().clone(),
                library.track_streams().clone(),
            ),
            Arc::new(move || {
                let password_secrets = password_secrets.clone();
                Box::pin(async move {
                    password_secrets.subsonic_password().await.map_err(|e| e.to_string())
                })
            }),
            Arc::new(bae_networks::machine_addresses),
            diagnostics.clone(),
        );
        // The servers' settings now, applied before this returns, then each
        // change to them as its write commits.
        let settings = library.manager().follow_preferences(|prefs| (prefs.mcp, prefs.subsonic));
        match settings.next().await {
            Ok((mcp, subsonic)) => {
                controller.apply_config(mcp).await;
                subsonic_controller.apply_config(subsonic).await;
            }
            Err(error) => {
                tracing::warn!("the servers' settings couldn't be read: {error}");
                controller.settings_unreadable(error.to_string()).await;
                subsonic_controller.settings_unreadable(error.to_string()).await;
            }
        }

        let keeping = Keeping::start(
            library.store().clone(),
            library.sync_status().clone(),
            serving_preferences,
            Arc::new(bae_networks::machine_addresses),
            bae_networks::machine_firewall(),
            local_network,
            has_relay,
            runtime.clone(),
            diagnostics.clone(),
        )
        .await;

        let followers = OwnedTasks::new(diagnostics.clone(), runtime, CancellationToken::new());

        let config_controller = controller.clone();
        let config_subsonic_controller = subsonic_controller.clone();
        let watcher_diagnostics = diagnostics.clone();
        let stop = followers.stop_token();
        // Each change is applied under its own catch, so a panic applying one
        // is reported and the next change is still applied. A stop waits for a
        // change being applied, and gives up the wait for the next one.
        followers
            .spawn_to_end(
                "follow the servers' settings",
                async move {
                    while let Some(change) = stop.run_until_cancelled(settings.next()).await {
                        match change {
                            Ok((mcp, subsonic)) => {
                                if let Err(failed) = caught("apply a changed server config", async {
                                    config_controller.apply_config(mcp).await;
                                    config_subsonic_controller.apply_config(subsonic).await;
                                })
                                .await
                                {
                                    watcher_diagnostics.panicked(failed);
                                }
                            }
                            Err(bae_store::live_query::LiveQueryError::Query(error)) => {
                                tracing::warn!("the servers' settings couldn't be read: {error}");
                                config_controller.settings_unreadable(error.to_string()).await;
                                config_subsonic_controller
                                    .settings_unreadable(error.to_string())
                                    .await;
                            }
                            Err(bae_store::live_query::LiveQueryError::Cancelled) => {
                                tracing::debug!(
                                    "server settings follower stopped: the library closed, or its read ended on a bug"
                                );
                                break;
                            }
                        }
                    }
                },
                // Each change is caught above; what is left to panic is the
                // follower itself, and with it the servers keep the config they
                // last applied.
                |_| {},
            )
            .expect("a set just made takes tasks");

        // The Subsonic server and the library's own follow their networks as the
        // machine's addresses change. The system reports that an address
        // changed, and each server reads the addresses again.
        let address_controller = subsonic_controller.clone();
        let address_keeping = keeping.clone();
        let address_diagnostics = diagnostics.clone();
        let stop = followers.stop_token();
        followers
            .spawn_to_end(
                "follow this machine's network addresses",
                async move {
                    let mut changes = match AddressChanges::start() {
                        Ok(changes) => changes,
                        Err(failure) => {
                            address_diagnostics.report_bug("watch network addresses", &failure);
                            return;
                        }
                    };
                    while let Some(change) = stop.run_until_cancelled(changes.changed()).await {
                        if let Err(failure) = change {
                            address_diagnostics.report_bug("watch network addresses", &failure);
                            return;
                        }
                        address_keeping.networks_changed();
                        address_controller.networks_changed().await;
                    }
                },
                |_| {},
            )
            .expect("a set just made takes tasks");

        Self {
            manager: library.manager().clone(),
            preferences: library.preferences().clone(),
            secrets: library.secrets().clone(),
            mcp_controller: controller,
            subsonic_controller,
            keeping,
            followers,
        }
    }

    /// The MCP server's status as Settings shows it, now and as it changes.
    pub fn subscribe_mcp_server_status(&self) -> bae_store::live_query::LiveValues<ServerStatus> {
        self.manager.values_until_closed(self.mcp_controller.follow())
    }

    pub async fn set_mcp_config(&self, config: McpConfig) -> Result<(), DesktopConfigError> {
        config.validate().map_err(DesktopConfigError::Config)?;
        apply_service_config(
            "MCP",
            config,
            self.stored_preferences().await?.mcp,
            |config| self.mcp_controller.apply_config(config),
            |config| self.preferences.set_mcp_config(config),
        )
        .await
    }

    /// The Subsonic server as Settings shows it, now and as it changes: what it
    /// is doing, the networks to choose from, and whether a password is saved.
    pub fn subscribe_subsonic(&self) -> bae_store::live_query::LiveValues<SubsonicView> {
        self.manager.values_until_closed(self.subsonic_controller.watch())
    }

    /// Store the switch. Turning it on also tries to start the server, so that
    /// turning on one that is already on and failed to start tries it again.
    pub async fn set_subsonic_enabled(&self, enabled: bool) -> Result<(), PreferencesError> {
        self.preferences.set_subsonic_enabled(enabled).await?;
        if enabled {
            self.subsonic_controller.read_password_again().await;
        }
        Ok(())
    }

    pub async fn set_subsonic_port(&self, port: u32) -> Result<(), PreferencesError> {
        self.preferences.set_subsonic_port(port).await
    }

    pub async fn set_subsonic_username(&self, username: String) -> Result<(), PreferencesError> {
        self.preferences.set_subsonic_username(username).await
    }

    pub async fn set_subsonic_network(
        &self,
        network: ChosenNetwork,
    ) -> Result<(), PreferencesError> {
        self.preferences.set_subsonic_network(network).await
    }

    /// Store a new Subsonic server password in the keyring. The running server
    /// checks the next sign-in against it, and one that was waiting for a
    /// password starts.
    pub async fn set_subsonic_password(
        &self,
        password: &str,
    ) -> Result<(), bae_preferences::SecretError> {
        self.secrets.set_subsonic_password(password.to_string()).await?;
        self.subsonic_controller.read_password_again().await;
        Ok(())
    }

    /// The preferences as stored now, whose server settings a change rolls
    /// back to.
    async fn stored_preferences(&self) -> Result<bae_preferences::Preferences, DesktopConfigError> {
        self.manager
            .preferences()
            .await
            .map_err(|error| DesktopConfigError::Config(PreferencesError::Database(error)))
    }

    /// What serves the library to its other devices while this computer keeps
    /// it: its setup, its settings and how it stands.
    pub fn keeping(&self) -> &Keeping {
        &self.keeping
    }

    /// Stop the hosted servers, which only the desktop root's close does.
    /// What follows their settings ends first, so that no change starts one
    /// again.
    pub(crate) async fn shutdown(&self) {
        self.followers.close().await;
        self.mcp_controller.shutdown().await;
        self.subsonic_controller.shutdown().await;
        self.keeping.shutdown().await;
    }
}

/// Apply an already-validated service config to the running server, then
/// persist it. A server that refuses the new config, or a failed write, leaves
/// both the server and the stored config on `previous` — no half-applied
/// change. A free function so the rollback contract is testable against a bare
/// controller + manager, without a full app bootstrap.
async fn apply_service_config<C, F, P>(
    label: &str,
    config: C,
    previous: C,
    apply: impl Fn(C) -> F,
    persist: impl FnOnce(C) -> P,
) -> Result<(), DesktopConfigError>
where
    C: Clone,
    F: std::future::Future<Output = ServerStatus>,
    P: std::future::Future<Output = Result<(), PreferencesError>>,
{
    if let ServerStatus::Error { error } = apply(config.clone()).await {
        apply(previous).await;
        return Err(DesktopConfigError::Server(error));
    }

    match persist(config).await {
        Ok(()) => Ok(()),
        Err(error) => {
            if let ServerStatus::Error { error: rollback_error } = apply(previous).await {
                tracing::warn!(
                    "{label} runtime rollback failed after config save error: {}",
                    rollback_error.detail()
                );
            }
            Err(DesktopConfigError::Config(error))
        }
    }
}

#[cfg(test)]
#[path = "servers_tests.rs"]
mod tests;
