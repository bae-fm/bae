//! The Dropbox folder an Android interaction test's libraries sync with, kept
//! in memory: a provider with accounts, where the test storage a host names
//! otherwise has none. Only the phones' build on a desktop host (`bae_phone`)
//! keeps one; the Android app's debug build exports the same calls, since both
//! builds export the same bindings, and refuses them.

use super::BridgeHost;
use bae_bridge_shared::{BridgeError, BridgeStorageLocation};

#[uniffi::export(async_runtime = "tokio")]
impl BridgeHost {
    /// Sign this host in to the Dropbox folder that every host built over the
    /// same diagnostics shares, as the folder's owner, or as `account`, another
    /// person's. Dropbox approves each sign-in at once, with tokens from the
    /// server at `token_endpoint`. Returns the folder, for a library to set up
    /// as its storage. A host signs in to it once, before it opens a library.
    /// A test state copies the folder with the host's other storage, so a host
    /// restored from one signs in after it is restored.
    pub fn use_test_dropbox(
        &self,
        token_endpoint: String,
        account: Option<String>,
    ) -> Result<BridgeStorageLocation, BridgeError> {
        #[cfg(bae_phone)]
        {
            let device = bae_app_base::MemoryDropboxDevice::new(
                self.memory_storage.locations(),
                token_endpoint,
                account.as_deref(),
            )
            .map_err(BridgeError::internal)?;
            let folder = device.folder();
            self.dropbox_device
                .set(device)
                .map_err(|_| BridgeError::internal("this host signs in to the folder already"))?;
            Ok(BridgeStorageLocation::from_core(folder))
        }
        #[cfg(not(bae_phone))]
        {
            drop((token_endpoint, account));
            Err(not_in_memory())
        }
    }

    /// Whether the folder takes writes, from this host or any other, after
    /// `use_test_dropbox`. While it doesn't, no change reaches it: each write
    /// fails as one with no network does, and reads still answer.
    pub async fn set_test_dropbox_accepts_writes(&self, accepts: bool) -> Result<(), BridgeError> {
        #[cfg(bae_phone)]
        {
            self.dropbox_device
                .get()
                .ok_or_else(|| BridgeError::internal("this host signs in to no Dropbox folder"))?
                .set_folder_accepts_writes(accepts)
                .await;
            Ok(())
        }
        #[cfg(not(bae_phone))]
        {
            let _ = accepts;
            Err(not_in_memory())
        }
    }
}

/// What a phone answers a call on the test folder: it keeps none, since its
/// libraries' storage is in the cloud.
#[cfg(not(bae_phone))]
fn not_in_memory() -> BridgeError {
    BridgeError::internal(
        "only the phones' build on a desktop host keeps a Dropbox folder in memory",
    )
}
