//! The computer's side of a library that it keeps: the setup that makes it the
//! keeping computer, and, while the library is open, the server that the
//! library's other devices connect to.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bae_diagnostics::{Diagnostics, OwnedTasks};
use bae_networks::{FirewallReader, NetworkChoice, NetworkLister};
use bae_records::UnavailableOriginalRows;
use bae_store::live_query::{
    BugSinkRef, IntoLiveSource, LiveQueryError, LiveSource, LiveValues, NextValue, ReadDelivery,
    UndeliveredChanges,
};
use bae_store::{DbError, StorageSetupSteps, Store};
use bae_sync_status::{KeepingHere, SetupCallError, SyncStatus};
use bae_util::server::RETRY_EVERY;
use futures_util::future::BoxFuture;
use tokio::sync::{watch, Notify};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::local_network::LocalNetwork;
use crate::preferences::{
    PreferencesFile, ServedNetwork, ServingPreferences, ServingPreferencesError,
};
use crate::serving::{Discovery, NotRunning, Server, ServingStatus, Wanted};

/// Whether this computer keeps the library, and how.
#[derive(Debug, Clone, PartialEq)]
pub enum KeptLibrary {
    /// It doesn't: the library is in the cloud, on another computer or only on
    /// this device.
    Elsewhere,
    Here(KeptHere),
    /// bae could not find out, with what was said of it.
    Unknown {
        detail: String,
    },
}

/// The library as the computer that keeps it shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptHere {
    /// The person's choices. With preferences that bae can't read, these are
    /// the defaults, and the status says why no device can connect.
    pub preferences: ServingPreferences,
    /// The networks to choose from, by interface: those with an address, and
    /// the one chosen even when it has none. None when this computer's
    /// networks could not be read.
    pub networks: Option<Vec<NetworkChoice>>,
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

/// How long bae waits before it reads a firewall that blocks it again. The
/// system may write the person's answer after they are back in bae, and tells no
/// program of it.
const LOOK_AGAIN_AFTER: Duration = Duration::from_secs(2);

/// What a computer that keeps a library reads of itself.
pub struct Machine {
    pub networks: Arc<NetworkLister>,
    /// None on a system whose firewall bae doesn't read.
    pub firewall: Option<Arc<FirewallReader>>,
    /// Waits before the next look at a firewall that blocks bae, and before the
    /// next write of a sync status that could not be written.
    pub pause: Arc<Pause>,
}

pub type Pause = dyn Fn() -> BoxFuture<'static, ()> + Send + Sync;

impl Machine {
    /// The computer that bae runs on.
    pub fn this_computer() -> Self {
        Self {
            networks: Arc::new(bae_networks::machine_addresses),
            firewall: bae_networks::machine_firewall(),
            pause: Arc::new(|| Box::pin(tokio::time::sleep(LOOK_AGAIN_AFTER))),
        }
    }
}

type Read = Result<ServingPreferences, ServingPreferencesError>;

/// Keeps the open library on this computer, where it does. Each open library
/// of a desktop has one, started and shut down by the composition root, which
/// does nothing while the library is elsewhere. It also keeps the record of
/// the person's originals that this computer can't read.
#[derive(Clone)]
pub struct Keeping {
    shared: Arc<Shared>,
}

struct Shared {
    sync_status: SyncStatus,
    file: PreferencesFile,
    /// Held while a setting changes, so that two changes don't undo each
    /// other.
    changing: tokio::sync::Mutex<()>,
    /// The preferences as their file was last read or written.
    preferences: watch::Sender<Read>,
    /// Whether the library was last read as kept here, which the server may
    /// not be in line with yet.
    here: AtomicBool,
    /// What the page shows, once the server has first settled.
    shown: watch::Sender<Option<KeptLibrary>>,
    /// Asks the server's task to look at everything again.
    again: Notify,
    /// Asks the server's task to look at the firewall alone again.
    firewall_again: Notify,
    /// Cancelled as the server's task ends, whatever ended it.
    ended: CancellationToken,
    tasks: OwnedTasks,
}

impl Keeping {
    /// Serve the library of `store` while this computer keeps it, by the
    /// preferences in the file at `preferences`. `has_relay` says whether the
    /// builder that opened the store has a relay. Returns once the server has
    /// settled, so that the library opens with devices able to connect, or
    /// with why they can't.
    #[expect(clippy::too_many_arguments, reason = "the parts of one library and its machine")]
    pub async fn start(
        store: Store,
        sync_status: SyncStatus,
        preferences: PathBuf,
        machine: Machine,
        local_network: LocalNetwork,
        has_relay: bool,
        runtime: tokio::runtime::Handle,
        diagnostics: Diagnostics,
    ) -> Self {
        let here = sync_status.follow_keeping_here();
        Self::start_following(
            here,
            store,
            sync_status,
            preferences,
            machine,
            local_network,
            has_relay,
            runtime,
            diagnostics,
        )
        .await
    }

    /// [`Self::start`], told by `here` whether this computer keeps the library.
    #[expect(clippy::too_many_arguments, reason = "what `start` takes, and its query")]
    async fn start_following(
        here: impl IntoLiveSource<Option<KeepingHere>>,
        store: Store,
        sync_status: SyncStatus,
        preferences: PathBuf,
        machine: Machine,
        local_network: LocalNetwork,
        has_relay: bool,
        runtime: tokio::runtime::Handle,
        diagnostics: Diagnostics,
    ) -> Self {
        let file = PreferencesFile::new(preferences, diagnostics.clone());
        let tasks = OwnedTasks::new(diagnostics.clone(), runtime, CancellationToken::new());
        let keeping = Self {
            shared: Arc::new(Shared {
                preferences: watch::Sender::new(file.read().await),
                sync_status: sync_status.clone(),
                file,
                changing: tokio::sync::Mutex::new(()),
                here: AtomicBool::new(false),
                shown: watch::Sender::new(None),
                again: Notify::new(),
                firewall_again: Notify::new(),
                ended: CancellationToken::new(),
                tasks,
            }),
        };
        if has_relay {
            keeping.log_relay(&diagnostics, store.undelivered_changes());
        }
        let here = LiveValues::new(
            here,
            keeping.shared.tasks.stop_token(),
            diagnostics.bug_sink(),
            store.undelivered_changes(),
        );
        let front = local_network.front();
        keeping
            .shared
            .tasks
            .spawn_to_end(
                "follow the originals that can't be read",
                crate::originals::follow(
                    store.clone(),
                    UnavailableOriginalRows::new(store.clone()),
                    local_network.front(),
                    keeping.shared.tasks.stop_token(),
                    diagnostics.clone(),
                ),
                // The panic hook reported it. The releases go on showing what
                // was recorded last.
                |_bug| {},
            )
            .expect("a set just made takes tasks");
        let Machine { networks, firewall, pause } = machine;
        let server = Server::new(
            store,
            sync_status,
            networks.clone(),
            firewall,
            local_network,
            has_relay,
            diagnostics.clone(),
        );
        let served = keeping.shared.clone();
        let failed = keeping.shared.clone();
        keeping
            .shared
            .tasks
            .spawn_to_end(
                "serve the library that this computer keeps",
                serve(served, here, front, server, networks, pause),
                // The panic hook reported it. Nothing brings the server in line
                // from here on, so the page says that it failed.
                move |bug| failed.show_end(bug.to_string()),
            )
            .expect("a set just made takes tasks");
        keeping.settled(|_| true).await;
        keeping
    }

    /// Log how this computer stands with the relay, by coven's own names, as that
    /// changes: the page shows several of them as one.
    fn log_relay(&self, diagnostics: &Diagnostics, undelivered: UndeliveredChanges) {
        let tasks = &self.shared.tasks;
        let standing = LiveValues::new(
            self.shared.sync_status.follow_serving_at_relay(),
            tasks.stop_token(),
            diagnostics.bug_sink(),
            undelivered,
        );
        let log = async move {
            loop {
                match standing.next().await {
                    Ok(Some(serving)) => info!("this computer at the relay: {serving:?}"),
                    Ok(None) => {}
                    Err(LiveQueryError::Query(error)) => {
                        warn!("how this computer stands with the relay could not be read: {error}");
                    }
                    Err(LiveQueryError::Cancelled) => break,
                }
            }
        };
        tasks
            .spawn_supervised("log how this computer stands with the relay", log, |_| {})
            .expect("a set just made takes tasks");
    }

    /// Make this computer the one that keeps the library, telling `steps` each
    /// step coven runs, and serve it. Returns where the library then is, once
    /// the server has settled: a restore code made from now on has the
    /// computer's addresses, which the setup's own, made before, has not. The
    /// setup stands when the computer can't serve, and the page says why.
    pub async fn keep_library(
        &self,
        steps: StorageSetupSteps<'_>,
    ) -> Result<coven::StorageConfig, KeepError> {
        // Before the setup, whose end makes this computer the keeping one: one
        // that stops partway leaves a file that says nothing alone.
        let _changing = self.shared.changing.lock().await;
        let first = self.shared.file.write_first().await?;
        self.read_preferences().await;
        match self.shared.sync_status.keep_on_this_computer(steps).await {
            Ok(setup) => {
                self.settled(|kept| *kept != KeptLibrary::Elsewhere).await;
                Ok(setup.connection.storage)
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
    /// that failed: coven finishes one past its point of no return. It can't
    /// where another place keeps the library, which coven refuses to change.
    async fn setup_goes_on(&self) -> bool {
        let running = self.shared.sync_status.storage_setup_running().await;
        let here = self.shared.sync_status.keeping_here().await;
        match (running, here) {
            (Ok(running), Ok(here)) => running || here.is_some(),
            (running, here) => {
                for error in [running.err(), here.err()].into_iter().flatten() {
                    warn!("the serving preferences of a failed setup stay, in case it goes on, which could not be read: {error}");
                }
                true
            }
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

    /// Have devices also reach this computer through bae's relay, or end that.
    pub async fn set_relay(&self, on: bool) -> Result<(), ServingPreferencesError> {
        self.change(|preferences| preferences.relay = on).await
    }

    /// Save a change to the preferences, which the server then follows. Ones
    /// that bae could not read are read again first. The change starts from
    /// the defaults, which the page shows, when what the file had is lost, and
    /// fails when the file may still have it.
    async fn change(
        &self,
        change: impl FnOnce(&mut ServingPreferences),
    ) -> Result<(), ServingPreferencesError> {
        let _changing = self.shared.changing.lock().await;
        let read = self.shared.preferences.borrow().clone();
        let mut preferences = match read {
            Ok(preferences) => preferences,
            Err(_) => self.shared.file.read_unless_lost().await?,
        };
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

    /// The person looks at how this computer serves the library, so read again
    /// whether the firewall lets devices in.
    pub fn check_firewall(&self) {
        self.shared.firewall_again.notify_one();
    }

    /// Whether and how the library is kept here, now and as it changes.
    pub fn watch(&self) -> KeptLibraryWatch {
        KeptLibraryWatch { shown: self.shared.shown.subscribe(), told: None }
    }

    /// Stop serving for good: the library is closing.
    pub async fn shutdown(&self) {
        self.shared.tasks.close().await;
    }

    /// Wait until the server settles in a state that `wanted` accepts, or its
    /// task ends, as the library closes.
    async fn settled(&self, wanted: impl Fn(&KeptLibrary) -> bool) {
        let mut shown = self.shared.shown.subscribe();
        let settled = shown.wait_for(|shown| shown.as_ref().is_some_and(&wanted));
        // None when the server's task ended, which settles in no other state.
        let settled = self.shared.ended.run_until_cancelled(settled).await;
        if let Some(settled) = settled {
            drop(settled.expect("this object keeps the sender"));
        }
    }
}

impl Shared {
    fn show(&self, now: KeptLibrary) {
        self.shown.send_if_modified(|shown| {
            let changed = shown.as_ref() != Some(&now);
            if changed {
                *shown = Some(now);
            }
            changed
        });
    }

    /// The server's task ended with a bug, so nothing brings the server in line
    /// from here on.
    fn show_end(&self, detail: String) {
        let status = ServingStatus::NotRunning(NotRunning::Failed { detail: detail.clone() });
        self.shown.send_modify(|shown| {
            *shown = Some(match shown.take() {
                Some(KeptLibrary::Here(kept)) => {
                    let discovery = Discovery::Nowhere;
                    KeptLibrary::Here(KeptHere { status, discovery, ..kept })
                }
                _ if self.here.load(Ordering::SeqCst) => KeptLibrary::Here(KeptHere {
                    preferences: self.preferences.borrow().clone().unwrap_or_default(),
                    networks: None,
                    status,
                    discovery: Discovery::Nowhere,
                }),
                _ => KeptLibrary::Unknown { detail },
            });
        });
    }
}

/// What the server's task has to do about what it last heard.
#[derive(PartialEq)]
enum Due {
    Nothing,
    /// Read the firewall alone, and say in the sync status how that leaves the
    /// server.
    Firewall,
    /// Bring the server and the announcement in line.
    Server,
}

impl Due {
    /// The server, once the library has said whether it is kept here.
    fn server(told: bool) -> Self {
        if told {
            Self::Server
        } else {
            Self::Nothing
        }
    }
}

/// Bring the server in line with each change, until the library closes.
async fn serve(
    shared: Arc<Shared>,
    here: LiveValues<Option<KeepingHere>>,
    mut front: crate::FrontSignal,
    mut server: Server,
    networks: Arc<NetworkLister>,
    pause: Arc<Pause>,
) {
    let _ended = shared.ended.clone().drop_guard();
    let stop = shared.tasks.stop_token();
    let mut preferences = shared.preferences.subscribe();
    let mut kept: Option<KeepingHere> = None;
    // Kept across the other changes: a pull that is dropped loses its value.
    let mut pulled = Box::pin(here.next());
    // Nothing is settled until the library has said whether it is kept here.
    let mut told = false;
    let mut due = Due::Nothing;
    loop {
        match due {
            Due::Nothing => {}
            Due::Firewall => {
                let shown = shared.shown.borrow().clone();
                if let Some(KeptLibrary::Here(mut kept)) = shown {
                    server.read_firewall(&mut kept.status).await;
                    shared.show(KeptLibrary::Here(kept));
                } else {
                    server.tell_unreachable(false).await;
                }
            }
            Due::Server => {
                let read = preferences.borrow_and_update().clone();
                let now = match &kept {
                    None => {
                        server.stop().await;
                        KeptLibrary::Elsewhere
                    }
                    Some(here) => {
                        // Read once, so that the status and the choices agree.
                        let listed = networks();
                        if let Err(error) = &listed {
                            warn!("this computer's networks could not be read: {error}");
                        }
                        let wanted = Wanted { here, preferences: &read, networks: &listed };
                        let (status, discovery) = server.bring_in_line(wanted).await;
                        let preferences = read.unwrap_or_default();
                        let chosen = preferences.network.chosen();
                        let networks = listed.ok().map(|listed| chosen.networks_to_choose(&listed));
                        KeptLibrary::Here(KeptHere { preferences, networks, status, discovery })
                    }
                };
                shared.show(now);
            }
        }
        let (port_taken, firewall_blocks) = match &*shared.shown.borrow() {
            Some(KeptLibrary::Here(KeptHere { status, .. })) => (
                *status == ServingStatus::NotRunning(NotRunning::PortTaken),
                matches!(status, ServingStatus::Running { firewall: Some(_), .. }),
            ),
            _ => (false, false),
        };
        let looks_again = firewall_blocks || !server.sync_status_agrees();
        due = tokio::select! {
            biased;
            () = stop.cancelled() => break,
            value = &mut pulled => {
                match value {
                    Ok(now) => {
                        shared.here.store(now.is_some(), Ordering::SeqCst);
                        kept = now;
                        told = true;
                    }
                    Err(LiveQueryError::Query(error)) => {
                        warn!("whether this computer keeps the library could not be read: {error}");
                        // A server that runs goes on as it was told last.
                        if kept.is_none() {
                            told = false;
                            shared.show(KeptLibrary::Unknown { detail: error.to_string() });
                        }
                    }
                    Err(LiveQueryError::Cancelled) => break,
                }
                pulled = Box::pin(here.next());
                Due::server(told)
            }
            changed = preferences.changed() => {
                if changed.is_err() {
                    break;
                }
                Due::server(told)
            }
            () = shared.again.notified() => Due::server(told),
            () = front.next() => Due::server(told),
            // Another library of this process lets the port go as it closes.
            () = tokio::time::sleep(RETRY_EVERY), if port_taken => Due::server(told),
            () = shared.firewall_again.notified() => Due::Firewall,
            () = pause(), if looks_again => Due::Firewall,
            discovery = server.announcement_ended() => {
                shared.shown.send_modify(|shown| {
                    if let Some(KeptLibrary::Here(kept)) = shown {
                        kept.discovery = discovery;
                    }
                });
                // Not started again at once, since what ended it could end it
                // again: the next change or the next request does.
                Due::Nothing
            }
        };
    }
    drop(pulled);
    server.stop().await;
}

/// Whether and how the library is kept here, as it changes.
pub struct KeptLibraryWatch {
    shown: watch::Receiver<Option<KeptLibrary>>,
    told: Option<KeptLibrary>,
}

impl LiveSource<KeptLibrary> for KeptLibraryWatch {
    fn next(&mut self) -> NextValue<'_, KeptLibrary> {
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

impl IntoLiveSource<KeptLibrary> for KeptLibraryWatch {
    fn into_live_source(
        self,
        _bugs: BugSinkRef,
        _undelivered: UndeliveredChanges,
    ) -> (Box<dyn LiveSource<KeptLibrary>>, Option<ReadDelivery>) {
        (Box::new(self), None)
    }
}

#[cfg(test)]
#[path = "keeping_tests.rs"]
pub(crate) mod tests;
