#[cfg(feature = "oauth-providers")]
use std::rc::Rc;
use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeStorageFailure,
    BridgeStorageFolder, BridgeStorageLocation, BridgeStorageSetup, BridgeStorageSetupRun,
    BridgeSync,
};
use bae_gpui_bae_kit_services::{app_cloud_providers, StorageFolderBrowser, StorageSetupRun};
#[cfg(feature = "oauth-providers")]
use bae_gpui_bae_kit_services::{
    StorageFolderListing, StorageFolderOperations, StorageFolderProvider,
};
use bae_gpui_bae_kit_store::UnansweredCount;

/// Storage setup with a provider: sign-in, folder choice and connecting the chosen location. coven
/// presents the sign-in and keeps the tokens. Or setup on this computer, which then keeps the
/// library.
///
/// A build without OAuth providers answers each call that needs one with the error for a provider
/// it cannot connect to.
pub trait CloudSyncSetup: Send + Sync + 'static {
    type Run: StorageSetupRun;

    /// Where the app offers to keep a library, in the order shown.
    fn providers(&self) -> Vec<BridgeCloudProvider>;
    fn sign_in(
        self: Arc<Self>,
        provider: BridgeCloudProvider,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Sign in again to the open library's provider, with the access its location needs, and
    /// reconnect that location under this device's name.
    fn sign_in_again(
        self: Arc<Self>,
        run: Arc<Self::Run>,
    ) -> impl Future<Output = Result<BridgeStorageSetup, BridgeError>> + Send + 'static;
    /// Connect a signed-in provider location, registering this device under its name.
    fn connect(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<Self::Run>,
    ) -> impl Future<Output = Result<BridgeStorageSetup, BridgeError>> + Send + 'static;
    /// Make this computer the one that keeps the library, and answer where the library then is.
    fn keep_library_here(
        self: Arc<Self>,
        run: Arc<Self::Run>,
    ) -> impl Future<Output = Result<BridgeStorageLocation, BridgeError>> + Send + 'static;
    fn one_drive_root(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeStorageFolder, BridgeError>> + Send + 'static;
    fn one_drive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> impl Future<Output = Result<Vec<BridgeStorageFolder>, BridgeError>> + Send + 'static;
    fn create_one_drive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        name: String,
    ) -> impl Future<Output = Result<BridgeStorageFolder, BridgeError>> + Send + 'static;
    fn dropbox_shared_folders(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Vec<BridgeStorageFolder>, BridgeError>> + Send + 'static;
    fn create_dropbox_shared_folder(
        self: Arc<Self>,
        name: String,
    ) -> impl Future<Output = Result<BridgeStorageFolder, BridgeError>> + Send + 'static;

    /// The folder choice for a provider, signing in and listing through these calls.
    fn folder_browser(
        self: Arc<Self>,
        provider: BridgeCloudProvider,
        count: UnansweredCount,
    ) -> Result<StorageFolderBrowser, BridgeError>
    where
        Self: Sized,
    {
        // Without OAuth providers no browser opens, so nothing counts its calls.
        #[cfg(not(feature = "oauth-providers"))]
        drop(count);
        match provider {
            #[cfg(feature = "oauth-providers")]
            BridgeCloudProvider::Dropbox => {
                Ok(StorageFolderBrowser::new(dropbox_operations(self), count))
            }
            #[cfg(feature = "oauth-providers")]
            BridgeCloudProvider::OneDrive => {
                Ok(StorageFolderBrowser::new(one_drive_operations(self), count))
            }
            provider => Err(unavailable(provider)),
        }
    }
}

#[cfg(feature = "oauth-providers")]
fn dropbox_operations(calls: Arc<impl CloudSyncSetup>) -> StorageFolderOperations {
    let sign_in = calls.clone();
    let list = calls.clone();
    let make = calls;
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
        make: Box::new(move |_, name| Box::pin(make.clone().create_dropbox_shared_folder(name))),
    }
}

#[cfg(feature = "oauth-providers")]
fn one_drive_operations(calls: Arc<impl CloudSyncSetup>) -> StorageFolderOperations {
    let sign_in = calls.clone();
    let children = calls.clone();
    let list = calls.clone();
    let make = calls;
    StorageFolderOperations {
        provider: StorageFolderProvider::OneDrive {
            children: Rc::new(move |folder| {
                Box::pin(children.clone().one_drive_folders(folder.location))
            }),
        },
        sign_in: Box::new(move |provider| Box::pin(sign_in.clone().sign_in(provider))),
        top: Box::new(move || {
            let list = list.clone();
            Box::pin(async move {
                let root = list.clone().one_drive_root().await?;
                let folders = list.one_drive_folders(root.location.clone()).await?;
                Ok(StorageFolderListing { path: vec![root], folders })
            })
        }),
        make: Box::new(move |parent, name| {
            let make = make.clone();
            Box::pin(async move {
                let parent = parent.expect("OneDrive folder creation starts inside a folder");
                make.create_one_drive_folder(parent.location, name).await
            })
        }),
    }
}

impl CloudSyncSetup for BridgeSync {
    type Run = BridgeStorageSetupRun;

    fn providers(&self) -> Vec<BridgeCloudProvider> {
        app_cloud_providers()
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
    async fn connect(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.setup_oauth_storage(location, Some(run)).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn connect(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        _run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        Err(unavailable(provider_of(&location)))
    }

    async fn keep_library_here(
        self: Arc<Self>,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageLocation, BridgeError> {
        BridgeSync::keep_library_here(self, Some(run)).await
    }

    #[cfg(feature = "oauth-providers")]
    async fn one_drive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        self.onedrive_root().await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn one_drive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        Err(unavailable(BridgeCloudProvider::OneDrive))
    }

    #[cfg(feature = "oauth-providers")]
    async fn one_drive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        self.onedrive_folders(parent).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn one_drive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        Err(unavailable(provider_of(&parent)))
    }

    #[cfg(feature = "oauth-providers")]
    async fn create_one_drive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        self.create_onedrive_folder(parent, name).await
    }

    #[cfg(not(feature = "oauth-providers"))]
    async fn create_one_drive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        _name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        Err(unavailable(provider_of(&parent)))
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

#[cfg(not(feature = "oauth-providers"))]
fn provider_of(location: &BridgeStorageLocation) -> BridgeCloudProvider {
    match location {
        BridgeStorageLocation::Dropbox { .. } => BridgeCloudProvider::Dropbox,
        BridgeStorageLocation::OneDrive { .. } => BridgeCloudProvider::OneDrive,
        BridgeStorageLocation::CloudKit { .. } => BridgeCloudProvider::CloudKit,
        BridgeStorageLocation::S3 { .. } => BridgeCloudProvider::S3,
        BridgeStorageLocation::OwnComputer { .. } => BridgeCloudProvider::OwnComputer,
        BridgeStorageLocation::StorageService => BridgeCloudProvider::StorageService,
    }
}
