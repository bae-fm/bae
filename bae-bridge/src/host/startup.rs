//! Starting the app, and opening a library from a list. Core finds the
//! library, finishes a reset or restore of it that stopped partway and opens
//! it, and the app shows the answer.

use std::sync::Arc;

use super::BridgeHost;
#[cfg(feature = "test-hooks")]
use super::HOST_LOCK;
use crate::screens::{SetupFeed, SetupSteps};
use crate::types::{BridgeOpened, BridgeStartWork, BridgeStartup, BridgeStartupAnswer};
use crate::{AppHandle, BridgeLibraryLoading, BridgeUnfinishedRemoval};
use bae_app_base::{
    LibraryOpener, LibrarySource, LibraryStart, OpenFailure, OpenOutcome, RestoreFromCodeError,
    StartWork, StartupAnswer,
};
use bae_bridge_shared::{
    BridgeCancellation, BridgeError, BridgeOpenError, BridgeStoredAt, SetupStateWriter,
};
use bae_diagnostics::{AppStartFailureKind, TelemetryEvent};
use bae_util::error_text::CauseChain;

/// How one call of the app opens a library on this host, writing what it does
/// into the app's [`BridgeLibraryLoading`].
struct HostOpener {
    host: Arc<BridgeHost>,
    restore_playback: bool,
    loading: Arc<BridgeLibraryLoading>,
    work: SetupStateWriter<BridgeStartWork>,
    steps: SetupSteps,
}

impl LibraryOpener for HostOpener {
    type Library = Arc<AppHandle>;

    fn working(&self, work: StartWork) {
        self.work.say(BridgeStartWork::from_core(work));
    }

    fn finishing(&self, status: bae_app_base::BootstrapStatus, cancellable: bool) {
        self.steps.bootstrap(status, cancellable);
    }

    fn builder(&self) -> coven::CovenBuilder {
        self.host.library_builder()
    }

    fn open(&self, store: coven::StoreId) -> Result<Self::Library, OpenFailure> {
        self.host.wait_for_closing(store);
        let library = self.host.registered(store.to_string(), &self.loading.opening());
        #[cfg(feature = "test-hooks")]
        if let Some(path) = self.host.take_test_fixture() {
            let source = LibrarySource::Fixture { path, library };
            return self.host.open(source, self.restore_playback);
        }
        self.host.open(LibrarySource::Registered(library), self.restore_playback)
    }

    fn open_finished(&self, store: coven::CovenHandle) -> Result<Self::Library, OpenFailure> {
        // The finishing's last step is over, and the open of a store that is
        // already open counts none.
        self.steps.clear();
        self.host.open(LibrarySource::Prepared(store), self.restore_playback)
    }
}

impl BridgeHost {
    /// Core's start of this host for one call of the app, which `cancel`
    /// stops.
    fn library_start(
        self: &Arc<Self>,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancel: tokio::sync::watch::Receiver<bool>,
    ) -> LibraryStart<HostOpener> {
        LibraryStart {
            app_dir: self.app_dir.clone(),
            coven: self.coven.clone(),
            diagnostics: self.diagnostics.clone(),
            opener: Arc::new(HostOpener {
                host: Arc::clone(self),
                restore_playback,
                work: loading.work(),
                steps: SetupFeed::new(Some(loading.setup())).steps(),
                loading,
            }),
            cancel,
        }
    }

    /// What opening a library came to, as the app reads it. A library that
    /// did not open ships `app_start_failed`, except when the person cancelled
    /// finishing its reset or restore. The failure is logged here, since an app
    /// that dropped the call reads no answer.
    fn opened(
        &self,
        outcome: OpenOutcome<Arc<AppHandle>>,
    ) -> Result<BridgeOpened, BridgeOpenError> {
        match outcome {
            OpenOutcome::Opened { library, warning } => {
                Ok(BridgeOpened { library, warning: warning.map(finishing_error) })
            }
            OpenOutcome::ResetUnfinished { from, error } => {
                self.finishing_failed(&error);
                Err(BridgeOpenError::ResetUnfinished {
                    from: BridgeStoredAt::from_core(from),
                    error: finishing_error(error),
                })
            }
            OpenOutcome::RestoreUnfinished(error) => {
                self.finishing_failed(&error);
                Err(BridgeOpenError::RestoreUnfinished { error: finishing_error(error) })
            }
            OpenOutcome::Failed(failure) => {
                tracing::error!("a library did not open: {}", CauseChain(failure.error()));
                Err(self.open_failed(failure))
            }
        }
    }

    fn finishing_failed(&self, error: &RestoreFromCodeError) {
        if !matches!(error, RestoreFromCodeError::Cancelled) {
            tracing::error!(
                "finishing a library's reset or restore stopped: {}",
                CauseChain(error)
            );
            self.diagnostics.event(TelemetryEvent::AppStartFailed {
                kind: AppStartFailureKind::ReplacementUnfinished,
            });
        }
    }
}

/// Why finishing a reset or a restore stopped, as the app shows it.
fn finishing_error(error: RestoreFromCodeError) -> BridgeError {
    let category = error.category();
    match error {
        RestoreFromCodeError::Cancelled => BridgeError::Cancelled,
        RestoreFromCodeError::Restore(error) => {
            BridgeError::categorized(category, &bae_diagnostics::ByCause(&error))
        }
    }
}

fn unfinished_removal(removal: &bae_app_base::UnfinishedRemoval) -> BridgeUnfinishedRemoval {
    BridgeUnfinishedRemoval::new(
        BridgeError::diagnostic(
            bae_bridge_shared::BridgeErrorCategory::from_core(removal.category()),
            removal,
        ),
        removal.files_remain(),
    )
}

#[uniffi::export(async_runtime = "tokio")]
impl BridgeHost {
    /// Start the app: find this device's unfinished removals and libraries,
    /// finish a reset or restore of the first library that stopped partway,
    /// open it, and answer what the app shows. `loading` says meanwhile which
    /// of these runs, with its steps. `cancellation` stops finishing a
    /// restore, whose answer is then `RestoreUnfinished`. Dropping the call
    /// cancels nothing: coven would give up the restore, which has to stay for
    /// the next start when the app quits.
    pub async fn start_app(
        self: Arc<Self>,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeStartup, BridgeError> {
        let cancel = cancellation.signal();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "start bae", move || async move {
                let start = self.library_start(restore_playback, loading, cancel);
                #[cfg(feature = "test-hooks")]
                self.create_test_library().await?;
                let bae_app_base::Startup { not_removed, answer } = start.start().await;
                let answer = match answer {
                    StartupAnswer::RemovalUnfinished(removal) => {
                        BridgeStartupAnswer::RemovalUnfinished {
                            removal: unfinished_removal(&removal),
                        }
                    }
                    StartupAnswer::LibrariesNotFound(error) => {
                        BridgeStartupAnswer::LibrariesNotFound { error: error.into() }
                    }
                    StartupAnswer::NoLibrary => BridgeStartupAnswer::NoLibrary,
                    StartupAnswer::Unreadable { store, error } => BridgeStartupAnswer::Unreadable {
                        library_id: store.to_string(),
                        error: BridgeError::from_core(error),
                    },
                    StartupAnswer::Library { store, opened } => match self.opened(opened) {
                        Ok(opened) => {
                            BridgeStartupAnswer::Opened { library_id: store.to_string(), opened }
                        }
                        Err(error) => {
                            BridgeStartupAnswer::NotOpened { library_id: store.to_string(), error }
                        }
                    },
                };
                Ok(BridgeStartup {
                    answer,
                    not_removed: not_removed.as_ref().map(unfinished_removal),
                })
            })
            .await
    }

    /// Open the library `library_id` from a list, finishing a reset or restore
    /// of it that stopped partway first, as [`Self::start_app`] does.
    pub async fn open_library(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeOpened, BridgeOpenError> {
        let store = super::registered_store(&library_id)?;
        let cancel = cancellation.signal();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "open a library", move || async move {
                let start = self.library_start(restore_playback, loading, cancel);
                Ok(self.opened(start.open(store).await))
            })
            .await
            .unwrap_or_else(|error| Err(BridgeOpenError::Failed { error }))
    }

    /// Finish the reset of `library_id` that stopped partway, once the
    /// provider refused the Dropbox or OneDrive sign-in core kept for it: sign
    /// in again, finish the reset, then open the library. `cancellation` stops
    /// the sign-in: a reset under way goes on.
    pub async fn finish_reset_signed_in(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeOpened, BridgeOpenError> {
        let store = super::registered_store(&library_id)?;
        let cancel = cancellation.signal();
        self.operations
            .clone()
            .run_to_completion(
                self.clone(),
                "sign in again and finish the reset",
                move || async move {
                    self.closed(store).await?;
                    let start = self.library_start(restore_playback, loading, cancel);
                    Ok(self.opened(start.finish_reset_signed_in(store).await))
                },
            )
            .await
            .unwrap_or_else(|error| Err(BridgeOpenError::Failed { error }))
    }
}

/// What a UI test's launch starts the app with.
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTestLaunch {
    /// The library that the launch creates on a device with none.
    pub first_library: BridgeTestLibrary,
    /// The fixture that the launch's first open of a library writes into it.
    pub fixture_path: Option<String>,
}

/// The library a UI test's launch creates.
#[cfg(feature = "test-hooks")]
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTestLibrary {
    /// None takes a generated name.
    pub name: Option<String>,
    pub creator_name: String,
    pub device_name: String,
}

#[cfg(feature = "test-hooks")]
#[uniffi::export]
impl BridgeHost {
    /// Start this host's app as the UI test of `launch` needs it: the first
    /// `start_app` creates the launch's library on a device with none, and the
    /// first open of a library writes the launch's fixture into it.
    pub fn set_test_launch(&self, launch: BridgeTestLaunch) {
        *self.test_launch.lock().expect(HOST_LOCK) = TestLaunch {
            first_library: Some(launch.first_library),
            fixture: launch.fixture_path.map(std::path::PathBuf::from),
        };
    }
}

/// What a UI test's launch has still to do on this host.
#[cfg(feature = "test-hooks")]
#[derive(Default)]
pub(super) struct TestLaunch {
    /// The library that the next `start_app` creates on a device with none.
    first_library: Option<BridgeTestLibrary>,
    /// The fixture that the next open of a library writes into it.
    fixture: Option<std::path::PathBuf>,
}

#[cfg(feature = "test-hooks")]
impl BridgeHost {
    /// Create the test launch's library on a device with none, the first time
    /// the app starts, and close it again, so that the open by id writes the
    /// fixture into it.
    async fn create_test_library(self: &Arc<Self>) -> Result<(), BridgeError> {
        let first = self.test_launch.lock().expect(HOST_LOCK).first_library.take();
        let Some(BridgeTestLibrary { name, creator_name, device_name }) = first else {
            return Ok(());
        };
        if self.read_libraries(None).await?.listing.has_libraries {
            return Ok(());
        }
        let setup = crate::BridgeLibrarySetup::new(self.clone());
        self.clone().create_library(name, creator_name, device_name, setup).await?;
        Ok(())
    }

    /// The test launch's fixture, the first time an open asks for it.
    fn take_test_fixture(&self) -> Option<std::path::PathBuf> {
        self.test_launch.lock().expect(HOST_LOCK).fixture.take()
    }
}

#[cfg(test)]
#[path = "startup_tests.rs"]
mod tests;
