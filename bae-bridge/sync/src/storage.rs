//! The calls that set up the library's storage and sign in to its provider.

use std::sync::Arc;

use bae_bridge_shared::BridgeError;

use crate::screens::{storage_setup_run, StorageSetupFeed};
use crate::{BridgeSaveSyncConfig, BridgeStorageSetup, BridgeStorageSetupRun, BridgeSync};

#[uniffi::export]
impl BridgeSync {
    /// The object one storage setup call is followed through, made before the
    /// call so that the app reads its steps as it runs.
    pub fn new_storage_setup_run(&self) -> Arc<BridgeStorageSetupRun> {
        storage_setup_run(self.runtime.clone())
    }
}

impl BridgeSync {
    /// Set S3 up as the library's storage, telling `steps` each step coven
    /// runs: the exported `save_sync_config` and the dev reset both set
    /// storage up through it.
    pub async fn save_storage(
        &self,
        config: BridgeSaveSyncConfig,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        let setup = self
            .library
            .sync_status()
            .save_s3_config(config.into_core()?, steps)
            .await
            .map_err(bae_app_base::LibraryError::from)?;
        self.connected(coven::CloudProvider::S3);
        Ok(BridgeStorageSetup::from_core(setup)?)
    }

    /// Report that the library's storage connected to `provider`.
    pub(crate) fn connected(&self, provider: coven::CloudProvider) {
        self.library
            .diagnostics()
            .event(bae_diagnostics::TelemetryEvent::CloudProviderConnected { provider });
    }

    #[cfg(feature = "cloudkit")]
    async fn use_cloudkit_storage(
        &self,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let setup = self.library.sync_status().use_cloudkit(steps).await?;
        self.connected(coven::CloudProvider::CloudKit);
        Ok(setup)
    }

    /// Sign in again to the account the library's storage location needs, and
    /// reconnect the location with the new sign-in.
    #[cfg(feature = "oauth-providers")]
    async fn sign_in_again_storage(
        &self,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let provider =
            self.library.store().storage_config().await?.map(|storage| storage.provider());
        let setup = self.library.sync_status().sign_in_again(steps).await?;
        if let Some(provider) = provider {
            self.connected(provider);
        }
        Ok(setup)
    }

    /// Set up the OAuth provider `storage` names as the library's storage.
    #[cfg(feature = "oauth-providers")]
    async fn set_up_oauth(
        &self,
        storage: coven::StorageConfig,
        steps: bae_store::StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, bae_app_base::LibraryError> {
        let provider = storage.provider();
        let setup = self.library.sync_status().setup_oauth_storage(storage, steps).await?;
        self.connected(provider);
        Ok(setup)
    }
}

forward! { BridgeSync: save this => {
    /// Set S3 up as the library's storage, each step coven runs written into
    /// `setup`'s stream when the app shows the setup.
    fn save_sync_config(config_data: BridgeSaveSyncConfig, setup: Option<Arc<BridgeStorageSetupRun>>) -> BridgeStorageSetup {
        let steps = StorageSetupFeed::new(setup).steps();
        this.save_storage(config_data, &|progress| steps.storage(progress)).await
    }
} }

forward! {
    #[cfg(feature = "cloudkit")]
    BridgeSync: save this => {
        fn use_cloudkit(setup: Option<Arc<BridgeStorageSetupRun>>) -> crate::BridgeStorageSetup {
            let steps = StorageSetupFeed::new(setup).steps();
            Ok(crate::BridgeStorageSetup::from_core(this.use_cloudkit_storage(&|progress| steps.storage(progress)).await?)?)
        }
    }
}
forward! {
    #[cfg(feature = "oauth-providers")]
    BridgeSync: save this => {
        fn sign_in(provider: bae_bridge_shared::BridgeCloudProvider) -> () {
            Ok(this.library.sync_status().sign_in(provider.into_core()).await.map_err(bae_app_base::LibraryError::from)?)
        }
        fn sign_in_again(setup: Option<Arc<BridgeStorageSetupRun>>) -> crate::BridgeStorageSetup {
            let steps = StorageSetupFeed::new(setup).steps();
            Ok(crate::BridgeStorageSetup::from_core(this.sign_in_again_storage(&|progress| steps.storage(progress)).await?)?)
        }
        fn setup_oauth_storage(location: bae_bridge_shared::BridgeStorageLocation, setup: Option<Arc<BridgeStorageSetupRun>>) -> crate::BridgeStorageSetup {
            let steps = StorageSetupFeed::new(setup).steps();
            Ok(crate::BridgeStorageSetup::from_core(this.set_up_oauth(location.into_core()?, &|progress| steps.storage(progress)).await?)?)
        }
    }
}

forward! {
    #[cfg(feature = "oauth-providers")]
    BridgeSync: read this => {
        fn onedrive_root() -> crate::BridgeStorageFolder {
            Ok(crate::BridgeStorageFolder::from_core(this.library.store().onedrive_root().await.map_err(bae_app_base::LibraryError::from)?)?)
        }
        fn onedrive_folders(parent: bae_bridge_shared::BridgeStorageLocation) -> Vec<crate::BridgeStorageFolder> {
            Ok(this.library.store().onedrive_folders(&parent.into_core()?).await.map_err(bae_app_base::LibraryError::from)?.into_iter().map(crate::BridgeStorageFolder::from_core).collect::<Result<_, _>>()?)
        }
        fn create_onedrive_folder(parent: bae_bridge_shared::BridgeStorageLocation, name: String) -> crate::BridgeStorageFolder {
            Ok(crate::BridgeStorageFolder::from_core(this.library.store().create_onedrive_folder(&parent.into_core()?, &name).await.map_err(bae_app_base::LibraryError::from)?)?)
        }
        fn dropbox_shared_folders() -> Vec<crate::BridgeStorageFolder> {
            Ok(this.library.store().dropbox_shared_folders().await.map_err(bae_app_base::LibraryError::from)?.into_iter().map(crate::BridgeStorageFolder::from_core).collect::<Result<_, _>>()?)
        }
        fn create_dropbox_shared_folder(name: String) -> crate::BridgeStorageFolder {
            Ok(crate::BridgeStorageFolder::from_core(this.library.store().create_dropbox_shared_folder(&name).await.map_err(bae_app_base::LibraryError::from)?)?)
        }
    }
}

#[cfg(test)]
#[path = "storage_tests.rs"]
mod tests;
