//! Starting bae, and opening a library from a list. Startup finds this
//! device's unfinished removals and libraries and opens the first library.
//! Opening a library whose reset or restore stopped partway finishes that
//! reset or restore first, then opens what it loaded. Each answer names the
//! screen the app shows.

use std::sync::Arc;

use bae_app_dir::LibraryState;
use bae_diagnostics::Diagnostics;
use bae_sync_status::StoredAt;
use tokio::sync::watch;

use crate::{
    BootstrapError, BootstrapStatus, LibraryError, OpenFailure, RestoreFromCodeError,
    UnfinishedRemoval,
};

/// What [`LibraryStart`] is doing, for the app to pick the screen that shows
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartWork {
    /// Reading the unfinished removals and the libraries on this device.
    FindingLibraries,
    Opening,
    /// Finishing a reset of this device's copy, which loads the library from
    /// there.
    FinishingReset(StoredAt),
    /// Finishing a restore of this device's copy of the library.
    FinishingRestore(coven::StoreId),
}

/// How [`LibraryStart`] opens a library through the app's composition root,
/// and where it says what it is doing.
pub trait LibraryOpener: Send + Sync + 'static {
    /// The open library as the app holds it.
    type Library: Send + 'static;

    /// The work that runs from now.
    fn working(&self, work: StartWork);

    /// Where finishing a reset or a restore stands, and whether a cancel can
    /// still stop it.
    fn finishing(&self, status: BootstrapStatus, cancellable: bool);

    /// The builder that finishes a reset or a restore.
    fn builder(&self) -> coven::CovenBuilder;

    /// Open the registered library `store`, once an earlier session of it has
    /// closed. Blocks, so it runs off any async runtime.
    fn open(&self, store: coven::StoreId) -> Result<Self::Library, OpenFailure>;

    /// Open the library on `store`, which finishing a reset or a restore left
    /// open. Blocks, as [`Self::open`] does.
    fn open_finished(&self, store: coven::CovenHandle) -> Result<Self::Library, OpenFailure>;
}

/// What bae shows once it started.
#[derive(Debug)]
pub struct Startup<T> {
    /// The removals that stopped before coven deleted the store, which this
    /// startup found and told of once: their libraries are still on this
    /// device.
    pub not_removed: Option<UnfinishedRemoval>,
    pub answer: StartupAnswer<T>,
}

#[derive(Debug)]
pub enum StartupAnswer<T> {
    /// A removal has files left to delete, and bae opens no library until it
    /// finishes.
    RemovalUnfinished(UnfinishedRemoval),
    /// The unfinished removals or the libraries on this device can't be read.
    LibrariesNotFound(LibraryError),
    /// This device has no library, or none whose name can be read.
    NoLibrary,
    /// The first library's settings can't be read, so it can't open.
    Unreadable { store: coven::StoreId, error: bae_diagnostics::UiError },
    /// What opening the first library came to.
    Library { store: coven::StoreId, opened: OpenOutcome<T> },
}

/// What opening a library came to, its unfinished reset or restore finished
/// first.
#[derive(Debug)]
pub enum OpenOutcome<T> {
    /// The library opened. `warning` is what failed after the finished reset
    /// or restore put the library in place.
    Opened { library: T, warning: Option<RestoreFromCodeError> },
    /// A reset of this device's copy is unfinished: finishing it failed, or a
    /// cancel gave up the sign-in before it.
    ResetUnfinished { from: StoredAt, error: RestoreFromCodeError },
    /// A restore of this device's copy failed or was cancelled while bae
    /// finished it; the person's current restore code restores the library.
    RestoreUnfinished(RestoreFromCodeError),
    /// The library did not open, and bae has no reset or restore of it to
    /// finish.
    Failed(OpenFailure),
}

/// Starts bae and opens its libraries on one device.
pub struct LibraryStart<O> {
    app_dir: bae_app_dir::AppDir,
    coven: coven::Coven,
    diagnostics: Diagnostics,
    opener: Arc<O>,
    cancel: watch::Receiver<bool>,
}

impl<O: LibraryOpener> LibraryStart<O> {
    /// The start of the libraries of `app_dir` through `opener`. `cancel` turns
    /// true once the person cancels, or the app replaces this call with another.
    /// It stops finishing a restore, and the sign-in before finishing a reset.
    pub fn new(
        app_dir: bae_app_dir::AppDir,
        coven: coven::Coven,
        diagnostics: Diagnostics,
        opener: Arc<O>,
        cancel: watch::Receiver<bool>,
    ) -> Self {
        Self { app_dir, coven, diagnostics, opener, cancel }
    }

    /// Find this device's unfinished removals and libraries, and open the
    /// first library whose name can be read.
    pub async fn start(&self) -> Startup<O::Library> {
        self.opener.working(StartWork::FindingLibraries);
        let found = UnfinishedRemoval::find(&self.app_dir, &self.coven, &self.diagnostics).await;
        let not_removed = match found {
            Ok(Some(removal)) if removal.files_remain() => {
                let answer = StartupAnswer::RemovalUnfinished(removal);
                return Startup { not_removed: None, answer };
            }
            Ok(removal) => removal,
            Err(error) => {
                let answer = StartupAnswer::LibrariesNotFound(error);
                return Startup { not_removed: None, answer };
            }
        };
        Startup { not_removed, answer: self.open_first().await }
    }

    /// Open the first library on this device whose name can be read.
    async fn open_first(&self) -> StartupAnswer<O::Library> {
        let listing = match self.app_dir.discover_libraries(&self.coven, &self.diagnostics).await {
            Ok(listing) => listing,
            Err(error) => return StartupAnswer::LibrariesNotFound(error.into()),
        };
        for library in listing.libraries {
            let store = match bae_app_dir::parse_library_id(&library.id) {
                Ok(store) => store,
                Err(error) => return StartupAnswer::LibrariesNotFound(error.into()),
            };
            return match library.state {
                // It offers no open, so bae passes over it.
                LibraryState::NameUnreadable => continue,
                LibraryState::Unreadable(error) => StartupAnswer::Unreadable { store, error },
                LibraryState::Openable(_)
                | LibraryState::ResetUnfinished(_)
                | LibraryState::RestoreUnfinished
                | LibraryState::DeletionUnfinished => {
                    StartupAnswer::Library { store, opened: self.open(store).await }
                }
            };
        }
        StartupAnswer::NoLibrary
    }

    /// Open the library `store`. When a reset or a restore of it stopped
    /// partway, finish that from what coven kept on this device, then open the
    /// library it loaded.
    pub async fn open(&self, store: coven::StoreId) -> OpenOutcome<O::Library> {
        self.opener.working(StartWork::Opening);
        match self.blocking(move |opener| opener.open(store)).await {
            Ok(library) => OpenOutcome::Opened { library, warning: None },
            Err(OpenFailure::ResetUnfinished { from, .. }) => {
                self.finish(store, Finishing::Reset { from, sign_in: false }).await
            }
            Err(OpenFailure::Failed(BootstrapError::ReplacementUnfinished(
                coven::ReplacedBy::Restore,
            ))) => self.finish(store, Finishing::Restore).await,
            Err(failure) => OpenOutcome::Failed(failure),
        }
    }

    /// Finish the reset of `store` once the provider refused the Dropbox or
    /// OneDrive sign-in coven kept: sign in again, finish the reset, then open
    /// the library it loaded.
    pub async fn finish_reset_signed_in(&self, store: coven::StoreId) -> OpenOutcome<O::Library> {
        match crate::opening::stored_at(&self.app_dir, &self.coven.store_dir(&store)).await {
            Ok(Some(from)) => self.finish(store, Finishing::Reset { from, sign_in: true }).await,
            Ok(None) => OpenOutcome::Failed(
                BootstrapError::Config("a library kept on this device only has no reset".into())
                    .into(),
            ),
            Err(error) => OpenOutcome::Failed(error.into()),
        }
    }

    /// Finish `finishing` of `store`, then open the library it loaded.
    async fn finish(&self, store: coven::StoreId, finishing: Finishing) -> OpenOutcome<O::Library> {
        self.opener.working(finishing.work(store));
        let (handle, warning) = match self.finished(store, &finishing).await {
            Ok(finished) => finished,
            Err(error) => return finishing.stopped(error),
        };
        self.opener.working(StartWork::Opening);
        match self.blocking(move |opener| opener.open_finished(handle)).await {
            Ok(library) => OpenOutcome::Opened { library, warning },
            Err(failure) => OpenOutcome::Failed(failure),
        }
    }

    /// The open handle that `finishing` of `store` left, with what failed once
    /// the library was in place.
    async fn finished(
        &self,
        store: coven::StoreId,
        finishing: &Finishing,
    ) -> Result<(coven::CovenHandle, Option<RestoreFromCodeError>), RestoreFromCodeError> {
        // A cancel that came while the library opened asks for no finishing,
        // and coven would give up a restore it finds cancelled.
        if *self.cancel.borrow() {
            return Err(RestoreFromCodeError::Cancelled);
        }
        let builder = self.opener.builder();
        let finished = match finishing {
            Finishing::Reset { sign_in: true, .. } => {
                let status = |status: BootstrapStatus| {
                    let cancellable = crate::reset_cancellable(&status);
                    self.opener.finishing(status, cancellable);
                };
                crate::finish_reset_signed_in(
                    &self.coven,
                    builder,
                    store,
                    status,
                    &self.cancel,
                    &self.diagnostics,
                )
                .await
            }
            Finishing::Reset { sign_in: false, .. } | Finishing::Restore => {
                let cancellable = crate::replacement_cancellable(finishing.by());
                crate::resume_replacement(
                    builder,
                    store,
                    |status| self.opener.finishing(status.into(), cancellable),
                    &self.cancel,
                    &self.diagnostics,
                )
                .await
            }
        };
        match finished {
            Ok(handle) => Ok((handle, None)),
            Err(RestoreFromCodeError::Restore(error)) => match *error {
                coven::BootstrapError::Published { handle, source } => {
                    tracing::warn!(
                        "the finished library is published and open, after a failure: {}",
                        bae_util::error_text::CauseChain(&*source)
                    );
                    Ok((handle, Some(RestoreFromCodeError::Restore(source))))
                }
                error => Err(RestoreFromCodeError::Restore(Box::new(error))),
            },
            Err(error @ RestoreFromCodeError::Cancelled) => Err(error),
        }
    }

    /// Run `open` on the opener, off the async runtime.
    async fn blocking(
        &self,
        open: impl FnOnce(&O) -> Result<O::Library, OpenFailure> + Send + 'static,
    ) -> Result<O::Library, OpenFailure> {
        let opener = Arc::clone(&self.opener);
        self.diagnostics
            .blocking("open a library", move || open(&opener))
            .await
            .unwrap_or_else(|failed| Err(BootstrapError::Internal(failed.to_string()).into()))
    }
}

/// The reset or restore that [`LibraryStart`] finishes.
enum Finishing {
    /// A reset, which loads the library `from` where it is stored. `sign_in`
    /// says that the person signs in to the library's provider again first.
    Reset {
        from: StoredAt,
        sign_in: bool,
    },
    Restore,
}

impl Finishing {
    fn by(&self) -> coven::ReplacedBy {
        match self {
            Self::Reset { .. } => coven::ReplacedBy::Reset,
            Self::Restore => coven::ReplacedBy::Restore,
        }
    }

    fn work(&self, store: coven::StoreId) -> StartWork {
        match self {
            Self::Reset { from, .. } => StartWork::FinishingReset(from.clone()),
            Self::Restore => StartWork::FinishingRestore(store),
        }
    }

    /// The answer when `error` stopped the finishing.
    fn stopped<T>(self, error: RestoreFromCodeError) -> OpenOutcome<T> {
        match self {
            Self::Reset { from, .. } => OpenOutcome::ResetUnfinished { from, error },
            Self::Restore => OpenOutcome::RestoreUnfinished(error),
        }
    }
}
