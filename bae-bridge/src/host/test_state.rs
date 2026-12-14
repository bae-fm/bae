//! The state of a host's libraries, which an Android interaction test's
//! process builds once and writes a copy of into each test's host. Only the
//! phones' build on a desktop host (`bae_phone`), whose keys and storage stay
//! in memory, copies a state; the Android app's debug build exports the same
//! calls, since both builds export the same bindings, and refuses them.

use super::BridgeHost;
use bae_bridge_shared::BridgeError;
use std::sync::Arc;

/// The state of a host's libraries at one moment, as plain data: bae's own
/// files under its app directory, its installation's stores and keychain, and
/// what the in-memory storage its libraries sync with holds
/// (`BridgeHost::copy_test_state`). It holds no Dropbox folder.
#[derive(uniffi::Object)]
pub struct BridgeTestState {
    #[cfg(bae_phone)]
    copy: bae_app_base::DeviceCopy,
}

#[uniffi::export(async_runtime = "tokio")]
impl BridgeHost {
    /// The state this host's libraries are in, taken while none of them is
    /// open, which `restore_test_state` writes a copy of into another host.
    /// Every host built over the same diagnostics reaches the storage, so
    /// the state holds what those hosts' libraries wrote to it too.
    pub async fn copy_test_state(self: Arc<Self>) -> Result<Arc<BridgeTestState>, BridgeError> {
        #[cfg(bae_phone)]
        {
            if self.dropbox_device.get().is_some() {
                return Err(BridgeError::internal(
                    "a test state holds no Dropbox folder, and this host signs in to one",
                ));
            }
            self.operations
                .clone()
                .run("BridgeHost.copy_test_state", move || async move {
                    let copy = bae_app_base::DeviceCopy::take(
                        &self.app_dir,
                        &self.coven,
                        self.memory_storage.locations(),
                    )
                    .await
                    .map_err(BridgeError::internal)?;
                    Ok(Arc::new(BridgeTestState { copy }))
                })
                .await
        }
        #[cfg(not(bae_phone))]
        {
            Err(not_in_memory())
        }
    }

    /// Write a copy of `state` into this host, which holds none of its
    /// libraries yet: its files, its stores and keychain entries, and its
    /// storage, which this host's clock times. The host's libraries then
    /// open as the host `state` was taken of opened them, and each write to
    /// either copy's storage leaves the other's as it was. Refuses a library
    /// or a storage location this host holds already.
    pub async fn restore_test_state(
        self: Arc<Self>,
        state: Arc<BridgeTestState>,
    ) -> Result<(), BridgeError> {
        #[cfg(bae_phone)]
        {
            self.operations
                .clone()
                .run("BridgeHost.restore_test_state", move || async move {
                    state
                        .copy
                        .write_into(&self.app_dir, &self.coven, self.memory_storage.locations())
                        .map_err(BridgeError::internal)
                })
                .await
        }
        #[cfg(not(bae_phone))]
        {
            drop(state);
            Err(not_in_memory())
        }
    }
}

/// What a phone answers a call that copies a test state: its keys are in the
/// phone's keychain and its storage in the cloud, and neither copies.
#[cfg(not(bae_phone))]
fn not_in_memory() -> BridgeError {
    BridgeError::internal(
        "only the phones' build on a desktop host, whose keys and storage stay in memory, copies a test state",
    )
}
