use std::{future::Future, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, DisplayName},
    strings::Strings,
    text, BridgeCloudProvider, BridgeError, BridgeStorageFailure, BridgeStorageFolder,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, EventEmitter, Task};

use crate::storage_failure::storage_failure;

type ProviderAnswer<V> = Pin<Box<dyn Future<Output = Result<V, BridgeError>>>>;

pub enum StorageFolderProvider {
    Dropbox,
    OneDrive {
        children: Rc<dyn Fn(BridgeStorageFolder) -> ProviderAnswer<Vec<BridgeStorageFolder>>>,
    },
}

impl StorageFolderProvider {
    fn cloud(&self) -> BridgeCloudProvider {
        match self {
            Self::Dropbox => BridgeCloudProvider::Dropbox,
            Self::OneDrive { .. } => BridgeCloudProvider::OneDrive,
        }
    }
}

pub struct StorageFolderOperations {
    pub provider: StorageFolderProvider,
    pub sign_in: Box<dyn Fn(BridgeCloudProvider) -> ProviderAnswer<()>>,
    pub top: Box<dyn Fn() -> ProviderAnswer<StorageFolderListing>>,
    pub make:
        Box<dyn Fn(Option<BridgeStorageFolder>, String) -> ProviderAnswer<BridgeStorageFolder>>,
}

pub struct StorageFolderListing {
    pub path: Vec<BridgeStorageFolder>,
    pub folders: Vec<BridgeStorageFolder>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum StorageFolderWork {
    SigningIn,
    Listing,
    MakingFolder(String),
}

impl StorageFolderWork {
    /// What the line over the bar says while the call runs.
    pub fn title(&self, provider: &StorageFolderProvider, strings: &Strings) -> String {
        let title = match (self, provider) {
            (Self::SigningIn, provider) => {
                let name = provider.cloud().display_name(strings).into_owned();
                text!(strings, Localizable, "Signing in to %@ in your browser…", name)
            }
            (Self::Listing, StorageFolderProvider::Dropbox) => {
                text!(strings, Localizable, "Reading your shared Dropbox folders…")
            }
            (Self::Listing, StorageFolderProvider::OneDrive { .. }) => {
                text!(strings, Localizable, "Reading the folders on your OneDrive…")
            }
            (Self::MakingFolder(name), StorageFolderProvider::Dropbox) => {
                text!(strings, Localizable, "Making and sharing the %@ folder…", name)
            }
            (Self::MakingFolder(name), StorageFolderProvider::OneDrive { .. }) => {
                text!(strings, Localizable, "Making the %@ folder…", name)
            }
        };
        title.into_owned()
    }
}

/// What a call's answer did to the folders the browser shows.
pub enum StorageFolderEvent {
    /// The browser shows a folder's list as the provider just gave it.
    Listed,
    /// The browser made the folder the person named, listed it last and chose it.
    MadeFolder,
    /// The provider refused the folder the person named.
    MakeFailed,
}

/// Why the last call stopped, which the browser says until the next call or setup.
pub enum StorageFolderProblem {
    /// The provider refused the name of a folder to make, which another folder has.
    NameTaken,
    /// Setup found that this folder holds other files.
    NotEmpty(BridgeStorageLocation),
    Failed(BridgeError),
}

pub struct StorageFolderBrowser {
    operations: StorageFolderOperations,
    count: UnansweredCount,
    task: Option<(StorageFolderWork, Task<()>)>,
    listing: Option<StorageFolderListing>,
    selected: Option<BridgeStorageFolder>,
    problem: Option<StorageFolderProblem>,
}

impl EventEmitter<StorageFolderEvent> for StorageFolderBrowser {}

impl StorageFolderBrowser {
    pub fn new(operations: StorageFolderOperations, count: UnansweredCount) -> Self {
        Self { operations, count, task: None, listing: None, selected: None, problem: None }
    }

    pub fn provider(&self) -> &StorageFolderProvider {
        &self.operations.provider
    }

    pub fn listing(&self) -> Option<&StorageFolderListing> {
        self.listing.as_ref()
    }

    pub fn selected(&self) -> Option<&BridgeStorageFolder> {
        self.selected.as_ref()
    }

    /// The chosen folder, unless setup found that it holds other files.
    pub fn target(&self) -> Option<&BridgeStorageFolder> {
        self.selected().filter(|folder| {
            !matches!(
                &self.problem,
                Some(StorageFolderProblem::NotEmpty(location)) if *location == folder.location
            )
        })
    }

    pub fn working(&self) -> Option<&StorageFolderWork> {
        self.task.as_ref().map(|(work, _)| work)
    }

    pub fn problem(&self) -> Option<&StorageFolderProblem> {
        self.problem.as_ref()
    }

    pub fn select(&mut self, folder: BridgeStorageFolder, cx: &mut Context<Self>) {
        self.selected = Some(folder);
        cx.notify();
    }

    pub fn sign_in(&mut self, cx: &mut Context<Self>) {
        let sign_in = (self.operations.sign_in)(self.operations.provider.cloud());
        self.run(
            StorageFolderWork::SigningIn,
            sign_in,
            |browser, (), cx| browser.look_again(cx),
            cx,
        );
    }

    pub fn look_again(&mut self, cx: &mut Context<Self>) {
        self.list(StorageFolderWork::Listing, (self.operations.top)(), cx);
    }

    pub fn open(&mut self, folder: BridgeStorageFolder, cx: &mut Context<Self>) {
        if let Some(listing) = &self.listing {
            let mut path = listing.path.clone();
            path.push(folder);
            self.open_path(path, cx);
        }
    }

    pub fn open_parent(&mut self, cx: &mut Context<Self>) {
        if let Some(listing) = &self.listing {
            if listing.path.len() > 1 {
                self.open_path(listing.path[..listing.path.len() - 1].to_vec(), cx);
            }
        }
    }

    fn open_path(&mut self, path: Vec<BridgeStorageFolder>, cx: &mut Context<Self>) {
        let StorageFolderProvider::OneDrive { children } = &self.operations.provider else {
            return;
        };
        let inside = children(path.last().expect("The browsed path names a folder").clone());
        self.list(
            StorageFolderWork::Listing,
            Box::pin(async move { Ok(StorageFolderListing { path, folders: inside.await? }) }),
            cx,
        );
    }

    fn list(
        &mut self,
        work: StorageFolderWork,
        operation: ProviderAnswer<StorageFolderListing>,
        cx: &mut Context<Self>,
    ) {
        self.run(
            work,
            operation,
            |browser, listing, cx| {
                browser.selected = None;
                browser.listing = Some(listing);
                cx.emit(StorageFolderEvent::Listed);
            },
            cx,
        );
    }

    /// Whether a folder named `name` can be made now: the name says something, and no call runs.
    pub fn can_create_folder(&self, name: &str) -> bool {
        !name.trim().is_empty() && self.task.is_none()
    }

    pub fn create_folder(&mut self, name: &str, cx: &mut Context<Self>) {
        let Some(listing) = &self.listing else { return };
        if !self.can_create_folder(name) {
            return;
        }
        let name = name.trim();
        let parent = match &self.operations.provider {
            StorageFolderProvider::Dropbox => None,
            StorageFolderProvider::OneDrive { .. } => listing.path.last().cloned(),
        };
        let create = (self.operations.make)(parent, name.to_owned());
        self.run(
            StorageFolderWork::MakingFolder(name.to_owned()),
            create,
            |browser, created, cx| {
                browser
                    .listing
                    .as_mut()
                    .expect("Making a folder requires a listing")
                    .folders
                    .push(created.clone());
                browser.selected = Some(created);
                cx.emit(StorageFolderEvent::MadeFolder);
            },
            cx,
        );
    }

    pub fn place(&mut self, error: &BridgeError, cx: &mut Context<Self>) -> bool {
        if matches!(storage_failure(error), Some(BridgeStorageFailure::OwnLocationRequired)) {
            if let Some(folder) = self.selected() {
                self.problem = Some(StorageFolderProblem::NotEmpty(folder.location.clone()));
                cx.notify();
                return true;
            }
        }
        false
    }

    /// Drop the reason as a setup starts, which is a later call than the one it is about.
    pub fn clear_problem(&mut self, cx: &mut Context<Self>) {
        if self.problem.take().is_some() {
            cx.notify();
        }
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.task.take().is_some() {
            cx.notify();
        }
    }

    fn run<V: 'static>(
        &mut self,
        work: StorageFolderWork,
        answer: ProviderAnswer<V>,
        apply: impl FnOnce(&mut Self, V, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.task.is_some() {
            return;
        }
        self.problem = None;
        let mut command = self.count.command();
        let task = cx.spawn(async move |owner, cx| {
            let answer = command.run(answer).await;
            owner.update_unless_released(cx, |browser, cx| {
                let making = matches!(browser.working(), Some(StorageFolderWork::MakingFolder(_)));
                browser.task = None;
                match answer {
                    Ok(value) => apply(browser, value, cx),
                    Err(error) if error.is_silent() => {}
                    Err(error)
                        if making
                            && matches!(
                                storage_failure(&error),
                                Some(BridgeStorageFailure::AlreadyExists)
                            ) =>
                    {
                        browser.problem = Some(StorageFolderProblem::NameTaken);
                        cx.emit(StorageFolderEvent::MakeFailed);
                    }
                    Err(error) => {
                        browser.problem = Some(StorageFolderProblem::Failed(error));
                        if making {
                            cx.emit(StorageFolderEvent::MakeFailed);
                        }
                    }
                }
                cx.notify();
            });
            drop(command);
        });
        self.task = Some((work, task));
        cx.notify();
    }
}
