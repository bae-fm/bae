//! The computer's side of a library that it keeps: the setup that makes it the
//! keeping computer, and, while the library is open, the server that the
//! library's other devices connect to.

use std::path::PathBuf;
use std::sync::Arc;

use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_networks::{NetworkChoice, NetworkLister};
use bae_store::live_query::{
    BugSinkRef, IntoLiveSource, LiveQueryError, LiveSource, LiveValues, NextValue, ReadDelivery,
    UndeliveredChanges,
};
use bae_store::{DbError, StorageSetupSteps, Store};
use bae_sync_status::{KeepingHere, SetupCallError, SyncStatus};
use bae_util::server::RETRY_EVERY;
use tokio::sync::{watch, Notify};
use tokio_util::sync::CancellationToken;
use tracing::warn;

use crate::local_network::LocalNetwork;
use crate::preferences::{
    PreferencesFile, ServedNetwork, ServingPreferences, ServingPreferencesError,
};
use crate::serving::{Discovery, NotRunning, Server, ServingStatus, Wanted};

/// The library as the computer that keeps it shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptHere {
    /// The person's choices. With preferences that bae can't read, these are
    /// the defaults, and the status says why no device can connect.
    pub preferences: ServingPreferences,
    /// The networks to choose from, by interface: those with an address, and
    /// the one chosen even when it has none.
    pub networks: Vec<NetworkChoice>,
    pub status: ServingStatus,
    pub discovery: Discovery,
}

/// Why this computer didn't come to keep the library.
#[derive(Debug, thiserror::Error)]
pub enum KeepError {
    /// Its serving preferences could not be written, so nothing was set up.
    #[error("couldn't save how this computer serves the library: {0}")]
    Preferences(#[from] ServingPreferencesError),
    #[error(transparent)]
    Setup(#[from] SetupCallError),
}

type Read = Result<ServingPreferences, ServingPreferencesError>;

/// Keeps the open library on this computer, where it does. Each open library
/// of a desktop has one, started and shut down by the composition root, which
/// does nothing while the library is elsewhere.
#[derive(Clone)]
pub struct Keeping {
    shared: Arc<Shared>,
}

struct Shared {
    store: Store,
    sync_status: SyncStatus,
    file: PreferencesFile,
    /// Held while a setting changes, so that two changes don't undo each
    /// other.
    changing: tokio::sync::Mutex<()>,
    /// The preferences as their file was last read or written.
    preferences: watch::Sender<Read>,
    /// How the library is kept here, once the server has first settled: none
    /// while it is elsewhere.
    shown: watch::Sender<Option<Option<KeptHere>>>,
    /// Asks the server's task to look at everything again.
    again: Notify,
    /// Cancelled as the server's task ends, whatever ended it.
    ended: CancellationToken,
    tasks: OwnedTasks,
}

impl Keeping {
    /// Serve the library of `store` while this computer keeps it, by the
    /// preferences in the file at `preferences`. Returns once the server has
    /// settled, so that the library opens with devices able to connect, or
    /// with why they can't.
    pub async fn start(
        store: Store,
        sync_status: SyncStatus,
        preferences: PathBuf,
        networks: Arc<NetworkLister>,
        local_network: LocalNetwork,
        runtime: tokio::runtime::Handle,
        diagnostics: Diagnostics,
    ) -> Self {
        let file = PreferencesFile::new(preferences, diagnostics.clone());
        let tasks = OwnedTasks::new(diagnostics.clone(), runtime, CancellationToken::new());
        let keeping = Self {
            shared: Arc::new(Shared {
                preferences: watch::Sender::new(file.read().await),
                store: store.clone(),
                sync_status: sync_status.clone(),
                file,
                changing: tokio::sync::Mutex::new(()),
                shown: watch::Sender::new(None),
                again: Notify::new(),
                ended: CancellationToken::new(),
                tasks,
            }),
        };
        let here = LiveValues::new(
            sync_status.follow_keeping_here(),
            keeping.shared.tasks.stop_token(),
            diagnostics.bug_sink(),
            store.undelivered_changes(),
        );
        let front = local_network.front();
        let server =
            Server::new(store, sync_status, networks.clone(), local_network, diagnostics.clone());
        let served = keeping.shared.clone();
        let failed = keeping.shared.clone();
        keeping
            .shared
            .tasks
            .spawn_to_end(
                "serve the library that this computer keeps",
                serve(served, here, front, server, networks),
                // The panic hook reported it. Nothing brings the server in line
                // from here on, so the page says that it failed.
                move |bug| {
                    failed.shown.send_modify(|shown| {
                        if let Some(Some(kept)) = shown {
                            let detail = bug.to_string();
                            kept.status = ServingStatus::NotRunning(NotRunning::Failed { detail });
                            kept.discovery = Discovery::Nowhere;
                        } else {
                            *shown = Some(None);
                        }
                    });
                },
            )
            .expect("a set just made takes tasks");
        keeping.settled(|_| true).await;
        keeping
    }

    /// Make this computer the one that keeps the library, telling `steps` each
    /// step coven runs, and serve it. Returns once the server has settled, so
    /// that a code made from now on has the computer's addresses; the setup
    /// stands when it can't serve, and the page says why.
    pub async fn keep_library(
        &self,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageSetup, KeepError> {
        // Before the setup, whose end makes this computer the keeping one: one
        // that stops partway leaves a file that says nothing alone.
        let _changing = self.shared.changing.lock().await;
        let first = self.shared.file.write_first().await?;
        self.read_preferences().await;
        match self.shared.sync_status.keep_on_this_computer(steps).await {
            Ok(mut setup) => {
                self.settled(Option::is_some).await;
                // The setup's own code was made before the server told coven
                // where it is.
                match self.shared.store.generate_restore_code().await {
                    Ok(code) => setup.restore_code = coven::SecretText::new(code),
                    Err(error) => warn!("the setup's code has no address: {error}"),
                }
                Ok(setup)
            }
            Err(error) => {
                if first && !self.setup_goes_on().await {
                    if let Err(error) = self.shared.file.delete().await {
                        warn!("the serving preferences of a failed setup are left: {error}");
                    }
                }
                Err(error.into())
            }
        }
    }

    /// Whether the library may still come to be kept here after a setup call
    /// that failed: coven finishes one past its point of no return.
    async fn setup_goes_on(&self) -> bool {
        let running = self.shared.sync_status.storage_setup_running().await;
        let set_up = self.shared.store.storage_config().await;
        match (running, set_up) {
            (Ok(running), Ok(storage)) => running || storage.is_some(),
            // Unknown, so the file stays for one that does.
            _ => true,
        }
    }

    /// Serve on `network`.
    pub async fn set_network(&self, network: ServedNetwork) -> Result<(), ServingPreferencesError> {
        self.change(|preferences| preferences.network = network).await
    }

    /// Listen on `port`.
    pub async fn set_port(&self, port: u16) -> Result<(), ServingPreferencesError> {
        if port == 0 {
            return Err(ServingPreferencesError::NoPort);
        }
        self.change(|preferences| preferences.port = port).await
    }

    /// Tell devices that they reach this computer at `address` from away, as
    /// the person typed it; an empty one takes the address back.
    pub async fn set_external(&self, address: &str) -> Result<(), ServingPreferencesError> {
        let external = match address.trim() {
            "" => None,
            text => Some(text.parse()?),
        };
        self.change(|preferences| preferences.external = external).await
    }

    /// Save a change to the preferences, which the server then follows. Over
    /// ones bae can't read, the change starts from the defaults, which is what
    /// the page shows.
    async fn change(
        &self,
        change: impl FnOnce(&mut ServingPreferences),
    ) -> Result<(), ServingPreferencesError> {
        let _changing = self.shared.changing.lock().await;
        let mut preferences = self.shared.preferences.borrow().clone().unwrap_or_default();
        change(&mut preferences);
        self.shared.file.write(preferences.clone()).await?;
        self.shared.preferences.send_modify(|read| *read = Ok(preferences));
        Ok(())
    }

    async fn read_preferences(&self) {
        let now = self.shared.file.read().await;
        self.shared.preferences.send_modify(|read| *read = now);
    }

    /// The person asks for another try of what failed, serving or announcing.
    pub async fn try_again(&self) {
        let _changing = self.shared.changing.lock().await;
        if self.shared.preferences.borrow().is_err() {
            self.read_preferences().await;
        }
        self.shared.again.notify_one();
    }

    /// An address on this computer came, changed or went.
    pub fn networks_changed(&self) {
        self.shared.again.notify_one();
    }

    /// How the library is kept here, now and as it changes: none while it is
    /// elsewhere.
    pub fn watch(&self) -> KeptHereWatch {
        KeptHereWatch { shown: self.shared.shown.subscribe(), told: None }
    }

    /// Stop serving for good: the library is closing.
    pub async fn shutdown(&self) {
        self.shared.tasks.close().await;
    }

    /// Wait until the server settles in a state that `wanted` accepts, or its
    /// task ends, as the library closes.
    async fn settled(&self, wanted: impl Fn(&Option<KeptHere>) -> bool) {
        let mut shown = self.shared.shown.subscribe();
        let settled = shown.wait_for(|shown| shown.as_ref().is_some_and(&wanted));
        // The sender is this object's own, so the wait fails only as its task's
        // end cuts it short.
        let _ = self.shared.ended.run_until_cancelled(settled).await.is_some();
    }
}

/// Bring the server in line with each change, until the library closes.
async fn serve(
    shared: Arc<Shared>,
    here: LiveValues<Option<KeepingHere>>,
    mut front: crate::FrontSignal,
    mut server: Server,
    networks: Arc<NetworkLister>,
) {
    let _ended = shared.ended.clone().drop_guard();
    let stop = shared.tasks.stop_token();
    let mut preferences = shared.preferences.subscribe();
    let mut kept: Option<KeepingHere> = None;
    // Kept across the other changes: a pull that is dropped loses its value.
    let mut pulled = Box::pin(here.next());
    // Nothing is settled until the library has said whether it is kept here.
    let mut told = false;
    let mut due = false;
    loop {
        if due {
            let read = preferences.borrow_and_update().clone();
            let now = match &kept {
                None => {
                    server.stop().await;
                    None
                }
                Some(here) => {
                    let wanted = Wanted { here, preferences: &read };
                    let (status, discovery) = server.bring_in_line(wanted).await;
                    let preferences = read.unwrap_or_default();
                    let chosen = preferences.network.chosen();
                    let networks = chosen.networks_to_choose(&networks().unwrap_or_default());
                    Some(KeptHere { preferences, networks, status, discovery })
                }
            };
            show(&shared, now);
        }
        let port_taken = matches!(
            &*shared.shown.borrow(),
            Some(Some(KeptHere { status: ServingStatus::NotRunning(NotRunning::PortTaken), .. }))
        );
        due = tokio::select! {
            biased;
            () = stop.cancelled() => break,
            value = &mut pulled => {
                match value {
                    Ok(now) => {
                        kept = now;
                        told = true;
                    }
                    // The server goes on as it was told last.
                    Err(LiveQueryError::Query(error)) => {
                        warn!("whether this computer keeps the library could not be read: {error}");
                    }
                    Err(LiveQueryError::Cancelled) => break,
                }
                pulled = Box::pin(here.next());
                told
            }
            changed = preferences.changed() => {
                if changed.is_err() {
                    break;
                }
                told
            }
            () = shared.again.notified() => told,
            () = front.next() => told,
            // Another library of this process lets the port go as it closes.
            () = tokio::time::sleep(RETRY_EVERY), if port_taken => told,
            discovery = server.announcement_ended() => {
                shared.shown.send_modify(|shown| {
                    if let Some(Some(kept)) = shown {
                        kept.discovery = discovery;
                    }
                });
                // Not started again at once, since what ended it could end it
                // again: the next change or the next request does.
                false
            }
        };
    }
    drop(pulled);
    server.stop().await;
}

fn show(shared: &Shared, now: Option<KeptHere>) {
    shared.shown.send_if_modified(|shown| {
        let changed = shown.as_ref() != Some(&now);
        if changed {
            *shown = Some(now);
        }
        changed
    });
}

/// How the library is kept here, as it changes.
pub struct KeptHereWatch {
    shown: watch::Receiver<Option<Option<KeptHere>>>,
    told: Option<Option<KeptHere>>,
}

impl LiveSource<Option<KeptHere>> for KeptHereWatch {
    fn next(&mut self) -> NextValue<'_, Option<KeptHere>> {
        Box::pin(async move {
            loop {
                let shown = self.shown.borrow_and_update().clone();
                if shown.is_some() && shown != self.told {
                    self.told = shown.clone();
                    return shown.map(Ok::<_, DbError>);
                }
                self.shown.changed().await.ok()?;
            }
        })
    }
}

impl IntoLiveSource<Option<KeptHere>> for KeptHereWatch {
    fn into_live_source(
        self,
        _bugs: BugSinkRef,
        _undelivered: UndeliveredChanges,
    ) -> (Box<dyn LiveSource<Option<KeptHere>>>, Option<ReadDelivery>) {
        (Box::new(self), None)
    }
}

#[cfg(test)]
#[path = "keeping_tests.rs"]
pub(crate) mod tests;
