//! bae's own directory, as the host names it.

use bae_bridge_shared::BridgeError;
use std::sync::Arc;

/// bae's own directory, built from the home directory the host passes in. The
/// host builds it first at process start and hands it to `BridgeHost`; nothing
/// reads `$HOME`.
#[derive(uniffi::Object)]
pub struct BridgeAppDir {
    inner: bae_app_dir::AppDir,
}

impl BridgeAppDir {
    pub(crate) fn core(&self) -> &bae_app_dir::AppDir {
        &self.inner
    }
}

#[uniffi::export]
impl BridgeAppDir {
    /// bae's directory under `home`: the platform's home directory on the
    /// desktop, the app's private data directory on mobile. Creates it, and
    /// fails when it cannot.
    #[uniffi::constructor]
    pub fn new(home: String) -> Result<Arc<Self>, BridgeError> {
        let inner =
            bae_app_dir::AppDir::under_home(std::path::Path::new(&home)).map_err(|error| {
                BridgeError::categorized(bae_diagnostics::UiErrorCategory::Config, &error)
            })?;
        Ok(Arc::new(Self { inner }))
    }
}

/// A test's or a preview's bae directory, alongside the in-memory keychain
/// its host keeps keys in.
#[cfg(any(test, feature = "test-keyring"))]
#[uniffi::export]
impl BridgeAppDir {
    /// A bae directory in a new folder of the system's temporary directory,
    /// removed with what it holds once the host built over it ends.
    #[uniffi::constructor]
    pub fn temporary() -> Result<Arc<Self>, BridgeError> {
        let inner = bae_app_dir::AppDir::temporary().map_err(|error| {
            BridgeError::categorized(bae_diagnostics::UiErrorCategory::Config, &error)
        })?;
        Ok(Arc::new(Self { inner }))
    }
}
