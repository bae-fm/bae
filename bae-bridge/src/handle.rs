use crate::AppServices;
use bae_bridge_albums::{AlbumsServices, BridgeAlbums};
#[cfg(desktop)]
use bae_bridge_import::{BridgeImport, ImportServices};
use bae_bridge_people::{BridgePeople, PeopleServices};
use bae_bridge_settings::{BridgeSettings, SettingsServices};
use bae_bridge_transfers::{BridgeTransfers, TransfersServices};
use std::sync::PoisonError;
use tracing::info;

use crate::types::{BridgeList, BridgePagedList};
use bae_bridge_shared::{BridgeError, BridgeGallerySource};

#[derive(uniffi::Object)]
pub struct AppHandle {
    services: AppServices,
    albums: std::sync::Arc<AlbumsServices>,
    people: std::sync::Arc<PeopleServices>,
    settings: std::sync::Arc<SettingsServices>,
    transfers: std::sync::Arc<TransfersServices>,
    #[cfg(desktop)]
    import: std::sync::Arc<ImportServices>,
    /// The MCP and Subsonic servers over the library, which the settings
    /// object sets and watches.
    #[cfg(desktop)]
    servers: std::sync::Arc<bae_app_desktop::DesktopServices>,
    /// The open library the interfaces read.
    library: bae_app_base::OpenLibrary,
    /// The composition root's open library, which the handle closes or
    /// removes.
    root: root::RootLibrary,
    /// Where the handle's calls run, on the library's runtime.
    runtime: bae_bridge_shared::OperationRuntime,
    /// Where a bug in the handle's work with no caller to fail is reported.
    diagnostics: bae_diagnostics::Diagnostics,
    /// The host that opened the library: it retains the runtime that
    /// prepared coven and its session custody, and removes the library.
    host: std::sync::Arc<crate::BridgeHost>,
    session: Session,
}

mod base;
mod cloud_operations;
#[cfg(desktop)]
mod desktop;
mod fast_values;
mod live;
mod memory;
pub(crate) mod root;
mod subscriptions;

/// The runtime every task of an open library runs on, and whether the library
/// is still open on it. A library ends before its runtime does: closing the
/// handle, or releasing it, closes an open library on the runtime and only then
/// shuts the runtime down, so nothing of the library is left running for the
/// shutdown to cancel under it.
///
/// Every change to the state is one `mem::replace`, which can't panic
/// partway, so a poisoned lock leaves it whole and says nothing about it; a
/// released handle's `Drop` takes it, where a panic must not start.
struct Session(std::sync::Mutex<SessionState>);

enum SessionState {
    /// The library is open on the runtime, and in its host's record of open
    /// libraries while `record` is held.
    Open { runtime: tokio::runtime::Runtime, record: crate::OpenRecord },
    /// Removing the library deleted its store; only the runtime is left to end.
    Removed(tokio::runtime::Runtime),
    /// The runtime has ended.
    Ended,
}

/// What is left of a session once it has begun to end.
enum Ending {
    /// Close the open library on the runtime once the calls that found it
    /// open have ended, then end the runtime.
    Close { runtime: tokio::runtime::Runtime, calls: crate::OpenCalls },
    /// Removing the library deleted its store; only the runtime is left to end.
    Removed(tokio::runtime::Runtime),
    /// The runtime has ended.
    Ended,
}

impl SessionState {
    /// Begin to end the session. An open library leaves its host's record
    /// and its close is recorded there, under way until the returned close is
    /// dropped, so a call that names the store waits for it.
    fn ending(self) -> (Ending, Option<crate::CloseUnderWay>) {
        match self {
            Self::Open { runtime, record } => {
                let (under_way, calls) = record.close();
                (Ending::Close { runtime, calls }, Some(under_way))
            }
            Self::Removed(runtime) => (Ending::Removed(runtime), None),
            Self::Ended => (Ending::Ended, None),
        }
    }
}

type Closing = Result<(), bae_app_base::LibraryError>;

/// What closing a released handle's library is reported as.
const CLOSE_RELEASED: &str = "close the library its handle released";

/// What a close the app asked for is reported as.
const CLOSE: &str = "close the library";

impl Session {
    /// Close the open library with `closing` on its runtime, then shut the
    /// runtime down, waiting for every task on it to end. After a removal
    /// deleted the store only the runtime is left to end. A session that
    /// already ended fails. The steps after a failed one still run, so the
    /// library is closed either way: the error, which only a bug causes, is
    /// reported to `diagnostics` and returned for the caller to show.
    fn end(
        &self,
        closing: impl std::future::Future<Output = Closing>,
        diagnostics: &bae_diagnostics::Diagnostics,
    ) -> Closing {
        let state = std::mem::replace(
            &mut *self.0.lock().unwrap_or_else(PoisonError::into_inner),
            SessionState::Ended,
        );
        let (ending, under_way) = state.ending();
        let ended = end(ending, closing).unwrap_or_else(|| {
            Err(bae_app_base::LibraryError::Internal("the library is already closed".to_string()))
        });
        drop(under_way);
        if let Err(error) = &ended {
            diagnostics.report_failure(CLOSE, error);
        }
        ended
    }

    /// [`Self::end`] for a released handle, with no caller to hear a failure:
    /// the close's error is reported to `diagnostics` as the bug it is, and
    /// its panic, which the panic hook reported, is logged there. Released on a thread of a runtime — the last call on the
    /// handle ending on the app runtime — it can't wait there for work only
    /// a runtime can do, so a thread of its own ends the session, and the
    /// close stays under way in the host's record until that thread ends.
    #[expect(
        clippy::disallowed_methods,
        reason = "a released library closes on a thread of its own when the caller is on a runtime thread, which cannot drop the runtime: it asks whether it is on one, and the host waits on the thread"
    )]
    fn end_released(
        &self,
        closing: impl std::future::Future<Output = Closing> + Send + 'static,
        diagnostics: &bae_diagnostics::Diagnostics,
    ) {
        let state = std::mem::replace(
            &mut *self.0.lock().unwrap_or_else(PoisonError::into_inner),
            SessionState::Ended,
        );
        let (state, under_way) = state.ending();
        if matches!(state, Ending::Ended) {
            return;
        }
        let reporter = diagnostics.clone();
        let ending: Box<dyn FnOnce() + Send> = Box::new(move || {
            match bae_util::task_failure::caught_sync(CLOSE_RELEASED, || end(state, closing)) {
                Ok(None | Some(Ok(()))) => {}
                Ok(Some(Err(error))) => reporter.report_failure(CLOSE_RELEASED, &error),
                Err(panicked) => {
                    reporter.panicked(panicked);
                }
            }
        });
        if tokio::runtime::Handle::try_current().is_err() {
            ending();
            drop(under_way);
            return;
        }
        // The thread is handed the close once it has started, so a close
        // whose thread can't start is still here, not dropped with the
        // spawn's error.
        let (work_tx, work) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
        // The close under way moves into the thread, so it ends with the
        // thread, or with a thread that could not start, never with the close
        // forgotten below: a call waiting for it goes on and finds the store
        // still held.
        let started = diagnostics.spawn_thread_reported(
            "bae-library-close",
            move || {
                if let Ok(ending) = work.recv() {
                    ending();
                }
                drop(under_way);
            },
            // The close catches its own panic; the close under way drops as
            // a panic outside it unwinds, ending the close the record holds.
            |_| {},
        );
        let (unstarted, why) = match started {
            Ok(_) => match work_tx.send(ending) {
                Ok(()) => return,
                Err(unsent) => {
                    (unsent.0, "its thread ended before it was handed the close".to_string())
                }
            },
            Err(error) => (ending, format!("its thread could not start: {error}")),
        };
        // A runtime thread can neither run the close nor drop the runtime, so
        // the library stays open, owned by nothing, until the process exits;
        // opening it again finds its store held and says so.
        diagnostics.report_bug(CLOSE_RELEASED, &format!("the library was left open: {why}"));
        std::mem::forget(unstarted);
    }

    /// Record that removing the open library deleted its store.
    fn removed(&self) {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *state = match std::mem::replace(&mut *state, SessionState::Ended) {
            // The store is gone: the library leaves its host's record with no
            // close to wait for.
            SessionState::Open { runtime, record } => {
                drop(record);
                SessionState::Removed(runtime)
            }
            ended @ (SessionState::Removed(_) | SessionState::Ended) => ended,
        };
    }
}

/// See [`Session::end`]. After a removal, `closing` is dropped unrun once the
/// runtime has ended, so what it holds outlives the runtime's tasks.
fn end(ending: Ending, closing: impl std::future::Future<Output = Closing>) -> Option<Closing> {
    let (runtime, closed) = match ending {
        Ending::Close { runtime, calls } => {
            calls.wait();
            let closed = runtime.block_on(closing);
            (runtime, closed)
        }
        Ending::Removed(runtime) => {
            drop(runtime);
            drop(closing);
            return Some(Ok(()));
        }
        Ending::Ended => return None,
    };
    drop(runtime);
    Some(closed)
}

#[cfg(desktop)]
#[uniffi::export]
impl AppHandle {
    /// The calls Mac import makes on the open library.
    pub fn import(&self) -> std::sync::Arc<BridgeImport> {
        BridgeImport::new(self.import.clone(), self.library.clone(), self.runtime.clone())
    }

    /// The calls a release editor makes on the open library.
    pub fn editing(&self) -> std::sync::Arc<bae_bridge_editing::BridgeEditing> {
        bae_bridge_editing::BridgeEditing::new(self.library.clone(), self.runtime.clone())
    }
}

#[uniffi::export]
impl AppHandle {
    /// Library search for the open library.
    pub fn search(&self) -> std::sync::Arc<bae_bridge_search::BridgeSearch> {
        bae_bridge_search::BridgeSearch::new(self.library.clone(), self.runtime.clone())
    }

    /// The open library's player, queue, preview and casting.
    pub fn playback(&self) -> std::sync::Arc<bae_bridge_playback::BridgePlayback> {
        bae_bridge_playback::BridgePlayback::new(
            self.library.clone(),
            self.runtime.clone(),
            self.diagnostics.clone(),
        )
    }

    /// The open library's sync status and storage setup.
    pub fn sync(&self) -> std::sync::Arc<bae_bridge_sync::BridgeSync> {
        bae_bridge_sync::BridgeSync::new(self.library.clone(), self.runtime.clone())
    }

    /// The open library's playlist lists and page, and the calls that change them.
    pub fn playlists(&self) -> std::sync::Arc<bae_bridge_playlists::BridgePlaylists> {
        bae_bridge_playlists::BridgePlaylists::new(self.library.clone(), self.runtime.clone())
    }
}

impl AppHandle {
    /// Start the handle over the library `root` has open for `host`.
    /// `diagnostics` is where a panic in the handle's operations and its
    /// deliveries to the host is reported.
    pub(crate) fn start(
        root: root::RootLibrary,
        runtime: tokio::runtime::Runtime,
        diagnostics: bae_diagnostics::Diagnostics,
        host: std::sync::Arc<crate::BridgeHost>,
        record: crate::OpenRecord,
    ) -> Self {
        let library = root::open_library(&root).clone();
        let changes = library.store().undelivered_changes();
        let operations =
            bae_bridge_shared::OperationRuntime::new(runtime.handle().clone(), diagnostics.clone())
                .counting_calls(changes);
        Self {
            services: AppServices::new(library.clone()),
            albums: std::sync::Arc::new(AlbumsServices::new(library.clone())),
            people: std::sync::Arc::new(PeopleServices::new(library.clone())),
            settings: std::sync::Arc::new(SettingsServices::new(library.clone())),
            transfers: std::sync::Arc::new(TransfersServices::new(library.clone())),
            #[cfg(desktop)]
            import: std::sync::Arc::new(ImportServices::new(library.clone(), operations.clone())),
            #[cfg(desktop)]
            servers: root.servers().clone(),
            library,
            root,
            runtime: operations,
            diagnostics,
            session: Session(std::sync::Mutex::new(SessionState::Open { runtime, record })),
            host,
        }
    }

    /// Closing the library, as its runtime runs it: the composition root's
    /// close, each of its steps written to `steps` as it starts. It holds the
    /// host, whose runtime prepared the library's store, until the library has
    /// closed.
    fn closing(
        &self,
        steps: crate::screens::ClosingSteps,
    ) -> impl std::future::Future<Output = Closing> + Send + 'static {
        let root = self.root.clone();
        let host = self.host.clone();
        async move {
            let closed = root.close_reporting(&|step| steps.core(step)).await;
            drop(host);
            closed
        }
    }
}

/// A handle released without [`AppHandle::close_library`] closes its library
/// the same way, and a failure, which no caller hears, is reported as a bug.
/// A library that closes on a thread of its own is handed to the host, which
/// waits for it before opening or removing the library again.
impl Drop for AppHandle {
    fn drop(&mut self) {
        self.session.end_released(
            self.closing(crate::screens::ClosingFeed::new(None).steps()),
            &self.diagnostics,
        );
    }
}

#[uniffi::export]
impl AppHandle {
    /// The open library's album grid, browse lists, album pages and release details.
    pub fn albums(&self) -> std::sync::Arc<BridgeAlbums> {
        BridgeAlbums::new(self.albums.clone(), self.library.clone(), self.runtime.clone())
    }

    /// The open library's preferences, profile, people and devices, and the
    /// settings of the services beside it.
    pub fn settings(&self) -> std::sync::Arc<BridgeSettings> {
        BridgeSettings::new(
            self.settings.clone(),
            self.library.clone(),
            #[cfg(desktop)]
            self.servers.clone(),
            self.runtime.clone(),
        )
    }

    /// The open library's Storage Manager, transfer queues and saves.
    pub fn transfers(&self) -> std::sync::Arc<BridgeTransfers> {
        BridgeTransfers::new(self.transfers.clone(), self.library.clone(), self.runtime.clone())
    }

    /// The open library's people pages and artist pickers.
    pub fn people(&self) -> std::sync::Arc<BridgePeople> {
        BridgePeople::new(self.people.clone(), self.library.clone(), self.runtime.clone())
    }

    /// Close the library so nothing of this process holds its files: close it
    /// through the composition root, which stops each of its servers and
    /// services and closes the store, then shut the app runtime down, waiting for every task on it to end. After a removal deleted the
    /// store only the runtime is left to end. Releasing the handle does the
    /// same; closing it first is how a caller waits for it and hears a
    /// failure.
    ///
    /// Blocks until done, so it is called off the UI thread and never from the
    /// app runtime. Every later call on this handle fails. Each step the close
    /// runs is written to `closing`'s stream, when the app shows the close.
    /// The library is closed whether or not this fails: a failure is a bug,
    /// which core reports, and the caller tells the person something went
    /// wrong.
    pub fn close_library(
        &self,
        closing: Option<std::sync::Arc<crate::BridgeLibraryClosing>>,
    ) -> Result<(), BridgeError> {
        self.session.end(
            self.closing(crate::screens::ClosingFeed::new(closing).steps()),
            &self.diagnostics,
        )?;
        info!("Closed library");
        Ok(())
    }
}

/// In debug builds, how many changes of `handle`'s library's live queries
/// have yet to reach the screen reads that pull them, with the changes
/// playback has yet to write (`Store::undelivered_live_queries`): an
/// interaction test waits until it
/// reads zero before it reads the screen. A function, not a method, so that
/// the app's interface of the handle, which its fakes and wrappers
/// implement, has no call that a release build lacks.
#[cfg(debug_assertions)]
#[uniffi::export]
pub fn undelivered_live_query_changes(handle: std::sync::Arc<AppHandle>) -> u64 {
    handle.library.store().undelivered_live_queries() as u64
}

/// In debug builds, how much core still works on for `handle`'s library that
/// will change what the app sees without the app doing anything
/// (`Store::core_works`): its own work, what it does toward a value the app is
/// pulling, and the live queries a write changed whose reader waits. What waits
/// for the app to pull is not in this count, and is in
/// [`undelivered_live_query_changes`]. A function, not a method, for the reason
/// that one is.
#[cfg(debug_assertions)]
#[uniffi::export]
pub fn core_work_count(handle: std::sync::Arc<AppHandle>) -> u64 {
    handle.library.store().core_works() as u64
}

/// In debug builds, replace the keys of the person who has `handle`'s library
/// open, and return the restore code that carries the new ones: an interaction
/// test's second device calls it, so that the first device's copy can't send
/// and offers a restore. A function, not a method, for the reason
/// [`undelivered_live_query_changes`] is one.
#[cfg(debug_assertions)]
#[uniffi::export]
pub async fn replace_member_keys(handle: std::sync::Arc<AppHandle>) -> Result<String, BridgeError> {
    let membership = handle.library.membership().clone();
    handle
        .runtime
        .clone()
        .run("replace_member_keys", move || async move {
            Ok(membership.replace_member_keys().await.map_err(bae_app_base::LibraryError::from)?)
        })
        .await
}

#[cfg(test)]
#[path = "handle_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
mod session_tests;

#[cfg(test)]
mod config_subscription_tests;

#[cfg(test)]
mod device_storage_tests;

#[cfg(test)]
mod personal_tests;

#[cfg(test)]
mod sort_language_tests;

mod removal;
pub use removal::*;
