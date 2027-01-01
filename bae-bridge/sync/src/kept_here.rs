//! The calls of a library that this computer keeps: its setup, and how this
//! computer serves it to the library's other devices.

use std::sync::Arc;

use bae_bridge_shared::BridgeError;
use bae_own_computer::{KeepError, ServingPreferencesError};

use crate::screens::StorageSetupFeed;
use crate::{
    BridgeExternalAddressOutcome, BridgeServedNetwork, BridgeStorageSetup, BridgeStorageSetupRun,
    BridgeSync,
};

forward! { BridgeSync: save this => {
    /// Make this computer the one that keeps the library, each step coven runs
    /// written into `setup`'s stream when the app shows the setup. The setup
    /// stands when the computer then can't serve the library, such as when
    /// another app uses its port.
    fn keep_library_here(setup: Option<Arc<BridgeStorageSetupRun>>) -> BridgeStorageSetup {
        let steps = StorageSetupFeed::new(setup).steps();
        let kept = this
            .keeping
            .keep_library(&|progress| steps.storage(progress))
            .await
            .map_err(|error| match error {
                KeepError::Setup(error) => bae_app_base::LibraryError::from(error).into(),
                KeepError::Preferences(error) => refused(&error),
            })?;
        this.connected(coven::CloudProvider::OwnComputer);
        Ok(BridgeStorageSetup::from_core(kept))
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
