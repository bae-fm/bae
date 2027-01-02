//! Opening a registered library: the composition root's bootstrap, which
//! opens the library's store, builds each domain's owner and starts each
//! long-lived service once, then hands the [`OpenLibrary`] to the caller's
//! `compose`, which starts the interfaces over it. The apps reach it through
//! the bridge (`bae-bridge`, through its `BridgeHost`).

use std::{sync::Arc, time::Instant};

use tracing::{info, warn};

use crate::{start_library_services, OpenLibrary, PlaybackOutput};
use bae_diagnostics::{AnomalyKind, Diagnostics, ErrorFields, TelemetryEvent, TypedError};
use bae_sync_status::StoredAt;
use coven::ClockRef;
use coven::IdSourceRef;

/// Where our mirrors of MusicBrainz and Discogs answer. Only a build with
/// mirrors holds this address.
#[cfg(feature = "catalog-mirrors")]
const CATALOG_MIRRORS: &str = "https://mirror.bae.fm";

struct BootstrapTiming {
    started: Instant,
}

impl BootstrapTiming {
    fn start(library_id: &str) -> Self {
        info!(%library_id, "Application bootstrap started");
        Self { started: Instant::now() }
    }

    fn stage<T>(&self, library_id: &str, stage: &'static str, run: impl FnOnce() -> T) -> T {
        info!(%library_id, stage, "Application bootstrap stage started");
        let started = Instant::now();
        let output = run();
        info!(
            %library_id,
            stage,
            stage_ms = %started.elapsed().as_millis(),
            total_ms = %self.started.elapsed().as_millis(),
            "Application bootstrap stage returned"
        );
        output
    }

    fn complete(&self, library_id: &str) {
        info!(
            %library_id,
            total_ms = %self.started.elapsed().as_millis(),
            "Application bootstrap completed"
        );
    }
}

/// Why [`bootstrap`] could not bring the application up. Frontends map these
/// onto their own error surface (the bridge onto `BridgeError`, the desktop app
/// onto a UI error screen).
#[derive(Debug, thiserror::Error)]
pub enum BootstrapError {
    #[error("Library '{0}' not found")]
    LibraryNotFound(String),
    #[error("{0}")]
    Config(String),
    #[error("{0}")]
    Database(String),
    /// The database couldn't take the call when it came, as when another
    /// process holds it; the same open can pass later.
    #[error("{0}")]
    Busy(String),
    /// bae can't open this device's copy of the library's data: its database
    /// file is damaged.
    #[error("{0}")]
    Damaged(String),
    /// A write the open made found no space left on this device's disk.
    #[error("{0}")]
    DiskFull(String),
    /// A reset or a restore of this device's copy stopped after the new copy
    /// took the old one's place. Only running the named call again finishes
    /// it; until then the library doesn't open.
    #[error("the library opens once {0} finishes replacing this device's copy")]
    ReplacementUnfinished(coven::ReplacedBy),
    /// This device is removing the library, and its removal stopped partway.
    /// The library doesn't open; only finishing the removal ends it.
    #[error("the library is being removed from this device")]
    DeletionUnfinished,
    #[error("{0}")]
    Internal(String),
    /// The OS keychain refused the read *right now* — the session is locked, the
    /// display is asleep, or there is no UI session to prompt in. The key is not
    /// missing and nothing is misconfigured; the same call succeeds once the
    /// device is unlocked, so this is the one bootstrap failure a host should
    /// retry rather than report as broken.
    #[error("the OS keychain is not available right now")]
    KeyringUnavailable,
    /// The app was signed without its keychain entitlement, so no keychain
    /// read succeeds. A packaging fault that neither retrying nor unlocking
    /// fixes.
    #[error(
        "the app lacks its keychain-access-groups entitlement (errSecMissingEntitlement): {0}"
    )]
    KeychainEntitlementMissing(coven::KeychainError),
}

bae_diagnostics::kind_only_error!(BootstrapError {
    LibraryNotFound,
    Config,
    Database,
    Busy,
    Damaged,
    DiskFull,
    Internal,
    ReplacementUnfinished,
    DeletionUnfinished,
    KeyringUnavailable,
    KeychainEntitlementMissing,
});

/// Why reading the storage key state failed, as a bootstrap outcome.
///
/// Coven types a keychain that refused *right now* apart from every other
/// keyring failure precisely so a host can ask again after unlock. Flattening it
/// into `Config` aborted the boot as if the library were misconfigured — which
/// no amount of unlocking fixes, and which sent the user to a restore wall for a
/// library that was fine.
fn classify_key_state_error(error: crate::LibraryError) -> BootstrapError {
    match error {
        crate::LibraryError::Keyring(key) => match BootstrapError::from_keychain_refusal(key) {
            Ok(refusal) => refusal,
            Err(key) => BootstrapError::Config(crate::LibraryError::Keyring(key).to_string()),
        },
        error => BootstrapError::Config(error.to_string()),
    }
}

impl BootstrapError {
    /// This failure as a surface states it: its class, with its own text as
    /// the untranslated detail, or for a library that isn't there, that
    /// library's id, which a surface says as not found rather than as a class.
    pub fn ui_error(&self) -> Result<bae_diagnostics::UiError, &str> {
        use bae_diagnostics::UiErrorCategory as C;
        let category = match self {
            Self::LibraryNotFound(id) => return Err(id),
            Self::Config(_) => C::Config,
            Self::Database(_) => C::Database,
            Self::Busy(_) => C::DatabaseBusy,
            Self::Damaged(_) => C::DatabaseDamaged,
            Self::DiskFull(_) => C::DiskFull,
            // The class names the one call that finishes the replacement, so
            // the host offers that call and never the other.
            Self::ReplacementUnfinished(by) => C::ReplacementUnfinished(*by),
            Self::DeletionUnfinished => C::DeletionUnfinished,
            Self::Internal(_) => C::Internal,
            // Its own class, not `Keyring`: that one reads as "the keyring
            // broke", and this one is "it is locked this second, try again
            // after you unlock". The host branches on the class to keep the
            // handle path open and retry.
            Self::KeyringUnavailable => C::KeyringLocked,
            Self::KeychainEntitlementMissing(_) => C::KeychainEntitlementMissing,
        };
        Ok(bae_diagnostics::UiError::of(category, self))
    }

    /// A step of the open that failed with `error` in the database or over
    /// it, with `detail` as its text. `category` says whether the database was
    /// busy or damaged or the step met a bug; a failure of any other class is
    /// one of the database's. A full disk is its own failure, whichever step
    /// met it.
    fn of_step<E: TypedError + ?Sized>(
        category: bae_diagnostics::UiErrorCategory,
        error: &E,
        detail: String,
    ) -> Self {
        use bae_diagnostics::UiErrorCategory as C;
        match category.unless_full_disk(&ErrorFields::of(error)) {
            C::DiskFull => Self::DiskFull(detail),
            C::DatabaseBusy => Self::Busy(detail),
            C::DatabaseDamaged => Self::Damaged(detail),
            C::Internal => Self::Internal(detail),
            _ => Self::Database(detail),
        }
    }

    /// A failure to read or write a file of the app's own folder as the
    /// library opens: a full disk, or a configuration that can't be used.
    fn of_app_dir(error: bae_app_dir::AppDirError) -> Self {
        let detail = error.to_string();
        if ErrorFields::of(&error).is_full_disk() {
            Self::DiskFull(detail)
        } else {
            Self::Config(detail)
        }
    }

    /// The bootstrap outcome of a keychain that refused the read, or `key`
    /// back when it failed some other way.
    fn from_keychain_refusal(key: coven::KeyError) -> Result<Self, coven::KeyError> {
        match key {
            coven::KeyError::KeychainTemporarilyUnavailable(_) => Ok(Self::KeyringUnavailable),
            coven::KeyError::MissingKeychainEntitlement(error) => {
                Ok(Self::KeychainEntitlementMissing(error))
            }
            key => Err(key),
        }
    }
}

/// Why opening a registered library failed, as the person meets it.
#[derive(Debug)]
pub enum OpenFailure {
    /// What failed is this device's copy of the library's data
    /// ([`bae_diagnostics::UiErrorCategory::reset_from_cloud_replaces`]), and
    /// the library has storage: a reset loads the library again from there.
    ResetOffered { from: StoredAt, error: BootstrapError },
    /// A reset of this device's copy stopped partway, and finishing it from
    /// there opens the library.
    ResetUnfinished { from: StoredAt, error: BootstrapError },
    /// Every other failure, a damaged copy of a library with no storage
    /// among them.
    Failed(BootstrapError),
}

impl OpenFailure {
    /// The open's error, whether or not a reset can load the library.
    pub fn error(&self) -> &BootstrapError {
        match self {
            Self::ResetOffered { error, .. }
            | Self::ResetUnfinished { error, .. }
            | Self::Failed(error) => error,
        }
    }

    /// The failure of an open of the library in `store_dir`, registered under
    /// `app_dir`, that met `error`. A failure in this device's copy of the
    /// library's data offers the reset when the library has storage, which
    /// this reads on `runtime`, and a reset that stopped partway finishes from
    /// that storage. When that read fails, the open fails with the read's
    /// error, and this logs the open's own error.
    fn of(
        error: BootstrapError,
        app_dir: &bae_app_dir::AppDir,
        store_dir: &coven::StoreDir,
        runtime: &tokio::runtime::Runtime,
    ) -> Self {
        let reset_unfinished =
            matches!(error, BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Reset));
        let in_this_copy = matches!(
            error.ui_error(),
            Ok(bae_diagnostics::UiError::Diagnostic { category, .. })
                if category.reset_from_cloud_replaces()
        );
        if !in_this_copy && !reset_unfinished {
            return Self::Failed(error);
        }
        match runtime.block_on(stored_at(app_dir, store_dir)) {
            Ok(Some(from)) if reset_unfinished => Self::ResetUnfinished { from, error },
            Ok(Some(from)) => Self::ResetOffered { from, error },
            Ok(None) => Self::Failed(error),
            Err(read) => {
                warn!(
                    store = %store_dir.id(),
                    %error,
                    "the library did not open, and reading where it is stored failed"
                );
                Self::Failed(read)
            }
        }
    }
}

/// Where the library in `store_dir`, registered under `app_dir`, is stored,
/// read without opening it; none for one on this device only.
pub(crate) async fn stored_at(
    app_dir: &bae_app_dir::AppDir,
    store_dir: &coven::StoreDir,
) -> Result<Option<StoredAt>, BootstrapError> {
    let unread = |error: &dyn std::fmt::Display| {
        BootstrapError::Config(format!("read the library's storage location: {error}"))
    };
    let location = coven::Coven::storage_config(store_dir).await.map_err(|error| unread(&error))?;
    let Some(location) = location else { return Ok(None) };
    let kept_here = app_dir
        .keeps(&store_dir.id().to_string(), Some(&location))
        .map_err(BootstrapError::of_app_dir)?;
    StoredAt::of(&location, kept_here).map(Some).map_err(|error| unread(&error))
}

/// A failure met where the open has no runtime to read the library's
/// storage on: before its runtime starts, or once `compose` takes the open
/// library. None of these is in the library's data, so none offers a reset.
impl From<BootstrapError> for OpenFailure {
    fn from(error: BootstrapError) -> Self {
        Self::Failed(error)
    }
}

fn classify_open_error(error: bae_store::DbError) -> BootstrapError {
    // A bug in the open's work, or in the manager's first calls, is internal;
    // any other failure is the database's, busy, damaged or refused.
    let category = bae_diagnostics::database_category(&error);
    let detail = format!("Failed to open database: {error}");
    let bae_store::DbError::Coven(coven_error) = error else {
        return BootstrapError::of_step(category, &error, detail);
    };
    match *coven_error {
        coven::CovenError::Key(key) => match BootstrapError::from_keychain_refusal(key) {
            Ok(refusal) => refusal,
            Err(key) => BootstrapError::of_step(category, &coven::CovenError::Key(key), detail),
        },
        coven::CovenError::Lock(coven::StoreLockError::ReplacementUnfinished { by, .. }) => {
            BootstrapError::ReplacementUnfinished(by)
        }
        coven::CovenError::Lock(coven::StoreLockError::DeletionUnfinished(_)) => {
            BootstrapError::DeletionUnfinished
        }
        // The platform refused coven's watch of the network, as an Android
        // app packaged without coven's network library is: no retry or
        // setting fixes it.
        coven::CovenError::NetworkWatch(_) => BootstrapError::Internal(detail),
        // The app's binary has no build id for coven to read: its packaging,
        // which no retry or setting fixes.
        coven::CovenError::BuildIdentity(_) => BootstrapError::Internal(detail),
        error => BootstrapError::of_step(category, &error, detail),
    }
}

/// A library registered on this device, and how its store opens: through
/// `builder`, which supplies the installation's custody, OAuth presentation
/// and storage. `on_progress` hears each step opening the store runs
/// (rebuilding its indexes, then migrating it) with how much of the step is
/// done, on the bootstrap's own thread; an open with neither step calls it
/// never.
pub struct RegisteredLibrary {
    pub library_id: String,
    pub builder: coven::CovenBuilder,
    pub on_progress: OpenProgressReport,
}

impl RegisteredLibrary {
    /// The id of this library's store, the open of it, and the folder it is
    /// in under `installation`.
    fn located(
        self,
        installation: &coven::Coven,
    ) -> Result<(String, LibraryOpening, Option<coven::StoreDir>), BootstrapError> {
        let Self { library_id, builder, on_progress } = self;
        let store = registered_store(&library_id)?;
        Ok((
            store.to_string(),
            LibraryOpening::Registered { builder, store, on_progress },
            Some(installation.store_dir(&store)),
        ))
    }
}

/// The library a [`bootstrap`] opens.
pub enum LibrarySource {
    Registered(RegisteredLibrary),
    /// The live store a create, restore, join or device reset left open. The
    /// caller keeps the runtime that store was prepared on.
    Prepared(coven::CovenHandle),
    /// A registered library with the [`crate::LibraryFixture`] at `path`
    /// written into it before any of its services starts, so each starts on
    /// the state the fixture names: what a debug UI test opens the app on.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    Fixture {
        path: std::path::PathBuf,
        library: RegisteredLibrary,
    },
}

/// What the cast controller uses to find receivers.
#[derive(Clone, Copy)]
pub enum ReceiverDiscovery {
    /// Browse for receivers on the device. The phone build on a host reports
    /// an empty list and opens no discovery sockets.
    App,
    /// Use an empty list of receiver services in tests.
    #[cfg(any(feature = "test-utils", all(debug_assertions, desktop)))]
    Empty,
}

impl ReceiverDiscovery {
    fn resolve(self) -> bae_cast::renderer::RendererDiscovery {
        use bae_cast::renderer::RendererDiscovery;

        match self {
            #[cfg(not(bae_phone))]
            Self::App => RendererDiscovery::builtin(),
            #[cfg(bae_phone)]
            Self::App => RendererDiscovery::reported(),
            #[cfg(any(feature = "test-utils", all(debug_assertions, desktop)))]
            Self::Empty => RendererDiscovery::reported(),
        }
    }
}

/// Build and start the application over the library `source` names, one
/// registered under `app_dir`.
///
/// `position_update_interval_ms` is how much audio an output plays between the
/// positions it reports (the bridge passes
/// `bae_playback::POSITION_REPORT_INTERVAL_MS`), and `playback_output` is where
/// playback plays: the system's output,
/// shared as its `AudioFocus` says and asked before every start of playback,
/// or a test's device. Returns once the DB is open and playback (plus the desktop import
/// pipeline) is running. For an unlocked cloud library, sync attachment starts
/// on the returned runtime and reports readiness or failure through sync status.
///
/// The cast picker's receivers come from `discovery`. `local_network` is
/// where this process finds the computer that keeps a library, which the
/// library's builder searches too. `installation`
/// addresses the library's store, and its keychain keeps this device's
/// pairings with AirPlay receivers.
///
/// A failed open of a registered library says whether a reset loads the
/// library again, and where from ([`OpenFailure`]); a prepared store's failure never
/// offers one.
///
/// Opening records the library as this device's active library only once the
/// open fully completes and the library is unlocked on this device; a locked
/// or failed open leaves the pointer unchanged.
///
/// A step that fails before `compose` closes the library before the runtime
/// ends. One that fails after drops the owner `compose` built, whose drop
/// closes the library first, as the bridge's `AppHandle` does.
pub fn bootstrap<T, F>(
    source: LibrarySource,
    app_dir: bae_app_dir::AppDir,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_output: PlaybackOutput,
    discovery: ReceiverDiscovery,
    local_network: bae_own_computer::LocalNetwork,
    installation: &coven::Coven,
    diagnostics: Diagnostics,
    clock: ClockRef,
    files: coven::FileBudget,
    ids: IdSourceRef,
    compose: F,
) -> Result<T, OpenFailure>
where
    T: Send + 'static,
    F: FnOnce(OpenLibrary, tokio::runtime::Runtime) -> Result<T, BootstrapError> + Send + 'static,
{
    let discovery = discovery.resolve();
    let registered_in = app_dir.clone();
    // What to bring up, the store to open, and where a registered library's
    // storage is read from when its open fails.
    let (opening, (library_id, store, registered_dir)) = match source {
        LibrarySource::Registered(library) => (Opening::Stored, library.located(installation)?),
        LibrarySource::Prepared(handle) => {
            (Opening::Stored, (handle.store_id().to_string(), LibraryOpening::Open(handle), None))
        }
        #[cfg(any(test, feature = "test-utils", debug_assertions))]
        LibrarySource::Fixture { path, library } => {
            let fixture = crate::LibraryFixture::read(&path)
                .map_err(|error| BootstrapError::Internal(error.to_string()))?;
            (Opening::Fixture(Box::new(fixture)), library.located(installation)?)
        }
    };
    bootstrap_opening(
        opening,
        app_dir,
        library_id,
        position_update_interval_ms,
        restore_playback,
        playback_output,
        discovery,
        local_network,
        installation.clone(),
        diagnostics,
        clock,
        files,
        ids,
        store,
        compose,
        move |error, runtime| match registered_dir {
            Some(store_dir) => OpenFailure::of(error, &registered_in, &store_dir, runtime),
            None => OpenFailure::Failed(error),
        },
    )
}

/// Where an open of a library reports each step it runs, with how much of
/// it is done: rebuilding indexes, then migrating. Most opens run neither.
pub type OpenProgressReport = Box<dyn Fn(coven::Progress<coven::OpenStep>) + Send>;

/// Either open an existing store or retain a handle returned by creation or restore.
enum LibraryOpening {
    /// Open the registered store `store`, reporting the open's steps to
    /// `on_progress`.
    Registered {
        builder: coven::CovenBuilder,
        store: coven::StoreId,
        on_progress: OpenProgressReport,
    },
    Open(coven::CovenHandle),
}

/// The library's store as `opening` finds it: the registered store opened
/// through coven's top-level builder, or the handle already open. An open
/// that fails on a bug of its own work reports it to `diagnostics`, as the
/// store reports each of its calls'.
async fn open_store(
    opening: LibraryOpening,
    clock: ClockRef,
    diagnostics: &Diagnostics,
) -> Result<bae_store::Store, bae_store::DbError> {
    let handle = match opening {
        LibraryOpening::Registered { builder, store, on_progress } => {
            bae_store::configure_store(builder, crate::SCHEMA)
                .open(store, on_progress)
                .await
                .map_err(|error| coven::task::reported(diagnostics, error))?
        }
        LibraryOpening::Open(handle) => handle,
    };
    Ok(bae_store::Store::new(handle, clock, diagnostics.bug_sink()))
}

/// The library's outbound HTTP transport, whose waits pass on `clock`.
#[cfg(not(bae_phone))]
fn outbound_http(clock: &ClockRef) -> Result<bae_util::http::Http, BootstrapError> {
    bae_util::http::Http::new(Arc::clone(clock)).map_err(|e| {
        let causes = bae_util::error_text::CauseChain(&e);
        BootstrapError::Internal(format!("Failed to build the HTTP client: {causes}"))
    })
}

/// The library a registered id names; an id that is no library's is not
/// found.
fn registered_store(library_id: &str) -> Result<coven::StoreId, BootstrapError> {
    bae_app_dir::parse_library_id(library_id).map_err(|error| {
        warn!(%library_id, %error, "no library is registered under this id");
        BootstrapError::LibraryNotFound(library_id.to_string())
    })
}

/// What the library holds as it is brought up.
enum Opening {
    /// What it stored, with every watched folder read again for what
    /// changed on disk while it was closed.
    Stored,
    /// What it stored with this fixture written over it first. No watched
    /// folder is read: the fixture states what each one holds.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    Fixture(Box<crate::LibraryFixture>),
}

/// Bring the library `opening` names up. `told` turns a failure met while
/// the open's runtime runs into the caller's error, on that runtime; this
/// returns any other failure unchanged.
fn bootstrap_opening<T, F, E>(
    opening: Opening,
    app_dir: bae_app_dir::AppDir,
    library_id: String,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_output: PlaybackOutput,
    discovery: bae_cast::renderer::RendererDiscovery,
    local_network: bae_own_computer::LocalNetwork,
    device_secrets: coven::Coven,
    diagnostics: Diagnostics,
    clock: ClockRef,
    files: coven::FileBudget,
    ids: IdSourceRef,

    builder: LibraryOpening,
    compose: F,
    told: impl FnOnce(BootstrapError, &tokio::runtime::Runtime) -> E + Send + 'static,
) -> Result<T, E>
where
    T: Send + 'static,
    F: FnOnce(OpenLibrary, tokio::runtime::Runtime) -> Result<T, BootstrapError> + Send + 'static,
    E: From<BootstrapError> + Send + 'static,
{
    // Building the sync manager and `block_on`-ing the async setup uses a deep
    // stack, especially in debug builds. Callers may invoke us from small-stack
    // threads (Swift cooperative Tasks, Android coroutine workers; ~0.5 MB), which
    // overflow there — so run the whole thing on a thread with a large stack.
    // A panic fails the open as something that went wrong, which the panic
    // hook reported as a bug; what it had built was dropped as the thread
    // unwound.
    let reporter = diagnostics.clone();
    reporter
        .run_on_thread("bae-bootstrap", 32 * 1024 * 1024, move || {
            bootstrap_inner(
                opening,
                app_dir,
                library_id,
                position_update_interval_ms,
                restore_playback,
                playback_output,
                discovery,
                local_network,
                device_secrets,
                diagnostics,
                clock,
                files,
                ids,
                builder,
                compose,
                told,
            )
        })
        .map_err(|failed| E::from(BootstrapError::Internal(failed.to_string())))?
}

fn bootstrap_inner<T, F, E>(
    opening: Opening,
    app_dir: bae_app_dir::AppDir,
    library_id: String,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_output: PlaybackOutput,
    discovery: bae_cast::renderer::RendererDiscovery,
    local_network: bae_own_computer::LocalNetwork,
    device_secrets: coven::Coven,
    diagnostics: Diagnostics,
    clock: ClockRef,
    files: coven::FileBudget,
    ids: IdSourceRef,

    builder: LibraryOpening,
    compose: F,
    told: impl FnOnce(BootstrapError, &tokio::runtime::Runtime) -> E,
) -> Result<T, E>
where
    F: FnOnce(OpenLibrary, tokio::runtime::Runtime) -> Result<T, BootstrapError>,
    E: From<BootstrapError>,
{
    let timing = BootstrapTiming::start(&library_id);

    let install_id = app_dir
        .install_id(ids.as_ref())
        .map_err(|error| E::from(BootstrapError::of_app_dir(error)))?;
    diagnostics.set_device_id(install_id);

    let runtime = timing
        .stage(&library_id, "build async runtime", || {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                // The sync cycle (snapshot creation, changeset apply) runs on these
                // workers and overflows the default 2 MB stack in debug builds.
                .thread_stack_size(16 * 1024 * 1024)
                .enable_all()
                .build()
        })
        .map_err(|e| E::from(BootstrapError::Internal(format!("Failed to create runtime: {e}"))))?;

    let opened = open_library(
        opening,
        &app_dir,
        &library_id,
        &timing,
        &runtime,
        position_update_interval_ms,
        restore_playback,
        playback_output,
        discovery,
        local_network,
        device_secrets,
        &diagnostics,
        clock,
        files,
        ids,
        builder,
    );
    let (library, advance_active_pointer, store_id) = match opened {
        Ok(opened) => opened,
        Err(error) => return Err(told(error, &runtime)),
    };

    let owner =
        timing.stage(&library_id, "compose frontend owner", || compose(library, runtime))?;

    // The durable active-library pointer names the library the person last
    // opened, so launch ordering (discovery sorts active-first) and
    // forget_library's pointer check both refer to a library that opens. bae
    // advances the pointer only after an open that finished, and writes it after
    // the frontend owner has started, never for a locked library: when the person
    // cancels the unlock screen, the previously active library must stay the
    // active one. A successful unlock re-runs bootstrap unlocked and advances
    // the pointer then.
    if advance_active_pointer {
        timing
            .stage(&library_id, "save active-library pointer", || {
                app_dir.save_active_library(store_id)
            })
            .map_err(|error| E::from(BootstrapError::of_app_dir(error)))?;
    }

    timing.complete(&library_id);
    Ok(owner)
}

/// Open the library's store on `runtime` and start the library over it: its
/// manager, sync and services. Returns the open library, whether the open
/// advances the active-library pointer (a library the keychain left locked
/// doesn't), and the library's store. A step that fails once the library
/// started closes it before this returns.
fn open_library(
    opening: Opening,
    app_dir: &bae_app_dir::AppDir,
    library_id: &str,
    timing: &BootstrapTiming,
    runtime: &tokio::runtime::Runtime,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_output: PlaybackOutput,
    discovery: bae_cast::renderer::RendererDiscovery,
    local_network: bae_own_computer::LocalNetwork,
    device_secrets: coven::Coven,
    diagnostics: &Diagnostics,
    clock: ClockRef,
    files: coven::FileBudget,
    ids: IdSourceRef,
    builder: LibraryOpening,
) -> Result<(OpenLibrary, bool, coven::StoreId), BootstrapError> {
    timing.stage(library_id, "initialize audio codecs", bae_audio::init);

    #[cfg(unix)]
    timing.stage(library_id, "raise open-file limit", || {
        bae_util::open_file_limit::raise_open_file_limit()
    });

    // The one transport every outbound request goes out on, and the providers
    // that ask over it: each keeps its own rate limit and answers for as long
    // as this library is open. Only the desktop's import asks the catalogs.
    #[cfg(not(bae_phone))]
    let http = outbound_http(&clock)?;
    #[cfg(bae_phone)]
    let http = bae_util::http::Http::for_test();
    let providers = bae_catalogs::providers::Providers::new(http.clone(), diagnostics.clone());
    // The one place that says which sources the build has.
    #[cfg(feature = "catalog-mirrors")]
    let providers = providers.with_mirrors(CATALOG_MIRRORS);

    // The library's store, opened once; each part of the open library is
    // built from it here, once, and handed to what holds it.
    let store = timing
        .stage(library_id, "open the library's store", || {
            runtime.block_on(open_store(builder, Arc::clone(&clock), diagnostics))
        })
        .map_err(classify_open_error)?;
    // Each service of this library reports to the sink that records its full
    // disk, so this shadows the sink handed in before any of them is built.
    let full_disk = Arc::new(bae_sync_status::FullDiskWriter::new(
        store.clone(),
        diagnostics.clone(),
        runtime.handle().clone(),
    ));
    let diagnostics = &diagnostics.clone().telling_full_disks_to(full_disk.clone());
    #[cfg(desktop)]
    let preferences = bae_preferences::PreferencesRow::new(store.clone());
    let records = bae_records::Records::new(store.clone(), ids.clone());
    #[cfg(desktop)]
    let cover_lists = bae_records::ReleaseCoverLists::new(store.clone());
    let profiles = bae_members::Profiles::new(store.clone(), files.clone());
    let membership = bae_members::Membership::new(store.clone());
    let sync_status = bae_sync_status::SyncStatus::new(store.clone());
    let tiles = bae_local_cache::tiles::PictureTiles::new(
        &app_dir.registered_library(library_id),
        store.clone(),
        diagnostics.clone(),
        runtime.handle().clone(),
    );
    let remote_images = bae_local_cache::images::RemoteImageCache::new(
        &app_dir.registered_library(library_id),
        http,
        store.clone(),
        diagnostics.clone(),
    );
    #[cfg(desktop)]
    let catalogs = bae_import::CatalogSessions::new(
        providers.clone(),
        store.clone(),
        preferences.clone(),
        diagnostics.clone(),
        runtime.handle().clone(),
    );
    #[cfg(desktop)]
    let import_tables = bae_import::tables::ImportTables::new(store.clone());
    #[cfg(desktop)]
    let import_list = bae_import::import_list::ImportList::new(store.clone());
    // Closing the library ends what runs while it is open: the manager's
    // tasks and the import service's.
    let closing = crate::CancellationToken::new();
    let (library_manager, transfers) = timing
        .stage(library_id, "open library manager", || {
            runtime.block_on(crate::open_library_manager(
                store.clone(),
                #[cfg(desktop)]
                preferences,
                records.clone(),
                #[cfg(any(test, feature = "test-utils", debug_assertions))]
                profiles.clone(),
                sync_status.clone(),
                full_disk,
                closing.clone(),
                app_dir.clone(),
                Arc::clone(&clock),
                #[cfg(any(test, feature = "test-utils", debug_assertions))]
                ids.clone(),
                files.clone(),
                diagnostics.clone(),
                runtime.handle().clone(),
                tiles.clone(),
                #[cfg(desktop)]
                remote_images.clone(),
            ))
        })
        .map_err(classify_open_error)?;

    let store_id = store.store_id();

    // From here the library is open on `runtime`. A step that fails closes it
    // before the runtime ends, so nothing of it is left running for the
    // runtime's shutdown to cancel under it.
    let opened = library_manager.clone();
    let started = (|| {
        let provider_configured = runtime
            .block_on(library_manager.is_sync_configured())
            .map_err(|error| BootstrapError::Config(error.to_string()))?;
        // A storage setup running as the library opens was cut past its
        // point of no return (opening undid any before it), and commits its
        // location only once sync's connection finishes it.
        let database_step = |error: bae_store::DbError| {
            let category = bae_diagnostics::database_category(&error);
            BootstrapError::of_step(category, &error, error.to_string())
        };
        let setup_finishing =
            runtime.block_on(sync_status.storage_setup_running()).map_err(database_step)?;
        runtime
            .block_on(sync_status.acknowledge_settled_storage_setups())
            .map_err(database_step)?;
        let connects = provider_configured || setup_finishing;
        let key_state = store
            .store_key_state()
            .map_err(crate::LibraryError::from)
            .map_err(classify_key_state_error)?;
        let locked = connects && key_state == coven::StoreKeyState::Locked;
        let advance_active_pointer = !locked;
        if locked {
            warn!("store key unavailable at startup; opening library locked");
            diagnostics.event(TelemetryEvent::Anomaly { kind: AnomalyKind::EncryptionKeyMissing });
        }

        // Install the sync-status and pending subscriptions before connection starts.
        // coven's status receiver may be subscribed before a provider connects, so the
        // attachment's first events cannot race the library/UI observers.
        timing
            .stage(library_id, "start library observation", || {
                library_manager.start()?;
                library_manager.follow_local_network(&local_network)
            })
            .map_err(|e| BootstrapError::Internal(e.to_string()))?;

        // Sync starts before the frontend owner exists, so no read that needs
        // storage can come first: coven's storage is connecting from here, and
        // a cover the first screen asks for waits for the connection instead
        // of failing as a library with no storage does. Starting never waits
        // on the network, and its failures flow through the sync-status
        // subscription installed above. A later reconnect uses the direct
        // awaited attachment path.
        if connects && !locked {
            timing
                .stage(library_id, "start sync", || {
                    runtime.block_on(library_manager.start_sync_at_startup())
                })
                .map_err(|e| BootstrapError::Internal(e.to_string()))?;
        }

        // A fixture states what its watched folders hold, and nothing on disk
        // backs it, so reading them would replace it with what is there.
        #[cfg(desktop)]
        let reads_watched_folders = matches!(opening, Opening::Stored);
        match opening {
            Opening::Stored => {}
            #[cfg(any(test, feature = "test-utils", debug_assertions))]
            Opening::Fixture(fixture) => timing.stage(library_id, "write the fixture", || {
                runtime
                    .block_on(library_manager.write_fixture(&fixture))
                    .map_err(|error| BootstrapError::Internal(error.to_string()))
            })?,
        }

        // The in-core cpal/ffmpeg audio engine (cpal drives the sink on
        // desktop and iOS, AAudio on Android) and, on desktop, the import
        // pipeline, under the one owner of the opened library.
        let library = timing
            .stage(library_id, "start library services", || {
                runtime.block_on(start_library_services(
                    library_manager,
                    transfers,
                    store,
                    records,
                    #[cfg(desktop)]
                    cover_lists,
                    profiles,
                    membership,
                    sync_status,
                    #[cfg(desktop)]
                    catalogs,
                    #[cfg(desktop)]
                    import_tables,
                    #[cfg(desktop)]
                    import_list,
                    closing,
                    Arc::clone(&clock),
                    ids,
                    files,
                    diagnostics.clone(),
                    runtime.handle().clone(),
                    remote_images,
                    #[cfg(desktop)]
                    tiles,
                    #[cfg(not(desktop))]
                    providers,
                    position_update_interval_ms,
                    restore_playback,
                    Arc::new(bae_playback::WallPlaybackClock::new(Arc::clone(&clock))),
                    playback_output,
                    discovery,
                    device_secrets,
                ))
            })
            .map_err(|error| {
                BootstrapError::of_step(error.category(), &error, error.to_string())
            })?;

        info!("Application services initialized for library '{library_id}'");
        diagnostics.event(TelemetryEvent::AppStarted {});

        #[cfg(desktop)]
        if reads_watched_folders {
            timing
                .stage(library_id, "request watched-folder scan", || {
                    runtime.block_on(library.import().scan_watched_folders())
                })
                .map_err(|error| {
                    BootstrapError::of_step(error.category(), &error, error.to_string())
                })?;
        }

        Ok((library, advance_active_pointer))
    })();
    let (library, advance_active_pointer) = match started {
        Ok(started) => started,
        Err(error) => {
            if let Err(closing) = runtime.block_on(opened.close()) {
                diagnostics.report_failure("close the library a failed open left open", &closing);
            }
            return Err(error);
        }
    };
    drop(opened);
    Ok((library, advance_active_pointer, store_id))
}

#[cfg(test)]
#[path = "opening_tests.rs"]
mod tests;
