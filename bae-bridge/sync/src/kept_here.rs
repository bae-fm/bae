//! The calls of a library that this computer keeps: its setup, and how this
//! computer serves it to the library's other devices.

use std::sync::Arc;

use bae_bridge_shared::{BridgeError, BridgeStorageLocation};
use bae_own_computer::{KeepError, ServingPreferencesError};

use crate::screens::StorageSetupFeed;
use crate::{BridgeExternalAddressOutcome, BridgeServedNetwork, BridgeStorageSetupRun, BridgeSync};

#[uniffi::export]
impl BridgeSync {
    /// Whether this computer keeps the library, and how it serves it, now and
    /// as it changes.
    pub fn subscribe_kept_library(&self) -> Arc<crate::KeptLibrarySubscription> {
        let kept = self.library.manager().values_until_closed(self.keeping.watch());
        crate::screens::kept_library(kept, self.runtime.clone())
    }

    /// The person opened the page that shows how this computer serves the
    /// library. Core reads again whether the system's firewall lets devices in,
    /// where it can, and the kept library's stream has the answer.
    pub fn check_firewall(&self) {
        self.keeping.check_firewall();
    }
}

forward! { BridgeSync: save this => {
    /// Make this computer the one that keeps the library, each step coven runs
    /// written into `setup`'s stream when the app shows the setup. The setup
    /// stands when the computer then can't serve the library, such as when
    /// another app uses its port. Returns where the library then is; the app
    /// makes the restore code it shows with a call of its own.
    fn keep_library_here(setup: Option<Arc<BridgeStorageSetupRun>>) -> BridgeStorageLocation {
        let steps = StorageSetupFeed::new(setup).steps();
        this.keeping
            .keep_library(&|progress| steps.storage(progress))
            .await
            .map_err(|error| match error {
                KeepError::Setup(error) => bae_app_base::LibraryError::from(error).into(),
                KeepError::Preferences(error) => refused(&error),
            })?;
        this.connected(coven::CloudProvider::OwnComputer);
        Ok(BridgeStorageLocation::KEPT_HERE)
    }

    /// Serve the library on `network`.
    fn set_served_network(network: BridgeServedNetwork) -> () {
        this.keeping.set_network(network.into_core()).await.map_err(|error| refused(&error))
    }

    /// Listen on `port`, which is not 0.
    fn set_serving_port(port: u16) -> () {
        this.keeping.set_port(port).await.map_err(|error| refused(&error))
    }

    /// Tell devices that they reach this computer at `address` from away, as
    /// the person typed it; an empty one takes the address back.
    fn set_external_address(address: String) -> BridgeExternalAddressOutcome {
        match this.keeping.set_external(&address).await {
            Ok(()) => Ok(BridgeExternalAddressOutcome::Saved),
            Err(ServingPreferencesError::NotAnAddress(_)) => {
                Ok(BridgeExternalAddressOutcome::NotAnAddress)
            }
            Err(error) => Err(refused(&error)),
        }
    }

    /// Have devices also reach this computer through bae's relay, or end that.
    /// Turning it off closes the computer's connection to the relay, and phones
    /// keep their vouches for the next time. A build that has no relay saves
    /// the choice and serves without one.
    fn set_relay(on: bool) -> () {
        this.keeping.set_relay(on).await.map_err(|error| refused(&error))
    }

    /// Try again to serve the library and to announce this computer, whichever
    /// of them failed.
    fn retry_serving() -> () {
        this.keeping.try_again().await;
        Ok(())
    }
} }

/// A change to how this computer serves the library that was not saved.
fn refused(error: &ServingPreferencesError) -> BridgeError {
    BridgeError::categorized(error.category(), error)
}

#[cfg(test)]
#[path = "kept_here_tests.rs"]
mod tests;
