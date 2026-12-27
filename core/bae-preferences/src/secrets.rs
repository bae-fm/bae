//! The servers' secrets: the MCP server's bearer token and the Subsonic
//! server's password, which this device keeps in its keychain through coven's
//! host secrets and never in the `preferences` row.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::Store;

/// The keychain name of the MCP server's bearer token.
const MCP_BEARER_TOKEN: &str = "mcp_bearer_token";
/// The keychain name of the Subsonic server's password.
const SUBSONIC_PASSWORD: &str = "subsonic_password";

/// Why a server's secret could not be read or stored: the keychain failed,
/// or the keychain call panicked or its runtime ended under it.
#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("Keyring error: {0}")]
    Keyring(#[from] coven::KeyError),
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
}

impl TypedError for SecretError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, SecretError { Keyring, Unfinished }));
        match self {
            Self::Keyring(error) => fields.cause(error),
            Self::Unfinished(failed) => failed.record(fields),
        }
    }
}

impl SecretError {
    /// The class the person is shown: the keychain's own, and a keychain
    /// call that never finished is bae's fault.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Keyring(error) => bae_diagnostics::key_category(error),
            Self::Unfinished(_) => bae_diagnostics::UiErrorCategory::Internal,
        }
    }
}

/// A bug the keychain call carried back, which coven reported as it
/// returned.
impl bae_util::task_failure::ReportedBug for SecretError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        use coven::task::CarriesBug;
        match self {
            Self::Keyring(error) => error.bug(),
            Self::Unfinished(_) => None,
        }
    }
}

/// A new MCP bearer token: 32 random bytes, as hex.
pub fn generate_mcp_token() -> String {
    use rand::RngCore;

    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// The MCP and Subsonic servers' secrets in this device's keychain. Each call
/// runs on the blocking pool: a keychain call can wait on the system, and on
/// a prompt.
#[derive(Clone)]
pub struct ServerSecrets {
    store: Store,
    /// Where a keychain call that panicked is reported.
    diagnostics: bae_diagnostics::Diagnostics,
}

impl ServerSecrets {
    pub fn new(store: Store, diagnostics: bae_diagnostics::Diagnostics) -> Self {
        Self { store, diagnostics }
    }

    /// The MCP bearer token; `None` before one is stored.
    pub async fn mcp_token(&self) -> Result<Option<String>, SecretError> {
        self.secret(MCP_BEARER_TOKEN).await
    }

    /// The MCP bearer token, generated and stored the first time it is asked
    /// for.
    pub async fn ensure_mcp_token(&self) -> Result<String, SecretError> {
        match self.mcp_token().await? {
            Some(token) => Ok(token),
            None => {
                let token = generate_mcp_token();
                self.set_mcp_token(token.clone()).await?;
                Ok(token)
            }
        }
    }

    pub async fn set_mcp_token(&self, token: String) -> Result<(), SecretError> {
        self.set_secret(MCP_BEARER_TOKEN, token).await
    }

    /// The Subsonic server's password; `None` before one is stored.
    pub async fn subsonic_password(&self) -> Result<Option<String>, SecretError> {
        self.secret(SUBSONIC_PASSWORD).await
    }

    pub async fn set_subsonic_password(&self, password: String) -> Result<(), SecretError> {
        self.set_secret(SUBSONIC_PASSWORD, password).await
    }

    async fn secret(&self, name: &'static str) -> Result<Option<String>, SecretError> {
        let store = self.store.clone();
        let secret = self
            .diagnostics
            .blocking("read a host secret", move || store.host_secret(name))
            .await?;
        Ok(secret?)
    }

    async fn set_secret(&self, name: &'static str, value: String) -> Result<(), SecretError> {
        let store = self.store.clone();
        let stored = self
            .diagnostics
            .blocking("store a host secret", move || store.set_host_secret(name, &value))
            .await?;
        Ok(stored?)
    }
}

#[cfg(test)]
#[path = "secrets_tests.rs"]
mod tests;
