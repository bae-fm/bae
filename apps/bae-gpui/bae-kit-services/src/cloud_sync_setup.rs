#[cfg(feature = "oauth-providers")]
use std::rc::Rc;
use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeSaveSyncConfig,
    BridgeStorageFailure, BridgeStorageFolder, BridgeStorageLocation, BridgeStorageSetup,
    BridgeStorageSetupRun, BridgeSync,
};

#[cfg(feature = "oauth-providers")]
use crate::{StorageFolderListing, StorageFolderProvider};
use crate::{StorageFolderOperations, StorageSetupRun};

/// The calls [`CloudSyncSetup`] makes on the library's sync.
///
/// A build without OAuth providers answers the calls that need one with the
/// error for a provider it cannot connect to.
#[async_trait::async_trait]
pub trait CloudSyncSetupCalls: Send + Sync + 'static {
    type Run: StorageSetupRun;

    fn new_storage_setup_run(&self) -> Arc<Self::Run>;
    async fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<Self::Run>,
    ) -> Result<BridgeStorageSetup, BridgeError>;
    async fn sign_in(self: Arc<Self>, provider: BridgeCloudProvider) -> Result<(), BridgeError>;
    async fn sign_in_again(
        self: Arc<Self>,
        run: Arc<Self::Run>,
    ) -> Result<BridgeStorageSetup, BridgeError>;
    async fn setup_oauth_storage(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<Self::Run>,
    ) -> Result<BridgeStorageSetup, BridgeError>;
    async fn dropbox_shared_folders(
        self: Arc<Self>,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError>;
    async fn create_dropbox_shared_folder(
        self: Arc<Self>,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError>;
    async fn onedrive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError>;
    async fn onedrive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError>;
    async fn create_onedrive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError>;
}

#[async_trait::async_trait]
impl CloudSyncSetupCalls for BridgeSync {
    type Run = BridgeStorageSetupRun;

    fn new_storage_setup_run(&self) -> Arc<BridgeStorageSetupRun> {
        BridgeSync::new_storage_setup_run(self)
    }

    async fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        BridgeSync::save_sync_config(self, config, Some(run)).await
    }

    #[cfg(feature = "oauth-providers")]
    async fn sign_in(self: Arc<Self>, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        BridgeSync::sign_in(self, provider).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn sign_in(self: Arc<Self>, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        Err(unavailable(provider))
    }

    #[cfg(feature = "oauth-providers")]
    async fn sign_in_again(
        self: Arc<Self>,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        BridgeSync::sign_in_again(self, Some(run)).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn sign_in_again(
        self: Arc<Self>,
        _run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        Err(without_oauth_providers())
    }

    #[cfg(feature = "oauth-providers")]
    async fn setup_oauth_storage(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        BridgeSync::setup_oauth_storage(self, location, Some(run)).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn setup_oauth_storage(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        _run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        Err(unavailable(provider_of(&location)))
    }

    #[cfg(feature = "oauth-providers")]
    async fn dropbox_shared_folders(
        self: Arc<Self>,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        BridgeSync::dropbox_shared_folders(self).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn dropbox_shared_folders(
        self: Arc<Self>,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        Err(unavailable(BridgeCloudProvider::Dropbox))
    }

    #[cfg(feature = "oauth-providers")]
    async fn create_dropbox_shared_folder(
        self: Arc<Self>,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        BridgeSync::create_dropbox_shared_folder(self, name).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn create_dropbox_shared_folder(
        self: Arc<Self>,
        _name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        Err(unavailable(BridgeCloudProvider::Dropbox))
    }

    #[cfg(feature = "oauth-providers")]
    async fn onedrive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        BridgeSync::onedrive_root(self).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn onedrive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        Err(unavailable(BridgeCloudProvider::OneDrive))
    }

    #[cfg(feature = "oauth-providers")]
    async fn onedrive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        BridgeSync::onedrive_folders(self, parent).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn onedrive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        Err(unavailable(provider_of(&parent)))
    }

    #[cfg(feature = "oauth-providers")]
    async fn create_onedrive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        BridgeSync::create_onedrive_folder(self, parent, name).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn create_onedrive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        _name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        Err(unavailable(provider_of(&parent)))
    }
}

pub struct CloudSyncSetup<R: StorageSetupRun = BridgeStorageSetupRun>(
    Arc<dyn CloudSyncSetupCalls<Run = R>>,
);

impl<R: StorageSetupRun> CloudSyncSetup<R> {
    pub fn new(calls: Arc<dyn CloudSyncSetupCalls<Run = R>>) -> Self {
        Self(calls)
    }

    pub fn new_run(&self) -> Arc<R> {
        self.0.new_storage_setup_run()
    }

    pub async fn save_sync_config(
        &self,
        config: BridgeSaveSyncConfig,
        run: Arc<R>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.0.clone().save_sync_config(config, run).await
    }

    pub async fn sign_in(&self, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        match provider {
            BridgeCloudProvider::Dropbox | BridgeCloudProvider::OneDrive => {
                self.0.clone().sign_in(provider).await
            }
            _ => Err(unavailable(provider)),
        }
    }

    pub async fn sign_in_again(
        &self,
        provider: BridgeCloudProvider,
        run: Arc<R>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        match provider {
            BridgeCloudProvider::Dropbox | BridgeCloudProvider::OneDrive => {
                self.0.clone().sign_in_again(run).await
            }
            _ => Err(unavailable(provider)),
        }
    }

    pub async fn connect(
        &self,
        location: BridgeStorageLocation,
        run: Arc<R>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        match location {
            BridgeStorageLocation::Dropbox { .. } | BridgeStorageLocation::OneDrive { .. } => {
                self.0.clone().setup_oauth_storage(location, run).await
            }
            _ => Err(unavailable(provider_of(&location))),
        }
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

#[cfg(not(feature = "oauth-providers"))]
fn without_oauth_providers() -> BridgeError {
    BridgeError::diagnostic(
        BridgeErrorCategory::Storage { failure: BridgeStorageFailure::ProviderUnavailable },
        "This build has no OAuth providers",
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
