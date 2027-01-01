//! Process registrations and the runtime used before a library is open.
use crate::handle::{root, AppHandle};
use crate::{BridgeAppDir, BridgeDiagnostics};
#[cfg(feature = "memory-storage")]
use bae_app_base::MemoryStorage;
use bae_app_base::{
    BootstrapError, LibrarySource, OpenFailure, ReceiverDiscovery, RegisteredLibrary,
};
use bae_bridge_shared::{BridgeError, BridgeOpenError};
use bae_diagnostics::{AppStartFailureKind, Diagnostics, ErrorFields, TelemetryEvent};
use bae_own_computer::LocalNetwork;
use std::sync::{Arc, Mutex};

const HOST_LOCK: &str = "host registrations lock";

/// What a library's playback plays on.
enum Speaker {
    /// The system's output device, shared as the platform's audio focus says.
    System(bae_playback::AudioFocus),
    /// No device, for a test on a computer that may have none.
    #[cfg(all(feature = "test-utils", desktop))]
    Silent,
}

#[derive(uniffi::Object)]
pub struct BridgeHost {
    /// Where the host reports bugs and a failed open: the sink the app built
    /// at launch.
    diagnostics: Diagnostics,
    app_dir: bae_app_dir::AppDir,
    /// This device's libraries and its own secrets as coven keeps them,
    /// under `app_dir`.
    coven: coven::Coven,
    /// The wall clock every library this host builds or opens reads, and the
    /// ids that clock times: one pair for the host and each of its libraries.
    clock: coven::ClockRef,
    ids: coven::IdSourceRef,
    /// The libraries this host keeps in in-memory storage.
    #[cfg(feature = "memory-storage")]
    memory_storage: Arc<MemoryStorage>,
    /// The installation's places for open files, which every library this
    /// host opens shares.
    files: coven::FileBudget,
    runtime: Option<tokio::runtime::Runtime>,
    /// Where the host's own calls run, on `runtime`.
    operations: bae_bridge_shared::OperationRuntime,
    oauth_clients: Mutex<coven::OAuthClients>,
    #[cfg(not(desktop))]
    presenter: Mutex<Option<Arc<dyn coven::OAuthPresenter>>>,
    /// bae's relay, where this build has one.
    relay: Option<coven::Relay>,
    /// The phone's key for the relay, once the app handed the host what uses it.
    #[cfg(all(feature = "oauth-providers", not(desktop)))]
    phone_key: Mutex<Option<Arc<bae_own_computer::PhoneKey>>>,
    /// What every library's playback plays on.
    speaker: Speaker,
    receiver_discovery: ReceiverDiscovery,
    /// Where this process finds the computer that keeps a library, before a
    /// library is open and while one is.
    local_network: LocalNetwork,
    /// The libraries this host has open and the stores still closing, so a
    /// call that names a store reaches its open library, or waits for its
    /// close.
    library_sessions: Arc<LibrarySessions>,
}

impl Drop for BridgeHost {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

impl BridgeHost {
    /// Bootstrap the library on `handle`, a store a create, restore, join or
    /// device reset left open. A bootstrap failure ships `app_start_failed`
    /// before the error returns as the `BridgeOpenError` case that names what
    /// the app offers next, as an open by id's does.
    pub(crate) fn open_prepared(
        self: &Arc<Self>,
        handle: coven::CovenHandle,
        restore: bool,
    ) -> Result<Arc<crate::AppHandle>, BridgeOpenError> {
        self.open(LibrarySource::Prepared(handle), restore)
    }

    /// Bootstrap the library `library_id` with this host's sink, its open's
    /// steps written into `opening`'s stream. A bootstrap failure ships
    /// `app_start_failed` through it before the error returns as the
    /// `BridgeOpenError` case that names what the app offers next.
    pub(crate) fn open_app(
        self: &Arc<Self>,
        library_id: String,
        restore_playback: bool,
        opening: &crate::BridgeLibraryOpening,
    ) -> Result<Arc<AppHandle>, BridgeOpenError> {
        let library = self.registered(library_id, opening);
        self.open(LibrarySource::Registered(library), restore_playback)
    }

    /// [`Self::open_app`] with the fixture a debug UI test left at `fixture`
    /// written into the library before its services start.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn open_app_on_fixture(
        self: &Arc<Self>,
        fixture: std::path::PathBuf,
        library_id: String,
        restore_playback: bool,
        opening: &crate::BridgeLibraryOpening,
    ) -> Result<Arc<AppHandle>, BridgeOpenError> {
        let library = self.registered(library_id, opening);
        self.open(LibrarySource::Fixture { path: fixture, library }, restore_playback)
    }

    /// The registered library `library_id` as this host opens it, its open's
    /// steps written into `opening`'s stream.
    fn registered(
        &self,
        library_id: String,
        opening: &crate::BridgeLibraryOpening,
    ) -> RegisteredLibrary {
        RegisteredLibrary {
            library_id,
            builder: self.library_builder(),
            on_progress: Box::new(opening.report()),
        }
    }

    /// Open the library `source` names through this build's composition root,
    /// and start the handle over it.
    fn open(
        self: &Arc<Self>,
        source: LibrarySource,
        restore_playback: bool,
    ) -> Result<Arc<AppHandle>, BridgeOpenError> {
        root::bootstrap(
            source,
            self.app_dir.clone(),
            bae_playback::POSITION_REPORT_INTERVAL_MS,
            restore_playback,
            self.playback_output(),
            self.receiver_discovery,
            self.local_network.clone(),
            #[cfg(desktop)]
            self.relay.is_some(),
            &self.coven,
            self.diagnostics.clone(),
            self.clock.clone(),
            self.files.clone(),
            self.ids.clone(),
            start_handle(self.clone(), self.diagnostics.clone()),
        )
        .map(Arc::new)
        .map_err(|failure| {
            self.start_failed(failure.error());
            open_failure_to_bridge(failure)
        })
    }

    /// Ship `app_start_failed` for `error` through this host's sink.
    fn start_failed(&self, error: &BootstrapError) {
        self.diagnostics
            .event(TelemetryEvent::AppStartFailed { kind: app_start_failure_kind(error) });
    }

    /// The output of an opening library's playback.
    fn playback_output(&self) -> bae_app_base::PlaybackOutput {
        match &self.speaker {
            Speaker::System(audio_focus) => {
                bae_app_base::PlaybackOutput::System(audio_focus.clone())
            }
            #[cfg(all(feature = "test-utils", desktop))]
            Speaker::Silent => {
                bae_app_base::PlaybackOutput::Device(Box::new(bae_playback::SilentAudioDevice))
            }
        }
    }

    /// Close `handle`, a store an [`crate::OpenedLibrary`] held and was
    /// released with, on a thread of its own, recorded so a call that opens or
    /// removes the store waits for it. Dropping the handle alone would leave
    /// the store closing on this host's runtime with nothing to wait on, and
    /// a removal that followed would find it still held. A close that fails
    /// is reported as a bug: no caller is left to hear it.
    pub(crate) fn close_released(self: &Arc<Self>, handle: coven::CovenHandle) {
        let store = handle.store_id();
        let host = Arc::clone(self);
        // Moved into the thread, so the close ends with it, or with the
        // thread that could not start.
        let closing = self.library_sessions.closing(store);
        let started = self.diagnostics.spawn_thread_reported(
            "bae-store-close",
            move || {
                let runtime = host
                    .runtime
                    .as_ref()
                    .expect("a host that is still referenced holds its runtime")
                    .handle()
                    .clone();
                if let Err(error) = runtime.block_on(handle.close()) {
                    let error = coven::task::reported(&host.diagnostics, error);
                    host.diagnostics
                        .report_failure("close the store a released library held", &error);
                }
                drop(closing);
            },
            // The close's guard drops as the panic unwinds, ending the close
            // the host's record holds.
            |_| {},
        );
        if let Err(error) = started {
            self.diagnostics.report_bug_logged_as(
                "close the store a released library held",
                &format_args!("its thread could not start: {error}"),
                &ErrorFields::of(&error),
            );
        }
    }

    /// Wait until `store` has closed, if its library is closing, before a
    /// call opens, reads or removes the store. Blocks, so it runs off any
    /// async runtime.
    pub(crate) fn wait_for_closing(&self, store: coven::StoreId) {
        self.library_sessions.wait(store);
    }

    /// [`Self::wait_for_closing`] from an async call on the host's runtime.
    pub(crate) async fn closed(self: &Arc<Self>, store: coven::StoreId) -> Result<(), BridgeError> {
        let host = Arc::clone(self);
        self.diagnostics
            .blocking("wait for a library to close", move || host.wait_for_closing(store))
            .await
            .map_err(BridgeError::unfinished)
    }

    /// Finish every recorded removal, on the caller's task, writing how many
    /// are done of how many there are to `steps`.
    async fn finish_removals_now(
        &self,
        steps: &crate::screens::SetupSteps,
    ) -> Result<(), BridgeError> {
        Ok(bae_app_base::finish_removals(
            &self.app_dir,
            &self.coven,
            &self.diagnostics,
            &|done, total| {
                steps.step(bae_bridge_shared::BridgeSetupStep::FinishingRemovals, done, total)
            },
        )
        .await?)
    }

    /// Remove `store`, which isn't open, without opening it, on the caller's
    /// task.
    async fn remove_unopenable_library_now(
        &self,
        store: coven::StoreId,
        steps: &crate::screens::ClosingSteps,
    ) -> Result<(), bae_app_base::LibraryRemovalError> {
        bae_app_base::remove_unopenable_library(
            &self.app_dir,
            &self.coven,
            &self.diagnostics,
            store,
            &|step| steps.core(step),
        )
        .await
    }

    /// Finish removing `store`, whose removal stopped partway, on the
    /// caller's task.
    async fn finish_deletion_now(
        &self,
        store: coven::StoreId,
        steps: &crate::screens::ClosingSteps,
    ) -> Result<(), bae_app_base::LibraryRemovalError> {
        bae_app_base::finish_deletion(
            &self.app_dir,
            &self.coven,
            self.library_builder(),
            &self.diagnostics,
            store,
            &|step| steps.core(step),
        )
        .await
    }

    /// Remove the open library `library`, which this host opened, on
    /// the caller's task. A store whose close fails after this device left
    /// it is discarded from this host's installation.
    pub(crate) async fn remove_open_library(
        &self,
        library: &root::RootLibrary,
        steps: &crate::screens::ClosingSteps,
    ) -> Result<(), bae_app_base::LibraryRemovalError> {
        library.remove(&self.coven, &|step| steps.core(step)).await
    }

    /// The builder of a library on this host, whether it creates, restores,
    /// joins, pairs, resets or opens it.
    fn library_builder(&self) -> coven::CovenBuilder {
        let builder = bae_store::store_builder(&self.coven, self.clock.clone(), self.ids.clone())
            .oauth_clients(self.oauth_clients.lock().expect(HOST_LOCK).clone())
            .computer_finder(Arc::new(self.local_network.clone()));
        #[cfg(feature = "memory-storage")]
        let builder = self.memory_storage.connect(builder);
        let builder = self.at_relay(builder);
        #[cfg(desktop)]
        {
            builder.oauth_presenter(Arc::new(coven::DesktopOAuthPresenter))
        }
        #[cfg(not(desktop))]
        {
            match self.presenter.lock().expect(HOST_LOCK).clone() {
                Some(presenter) => builder.oauth_presenter(presenter),
                None => builder,
            }
        }
    }

    fn start(
        diagnostics: Diagnostics,
        app_dir: Arc<BridgeAppDir>,
        coven: coven::Coven,
        files: coven::FileBudget,
        clock: coven::ClockRef,
        ids: coven::IdSourceRef,
        #[cfg(feature = "memory-storage")] memory_storage: Arc<MemoryStorage>,
        speaker: Speaker,
        receiver_discovery: ReceiverDiscovery,
        local_network: LocalNetwork,
    ) -> Result<Arc<Self>, BridgeError> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_stack_size(16 * 1024 * 1024)
            .enable_all()
            .build()
            .map_err(|error| {
                BridgeError::categorized(bae_diagnostics::UiErrorCategory::Internal, &error)
            })?;
        let operations =
            bae_bridge_shared::OperationRuntime::new(runtime.handle().clone(), diagnostics.clone());
        Ok(Arc::new(Self {
            diagnostics,
            operations,
            app_dir: app_dir.core().clone(),
            coven,
            clock,
            ids,
            #[cfg(feature = "memory-storage")]
            memory_storage,
            files,
            runtime: Some(runtime),
            oauth_clients: Mutex::new(coven::OAuthClients::new(None, None)),
            #[cfg(not(desktop))]
            presenter: Mutex::new(None),
            relay: relay::of_build(),
            #[cfg(all(feature = "oauth-providers", not(desktop)))]
            phone_key: Mutex::new(None),
            speaker,
            receiver_discovery,
            local_network,
            library_sessions: LibrarySessions::new(),
        }))
    }
}

/// A host whose keys and credentials stay in an in-memory keychain for this
/// process: the debug apps' UI tests start it so they never touch the
/// device's keychain. On the desktop any app plays without asking for the
/// speaker.
#[cfg(all(any(test, feature = "test-keyring"), desktop))]
#[uniffi::export]
impl BridgeHost {
    #[uniffi::constructor]
    pub fn with_test_keyring(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
    ) -> Result<Arc<Self>, BridgeError> {
        #[cfg(feature = "memory-storage")]
        let memory_storage = Arc::new(MemoryStorage::of_build(diagnostics.memory_locations()));
        Self::start_with_test_keyring(
            diagnostics,
            app_dir,
            Speaker::System(bae_playback::AudioFocus::Unshared),
            #[cfg(feature = "memory-storage")]
            memory_storage,
        )
    }
}

#[cfg(all(any(test, feature = "test-keyring"), feature = "test-utils", desktop))]
impl BridgeHost {
    /// [`Self::with_test_keyring`]'s host, whose libraries play to no device: the GPUI
    /// app's tests run on a computer with no sound device.
    pub fn with_test_keyring_and_no_speaker(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
    ) -> Result<Arc<Self>, BridgeError> {
        #[cfg(feature = "memory-storage")]
        let memory_storage = Arc::new(MemoryStorage::of_build(diagnostics.memory_locations()));
        Self::start_with_test_keyring(
            diagnostics,
            app_dir,
            Speaker::Silent,
            #[cfg(feature = "memory-storage")]
            memory_storage,
        )
    }
}

/// A phone's host whose keys and credentials stay in an in-memory keychain
/// for this process, holding the system's audio focus or audio session as
/// the phone's own host does.
#[cfg(all(any(test, feature = "test-keyring"), not(desktop)))]
#[uniffi::export]
impl BridgeHost {
    #[uniffi::constructor]
    pub fn with_test_keyring(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
        audio_focus: Box<dyn bae_bridge_playback::BridgeAudioFocus>,
    ) -> Result<Arc<Self>, BridgeError> {
        let audio_focus =
            bae_bridge_playback::PlatformAudioFocus::new(audio_focus, diagnostics.core().clone());
        #[cfg(feature = "memory-storage")]
        let memory_storage = Arc::new(MemoryStorage::of_build(diagnostics.memory_locations()));
        Self::start_with_test_keyring(
            diagnostics,
            app_dir,
            Speaker::System(bae_playback::AudioFocus::Shared(Arc::new(audio_focus))),
            #[cfg(feature = "memory-storage")]
            memory_storage,
        )
    }
}

#[cfg(any(test, feature = "test-keyring"))]
impl BridgeHost {
    /// Start a host over `app_dir` whose keys stay in an in-memory keychain,
    /// playing on `speaker`.
    fn start_with_test_keyring(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
        speaker: Speaker,
        #[cfg(feature = "memory-storage")] memory_storage: Arc<MemoryStorage>,
    ) -> Result<Arc<Self>, BridgeError> {
        let (clock, ids) = diagnostics.sources();
        let diagnostics = diagnostics.core().clone();
        let files = coven::FileBudget::under_descriptor_limit();
        let coven = coven::Coven::in_memory_sharing(
            app_dir.core().coven_app_dir(),
            diagnostics.bug_sink(),
            files.clone(),
        );
        #[cfg(all(debug_assertions, desktop))]
        let receiver_discovery = ReceiverDiscovery::Empty;
        #[cfg(not(all(debug_assertions, desktop)))]
        let receiver_discovery = ReceiverDiscovery::App;
        let local_network = LocalNetwork::empty(diagnostics.clone());
        Self::start(
            diagnostics,
            app_dir,
            coven,
            files,
            clock,
            ids,
            #[cfg(feature = "memory-storage")]
            memory_storage,
            speaker,
            receiver_discovery,
            local_network,
        )
    }
}

/// The desktop's host: any app plays without asking for the speaker.
#[cfg(desktop)]
#[uniffi::export]
impl BridgeHost {
    #[uniffi::constructor]
    pub fn new(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
    ) -> Result<Arc<Self>, BridgeError> {
        let (clock, ids) = diagnostics.sources();
        #[cfg(feature = "memory-storage")]
        let memory_storage = Arc::new(MemoryStorage::of_build(diagnostics.memory_locations()));
        let diagnostics = diagnostics.core().clone();
        let files = coven::FileBudget::under_descriptor_limit();
        let coven = installation(&diagnostics, app_dir.core(), files.clone())?;
        let local_network = LocalNetwork::new(diagnostics.clone(), None);
        Self::start(
            diagnostics,
            app_dir,
            coven,
            files,
            clock,
            ids,
            #[cfg(feature = "memory-storage")]
            memory_storage,
            Speaker::System(bae_playback::AudioFocus::Unshared),
            ReceiverDiscovery::App,
            local_network,
        )
    }
}

/// A phone's host, holding the system's audio focus (Android) or audio
/// session (iOS), which every library's playback asks before it starts, and
/// Android's multicast lock, which each search of the local network takes. iOS
/// has no such lock.
#[cfg(not(desktop))]
#[uniffi::export]
impl BridgeHost {
    #[uniffi::constructor]
    pub fn new(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
        audio_focus: Box<dyn bae_bridge_playback::BridgeAudioFocus>,
        multicast: Option<Box<dyn BridgeMulticastLock>>,
    ) -> Result<Arc<Self>, BridgeError> {
        let (clock, ids) = diagnostics.sources();
        #[cfg(feature = "memory-storage")]
        let memory_storage = Arc::new(MemoryStorage::of_build(diagnostics.memory_locations()));
        let diagnostics = diagnostics.core().clone();
        let files = coven::FileBudget::under_descriptor_limit();
        let coven = installation(&diagnostics, app_dir.core(), files.clone())?;
        let audio_focus =
            bae_bridge_playback::PlatformAudioFocus::new(audio_focus, diagnostics.clone());
        let local_network = local_network::phone(multicast, diagnostics.clone());
        Self::start(
            diagnostics,
            app_dir,
            coven,
            files,
            clock,
            ids,
            #[cfg(feature = "memory-storage")]
            memory_storage,
            Speaker::System(bae_playback::AudioFocus::Shared(Arc::new(audio_focus))),
            ReceiverDiscovery::App,
            local_network,
        )
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl BridgeHost {
    pub async fn list_libraries(
        self: Arc<Self>,
    ) -> Result<crate::BridgeLibraryListing, BridgeError> {
        self.operations
            .clone()
            .run("BridgeHost.list_libraries", move || async move {
                Ok(self.read_libraries(None).await?.listing)
            })
            .await
    }

    /// A recorded removal that never finished, read from its record so it
    /// outlives the process that started it.
    pub async fn unfinished_removal(
        self: Arc<Self>,
    ) -> Result<Option<crate::BridgeUnfinishedRemoval>, BridgeError> {
        self.operations
            .clone()
            .run("BridgeHost.unfinished_removal", move || async move {
                let removal = bae_app_base::UnfinishedRemoval::find(
                    &self.app_dir,
                    &self.coven,
                    &self.diagnostics,
                )
                .await?;
                Ok(removal.map(|removal| {
                    crate::BridgeUnfinishedRemoval::new(
                        BridgeError::diagnostic(
                            bae_bridge_shared::BridgeErrorCategory::from_core(removal.category()),
                            &removal,
                        ),
                        removal.files_remain(),
                    )
                }))
            })
            .await
    }

    /// What the person should know before removing the library `library_id`,
    /// which isn't open. Asking opens the library, and the open's steps are
    /// written into `opening`'s stream.
    pub async fn before_removal(
        self: Arc<Self>,
        library_id: String,
        opening: Arc<crate::BridgeLibraryOpening>,
    ) -> Result<crate::BridgeBeforeRemoval, BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        let builder = self.library_builder();
        let report = opening.report();
        let clock = self.clock.clone();
        self.operations
            .clone()
            .run("BridgeHost.before_removal", move || async move {
                self.closed(store).await?;
                let before =
                    bae_app_base::before_removal(builder, store, report, clock, &self.diagnostics)
                        .await?;
                Ok(crate::BridgeBeforeRemoval::from_core(before))
            })
            .await
    }

    /// How the library `library_id` stands with its storage: its sync state,
    /// when it last synced and whether it holds unsent changes. A library
    /// this host has open answers from its live sync status; any other is read
    /// as it last stood, without opening it, once a close of it under way has
    /// ended.
    pub async fn library_standing(
        self: Arc<Self>,
        library_id: String,
    ) -> Result<bae_bridge_shared::BridgeLibraryStanding, BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        if let Some(standing) = self.library_sessions.open_standing(store).await {
            return standing;
        }
        self.operations
            .clone()
            .run("BridgeHost.library_standing", move || async move {
                self.closed(store).await?;
                Ok(bae_bridge_shared::BridgeLibraryStanding::from_core(
                    bae_app_base::closed_library_standing(
                        &self.app_dir,
                        &self.coven,
                        store,
                        &self.diagnostics,
                    )
                    .await?,
                ))
            })
            .await
    }

    /// Remove the library `library_id`, which can't open, without opening it,
    /// losing whatever this device hadn't sent. Each step the removal runs is
    /// written to `closing`'s stream, when the app shows the removal.
    pub async fn remove_unopenable_library(
        self: Arc<Self>,
        library_id: String,
        closing: Option<Arc<crate::BridgeLibraryClosing>>,
    ) -> Result<crate::BridgeLibraryRemoval, BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        let steps = crate::screens::ClosingFeed::new(closing).steps();
        self.operations
            .clone()
            .run_to_completion(
                self.clone(),
                "remove a library that can't open",
                move || async move {
                    self.closed(store).await?;
                    crate::BridgeLibraryRemoval::from_core(
                        self.remove_unopenable_library_now(store, &steps).await,
                    )
                },
            )
            .await
    }

    /// Finish removing the library `library_id`, whose removal stopped
    /// partway and which never opens again: this device tells the library's
    /// other devices it left, if it hadn't, then its copy is deleted. Each
    /// step is written to `closing`'s stream, when the app shows the removal.
    pub async fn finish_deletion(
        self: Arc<Self>,
        library_id: String,
        closing: Option<Arc<crate::BridgeLibraryClosing>>,
    ) -> Result<crate::BridgeLibraryRemoval, BridgeError> {
        let store = bae_bridge_shared::from_app::store(&library_id)?;
        let steps = crate::screens::ClosingFeed::new(closing).steps();
        self.operations
            .clone()
            .run_to_completion(self.clone(), "finish removing a library", move || async move {
                self.closed(store).await?;
                crate::BridgeLibraryRemoval::from_core(
                    self.finish_deletion_now(store, &steps).await,
                )
            })
            .await
    }

    /// Complete every recorded removal, writing how many are done of how
    /// many there are into `setup`'s stream, and answer how it ended:
    /// `Removed` once every record is finished, and `Unfinished` with why
    /// while files can remain, whatever stopped it. Safe to run again after
    /// any failure.
    pub async fn finish_removals(
        self: Arc<Self>,
        setup: Arc<crate::BridgeLibrarySetup>,
    ) -> crate::BridgeLibraryRemoval {
        let finished = self
            .operations
            .clone()
            .run_to_completion(self.clone(), "finish library removals", move || async move {
                let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
                // Uncounted until the removal records are read.
                steps.uncounted(bae_bridge_shared::BridgeSetupStep::FinishingRemovals);
                self.finish_removals_now(&steps).await
            })
            .await;
        crate::BridgeLibraryRemoval::from_finishing(finished)
    }

    /// Create a library, named `name` or a generated name, with its creator,
    /// `creator_name`, as its first member and their profile, with this
    /// device named `device_name`; its one step written into `setup`'s
    /// stream. A blank `creator_name` fails the call before anything is made.
    pub async fn create_library(
        self: Arc<Self>,
        name: Option<String>,
        creator_name: String,
        device_name: String,
        setup: Arc<crate::BridgeLibrarySetup>,
    ) -> Result<Arc<crate::OpenedLibrary>, BridgeError> {
        let builder = self.library_builder();
        let creator = bae_bridge_shared::from_app::name(&creator_name)?;
        let steps = crate::screens::SetupFeed::new(Some(setup.clone())).steps();
        let name = match name {
            Some(name) => bae_bridge_shared::from_app::name(&name)?,
            None => bae_app_base::library_name::generate_library_name(),
        };
        self.operations
            .clone()
            .run_to_completion(self.clone(), "create library", move || async move {
                steps.uncounted(bae_bridge_shared::BridgeSetupStep::CreatingLibrary);
                let handle = bae_app_base::create_library(
                    builder,
                    name,
                    creator,
                    &device_name,
                    &self.diagnostics,
                )
                .await?;
                Ok(Arc::new(crate::OpenedLibrary::new(handle, self)))
            })
            .await
    }
}

impl BridgeHost {
    /// `list_libraries`, with whether the listing has the library `asked` names.
    pub async fn list_libraries_asking(
        self: Arc<Self>,
        asked: Option<String>,
    ) -> Result<crate::BridgeAskedLibraryListing, BridgeError> {
        self.operations
            .clone()
            .run("BridgeHost.list_libraries_asking", move || async move {
                self.read_libraries(asked).await
            })
            .await
    }

    /// The libraries on this device, with whether they include the one `asked` names.
    async fn read_libraries(
        &self,
        asked: Option<String>,
    ) -> Result<crate::BridgeAskedLibraryListing, BridgeError> {
        let listing = self.app_dir.discover_libraries(&self.coven, &self.diagnostics).await?;
        let asked = asked.map(|id| crate::BridgeAskedLibrary { listed: listing.lists(&id), id });
        Ok(crate::BridgeAskedLibraryListing {
            listing: crate::BridgeLibraryListing::from_core(listing)?,
            asked,
        })
    }
}

#[cfg(feature = "oauth-providers")]
#[uniffi::export]
impl BridgeHost {
    pub fn set_oauth_clients(&self, clients: crate::BridgeOAuthClients) {
        *self.oauth_clients.lock().expect(HOST_LOCK) = coven::OAuthClients::new(
            clients.dropbox_app_key.map(|app_key| coven::DropboxClients::FullDropbox { app_key }),
            clients.onedrive_client_id,
        );
    }
}

#[cfg(all(feature = "oauth-providers", not(desktop)))]
#[uniffi::export]
impl BridgeHost {
    pub fn set_oauth_presenter(
        &self,
        redirects: crate::BridgeOAuthRedirects,
        callback: Box<dyn crate::OAuthPresenterCallback>,
    ) {
        *self.presenter.lock().expect(HOST_LOCK) = Some(Arc::new(
            crate::oauth::NativeOAuthPresenter::new(redirects, callback, self.diagnostics.clone()),
        ));
    }
}

/// Keep SQLite's temporary tables in the app's cache folder, `directory`.
/// The Android app calls it at launch, before the host opens any library.
/// The phones' build on a desktop host (`bae_phone`), whose exports are the
/// Android build's, has it too.
#[cfg(any(target_os = "android", bae_phone))]
#[uniffi::export]
pub fn set_temporary_directory(directory: String) -> Result<(), BridgeError> {
    bae_app_base::set_temporary_directory(std::path::Path::new(&directory))
        .map_err(|error| BridgeError::categorized(error.category(), &error))
}

/// Open the library `library_id`, writing the open's steps into `opening`'s
/// stream. A failed open returns the `BridgeOpenError` case that names what
/// the app offers next.
#[uniffi::export]
pub fn init_app(
    library_id: String,
    restore_playback: bool,
    host: Arc<BridgeHost>,
    opening: Arc<crate::BridgeLibraryOpening>,
) -> Result<Arc<crate::AppHandle>, BridgeOpenError> {
    let store = registered_store(&library_id)?;
    host.wait_for_closing(store);
    host.open_app(library_id, restore_playback, &opening)
}

#[cfg(feature = "test-hooks")]
#[uniffi::export]
pub fn init_app_on_fixture(
    library_id: String,
    restore_playback: bool,
    fixture_path: String,
    host: Arc<BridgeHost>,
    opening: Arc<crate::BridgeLibraryOpening>,
) -> Result<Arc<crate::AppHandle>, BridgeOpenError> {
    let store = registered_store(&library_id)?;
    host.wait_for_closing(store);
    host.open_app_on_fixture(fixture_path.into(), library_id, restore_playback, &opening)
}

/// The store that `library_id` names. When the id names no store,
/// `registered_store` returns `BridgeOpenError::Failed`, which offers the app
/// no recovery.
fn registered_store(library_id: &str) -> Result<coven::StoreId, BridgeOpenError> {
    bae_bridge_shared::from_app::store(library_id)
        .map_err(|error| BridgeOpenError::Failed { error })
}

/// This device's libraries as coven keeps them under `app_dir`, their
/// keys in the OS keychain, which building it opens. A keychain coven
/// can't reach ships `keyring_init_failed` through this sink and fails
/// as a keyring error.
fn installation(
    diagnostics: &Diagnostics,
    app_dir: &bae_app_dir::AppDir,
    files: coven::FileBudget,
) -> Result<coven::Coven, BridgeError> {
    app_dir.coven(diagnostics.bug_sink(), files).map_err(|error| {
        diagnostics.event(TelemetryEvent::KeyringInitFailed {});
        BridgeError::categorized(
            bae_diagnostics::UiErrorCategory::Keyring,
            &bae_diagnostics::ByCause(&error),
        )
    })
}

fn app_start_failure_kind(error: &BootstrapError) -> AppStartFailureKind {
    match error {
        BootstrapError::LibraryNotFound(_) => AppStartFailureKind::LibraryNotFound,
        BootstrapError::Config(_) => AppStartFailureKind::Config,
        BootstrapError::Database(_)
        | BootstrapError::Busy(_)
        | BootstrapError::Damaged(_)
        | BootstrapError::DiskFull(_) => AppStartFailureKind::Database,
        BootstrapError::Internal(_) => AppStartFailureKind::Internal,
        BootstrapError::KeyringUnavailable => AppStartFailureKind::KeyringUnavailable,
        BootstrapError::KeychainEntitlementMissing(_) => {
            AppStartFailureKind::KeychainEntitlementMissing
        }
        BootstrapError::ReplacementUnfinished(_) => AppStartFailureKind::ReplacementUnfinished,
        BootstrapError::DeletionUnfinished => AppStartFailureKind::DeletionUnfinished,
    }
}

/// A bootstrap failure in the class core gave it, with its text as the
/// untranslated detail; a library that isn't there crosses as not found.
fn bootstrap_error_to_bridge(e: BootstrapError) -> BridgeError {
    match e.ui_error() {
        Ok(error) => BridgeError::from_core(error),
        Err(id) => BridgeError::NotFound {
            entity: bae_bridge_shared::BridgeEntityKind::Library,
            id: id.to_string(),
        },
    }
}

/// A failed open of a registered library as the `BridgeOpenError` case that
/// names what the app offers next, each carrying the failure as a bridge
/// error: a reset that is offered or stopped partway says where it loads the
/// library from, and a restore or removal that stopped partway says so.
fn open_failure_to_bridge(failure: OpenFailure) -> BridgeOpenError {
    match failure {
        OpenFailure::ResetOffered { from, error } => BridgeOpenError::ResetOffered {
            from: bae_bridge_shared::BridgeStoredAt::from_core(from),
            error: bootstrap_error_to_bridge(error),
        },
        OpenFailure::ResetUnfinished { from, error } => BridgeOpenError::ResetUnfinished {
            from: bae_bridge_shared::BridgeStoredAt::from_core(from),
            error: bootstrap_error_to_bridge(error),
        },
        OpenFailure::Failed(
            error @ BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Restore),
        ) => BridgeOpenError::RestoreUnfinished { error: bootstrap_error_to_bridge(error) },
        OpenFailure::Failed(error @ BootstrapError::DeletionUnfinished) => {
            BridgeOpenError::DeletionUnfinished { error: bootstrap_error_to_bridge(error) }
        }
        OpenFailure::Failed(error @ BootstrapError::KeyringUnavailable) => {
            BridgeOpenError::KeychainLocked { error: bootstrap_error_to_bridge(error) }
        }
        OpenFailure::Failed(error) => {
            BridgeOpenError::Failed { error: bootstrap_error_to_bridge(error) }
        }
    }
}

/// This device's own secrets, as the dev reset's test sets one and reads it
/// back.
#[cfg(all(test, feature = "dev-reset", unix, desktop))]
impl BridgeHost {
    pub(crate) fn set_device_secret(&self, name: &str, value: &str) {
        self.coven.set_device_secret(name, value).expect("the test keychain keeps it");
    }

    pub(crate) fn device_secret(&self, name: &str) -> Option<String> {
        self.coven.device_secret(name).expect("the test keychain reads it")
    }
}

/// What a bootstrap runs once the library is open: record it in `host`'s
/// open libraries and start the handle for `host` over it, its work run
/// under `diagnostics`.
pub(crate) fn start_handle(
    host: Arc<crate::BridgeHost>,
    diagnostics: Diagnostics,
) -> impl FnOnce(
    root::RootLibrary,
    tokio::runtime::Runtime,
) -> Result<AppHandle, bae_app_base::BootstrapError>
       + Send
       + 'static {
    move |opened, runtime| {
        let library = root::open_library(&opened);
        // The library is in the host's record from here, until its session
        // begins to close.
        let record = host.library_sessions.open(
            library.store().store_id(),
            Arc::new(library_sessions::OpenLibrary::new(
                library.clone(),
                bae_bridge_shared::OperationRuntime::new(
                    runtime.handle().clone(),
                    diagnostics.clone(),
                ),
            )),
        );
        Ok(AppHandle::start(opened, runtime, diagnostics, host, record))
    }
}

mod bootstrap;
pub use bootstrap::*;
mod local_network;
pub use local_network::*;
#[cfg(any(test, all(feature = "oauth-providers", not(desktop))))]
mod phone_attester;
#[cfg(any(test, all(feature = "oauth-providers", not(desktop))))]
pub use phone_attester::*;
mod library_sessions;
mod relay;
pub(crate) use library_sessions::{CloseUnderWay, LibrarySessions, OpenCalls, OpenRecord};
// The session tests stand in their own answer for an open library's standing.
#[cfg(test)]
pub(crate) use library_sessions::OpenStanding;
#[cfg(all(feature = "dev-reset", desktop, unix))]
mod dev_reset;
mod steps;
// An Android interaction test's copy of a host's libraries, which the
// phones' build on a desktop host makes and the Android app's debug build
// exports too, since both export the same bindings.
#[cfg(all(feature = "test-hooks", any(target_os = "android", bae_phone)))]
mod test_state;
#[cfg(all(feature = "test-hooks", any(target_os = "android", bae_phone)))]
pub use test_state::BridgeTestState;

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
