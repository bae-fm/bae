#[cfg(feature = "oauth-providers")]
use std::rc::Rc;
use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeSaveSyncConfig,
    BridgeStorageFailure, BridgeStorageLocation, BridgeStorageSetup, BridgeStorageSetupRun,
    BridgeSync,
};

use crate::StorageFolderOperations;
#[cfg(feature = "oauth-providers")]
use crate::{StorageFolderListing, StorageFolderProvider};

pub struct CloudSyncSetup(Arc<BridgeSync>);

impl CloudSyncSetup {
    pub(crate) fn bridge(sync: Arc<BridgeSync>) -> Self {
        Self(sync)
    }

    pub fn new_run(&self) -> Arc<BridgeStorageSetupRun> {
        self.0.new_storage_setup_run()
    }

    pub async fn save_sync_config(
        &self,
        config: BridgeSaveSyncConfig,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.0.clone().save_sync_config(config, Some(run)).await
    }

    #[cfg(feature = "oauth-providers")]
    pub async fn sign_in(&self, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        match provider {
            BridgeCloudProvider::Dropbox | BridgeCloudProvider::OneDrive => {
                self.0.clone().sign_in(provider).await
            }
            _ => Err(unavailable(provider)),
        }
    }

    #[cfg(not(feature = "oauth-providers"))]
    pub async fn sign_in(&self, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        Err(unavailable(provider))
    }

    #[cfg(feature = "oauth-providers")]
    pub async fn sign_in_again(
        &self,
        provider: BridgeCloudProvider,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        match provider {
            BridgeCloudProvider::Dropbox | BridgeCloudProvider::OneDrive => {
                self.0.clone().sign_in_again(Some(run)).await
            }
            _ => Err(unavailable(provider)),
        }
    }

    #[cfg(not(feature = "oauth-providers"))]
    pub async fn sign_in_again(
        &self,
        provider: BridgeCloudProvider,
        _run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        Err(unavailable(provider))
    }

    #[cfg(feature = "oauth-providers")]
    pub async fn connect(
        &self,
        location: BridgeStorageLocation,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        match location {
            BridgeStorageLocation::Dropbox { .. } | BridgeStorageLocation::OneDrive { .. } => {
                self.0.clone().setup_oauth_storage(location, Some(run)).await
            }
            _ => Err(unavailable(provider_of(&location))),
        }
    }

    #[cfg(not(feature = "oauth-providers"))]
    pub async fn connect(
        &self,
        location: BridgeStorageLocation,
        _run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        Err(unavailable(provider_of(&location)))
    }

    pub fn folder_operations(
        &self,
        provider: BridgeCloudProvider,
    ) -> Result<StorageFolderOperations, BridgeError> {
        match provider {
            #[cfg(feature = "oauth-providers")]
            BridgeCloudProvider::Dropbox => Ok(self.dropbox_operations()),
            #[cfg(feature = "oauth-providers")]
            BridgeCloudProvider::OneDrive => Ok(self.onedrive_operations()),
            provider => Err(unavailable(provider)),
        }
    }

    #[cfg(feature = "oauth-providers")]
    fn dropbox_operations(&self) -> StorageFolderOperations {
        let sign_in = self.0.clone();
        let list = self.0.clone();
        let make = self.0.clone();
        StorageFolderOperations {
            provider: StorageFolderProvider::Dropbox,
            sign_in: Box::new(move |provider| Box::pin(sign_in.clone().sign_in(provider))),
            top: Box::new(move || {
                let list = list.clone();
                Box::pin(async move {
                    let folders = list.dropbox_shared_folders().await?;
                    Ok(StorageFolderListing { path: Vec::new(), folders })
                })
            }),
            make: Box::new(move |_, name| {
                Box::pin(make.clone().create_dropbox_shared_folder(name))
            }),
        }
    }

    #[cfg(feature = "oauth-providers")]
    fn onedrive_operations(&self) -> StorageFolderOperations {
        let sign_in = self.0.clone();
        let children = self.0.clone();
        let list = self.0.clone();
        let make = self.0.clone();
        StorageFolderOperations {
            provider: StorageFolderProvider::OneDrive {
                children: Rc::new(move |folder| {
                    Box::pin(children.clone().onedrive_folders(folder.location))
                }),
            },
            sign_in: Box::new(move |provider| Box::pin(sign_in.clone().sign_in(provider))),
            top: Box::new(move || {
                let list = list.clone();
                Box::pin(async move {
                    let root = list.clone().onedrive_root().await?;
                    let folders = list.onedrive_folders(root.location.clone()).await?;
                    Ok(StorageFolderListing { path: vec![root], folders })
                })
            }),
            make: Box::new(move |parent, name| {
                let make = make.clone();
                Box::pin(async move {
                    let parent = parent.expect("OneDrive folder creation starts inside a folder");
                    make.create_onedrive_folder(parent.location, name).await
                })
            }),
        }
    }
}

fn unavailable(provider: BridgeCloudProvider) -> BridgeError {
    BridgeError::diagnostic(
        BridgeErrorCategory::Storage { failure: BridgeStorageFailure::ProviderUnavailable },
        format!("This build cannot connect to {provider:?}"),
    )
}

fn provider_of(location: &BridgeStorageLocation) -> BridgeCloudProvider {
    match location {
        BridgeStorageLocation::Dropbox { .. } => BridgeCloudProvider::Dropbox,
        BridgeStorageLocation::OneDrive { .. } => BridgeCloudProvider::OneDrive,
        BridgeStorageLocation::CloudKit { .. } => BridgeCloudProvider::CloudKit,
        BridgeStorageLocation::S3 { .. } => BridgeCloudProvider::S3,
    }
}
