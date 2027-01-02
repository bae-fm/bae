//! What bae shows when it starts: the first library, its unfinished reset or
//! restore finished first, or the screen that says why none opened.

use super::dropbox_sign_in::DropboxSignIn;
use super::test_restore_resume::dropbox_library;
use bae_app_base::test_libraries::{connected_copy, stop_reset, stopped_reset, stopped_restore};
use bae_app_base::{
    bootstrap, BootstrapStatus, LibraryOpener, LibrarySource, LibraryStart, OpenFailure,
    OpenOutcome, RegisteredLibrary, RestoreFromCodeError, StartWork, Startup, StartupAnswer,
};
use bae_app_dir::{AppDir, LibraryState, SavedCode};
use bae_diagnostics::{Diagnostics, UiErrorCategory};
use bae_store::test_devices::{on_device_runtime, test_builder};
use bae_sync_status::StoredAt;
use bae_util::test_files::TestFolder;
use std::sync::{Arc, Mutex};
use tokio::sync::watch;

/// A device that bae starts on. Opening a library here answers its id, and
/// closes it again.
struct Device {
    directory: TestFolder,
    app_dir: AppDir,
    installation: coven::Coven,
    /// The storage its libraries sync with.
    storage: Option<Arc<coven::MemoryStorage>>,
    sign_in: Option<Arc<DropboxSignIn>>,
    worked: Mutex<Vec<StartWork>>,
    /// Whether a cancel could stop each finishing that said where it stands.
    cancellable: Mutex<Vec<bool>>,
    /// Cancels the running call once its finishing first says where it stands.
    cancels: Mutex<Option<watch::Sender<bool>>>,
}

impl Device {
    fn new() -> Self {
        let directory = TestFolder::new();
        let app_dir = AppDir::under_home(directory.path()).unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        Self {
            directory,
            app_dir,
            installation,
            storage: None,
            sign_in: None,
            worked: Mutex::default(),
            cancellable: Mutex::default(),
            cancels: Mutex::default(),
        }
    }

    /// The library of a person who replaced their keys on another device, and
    /// its storage: a restore of it over this device's copy stopped once
    /// coven recorded it.
    async fn with_stopped_restore() -> (Arc<Self>, coven::StoreId, Arc<coven::MemoryStorage>) {
        let device = Self::new();
        let (storage, store) = stopped_restore(&device.installation).await;
        device.synced_with(&storage, store)
    }

    /// A library on S3 whose reset on this device stopped once coven recorded
    /// it, with its storage.
    async fn with_stopped_reset() -> (Arc<Self>, coven::StoreId, Arc<coven::MemoryStorage>) {
        let device = Self::new();
        let (storage, store) = stopped_reset(&device.installation).await;
        device.synced_with(&storage, store)
    }

    /// This device, whose library `store` syncs with `storage`.
    fn synced_with(
        mut self,
        storage: &coven::MemoryStorage,
        store: coven::StoreId,
    ) -> (Arc<Self>, coven::StoreId, Arc<coven::MemoryStorage>) {
        let storage = Arc::new(storage.for_device());
        self.storage = Some(storage.clone());
        (Arc::new(self), store, storage)
    }

    /// A library kept on this device only, closed.
    async fn library(&self, name: &str) -> coven::StoreId {
        let handle = bae_app_base::create_library(
            self.builder(),
            bae_store::EnteredName::parse(name).unwrap(),
            bae_store::EnteredName::parse("Creator").unwrap(),
            "Test Device",
            &Diagnostics::noop(),
        )
        .await
        .unwrap();
        let store = handle.store_id();
        handle.close().await.unwrap();
        store
    }

    /// A library whose name coven can't read.
    fn unnamed_library(&self) -> coven::StoreId {
        let store = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
        self.installation.create_store_dir(store, &coven::UuidIds).unwrap();
        store
    }

    fn library_start(self: &Arc<Self>, cancel: watch::Receiver<bool>) -> LibraryStart<Self> {
        LibraryStart {
            app_dir: self.app_dir.clone(),
            coven: self.installation.clone(),
            diagnostics: Diagnostics::noop(),
            opener: self.clone(),
            cancel,
        }
    }

    async fn start(self: &Arc<Self>) -> Startup<coven::StoreId> {
        let (_sender, cancel) = watch::channel(false);
        self.library_start(cancel).start().await
    }

    /// Start bae, and cancel as soon as finishing a restore says where it
    /// stands.
    async fn start_and_cancel(self: &Arc<Self>) -> Startup<coven::StoreId> {
        let (sender, cancel) = watch::channel(false);
        *self.cancels.lock().unwrap() = Some(sender);
        self.library_start(cancel).start().await
    }

    fn worked(&self) -> Vec<StartWork> {
        self.worked.lock().unwrap().clone()
    }

    /// The state of the one library on this device.
    async fn listed(&self) -> LibraryState {
        let bugs = coven::task::HeardBugs::shared();
        let listing =
            self.app_dir.discover_libraries(&self.installation, bugs.as_ref()).await.unwrap();
        let [library] = &listing.libraries[..] else { panic!("one library: {listing:?}") };
        library.state.clone()
    }

    fn open_source(&self, source: LibrarySource) -> Result<coven::StoreId, OpenFailure> {
        bootstrap(
            source,
            self.app_dir.clone(),
            200,
            true,
            bae_app_base::PlaybackOutput::Device(Box::new(
                bae_playback::audio_output::FailingAudioDevice,
            )),
            bae_app_base::ReceiverDiscovery::Empty,
            bae_own_computer::LocalNetwork::empty(Diagnostics::noop()),
            &self.installation,
            Diagnostics::noop(),
            Arc::new(coven::SystemClock),
            coven::FileBudget::for_test(),
            Arc::new(coven::SequentialIds::new()),
            |library, runtime| {
                let store = library.store().store_id();
                runtime.block_on(library.close()).unwrap();
                Ok(store)
            },
        )
    }
}

impl LibraryOpener for Device {
    type Library = coven::StoreId;

    fn working(&self, work: StartWork) {
        self.worked.lock().unwrap().push(work);
    }

    fn finishing(&self, _: BootstrapStatus, cancellable: bool) {
        self.cancellable.lock().unwrap().push(cancellable);
        if let Some(cancel) = self.cancels.lock().unwrap().take() {
            cancel.send_replace(true);
        }
    }

    fn builder(&self) -> coven::CovenBuilder {
        let mut builder = test_builder(&self.installation);
        if let Some(storage) = &self.storage {
            builder = builder.storage_connector(storage.clone());
        }
        match &self.sign_in {
            Some(sign_in) => sign_in.configure(builder),
            None => builder,
        }
    }

    fn open(&self, store: coven::StoreId) -> Result<coven::StoreId, OpenFailure> {
        self.open_source(LibrarySource::Registered(RegisteredLibrary {
            library_id: store.to_string(),
            builder: self.builder(),
            on_progress: Box::new(|_| ()),
        }))
    }

    fn open_finished(&self, store: coven::CovenHandle) -> Result<coven::StoreId, OpenFailure> {
        self.open_source(LibrarySource::Prepared(store))
    }
}

/// A computer with no library shows the first screen, with nothing to say.
#[test]
fn a_device_with_no_library_answers_so() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());

        let started = device.start().await;

        assert!(matches!(started.answer, StartupAnswer::NoLibrary), "{started:?}");
        assert!(started.not_removed.is_none());
        assert_eq!(device.worked(), [StartWork::FindingLibraries]);
    });
}

/// The first library opens, and startup says what it does meanwhile.
#[test]
fn the_first_library_opens() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        let store = device.library("Household").await;

        let started = device.start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    store: first,
                    opened: OpenOutcome::Opened { library, warning: None },
                } if *first == store && *library == store
            ),
            "{started:?}"
        );
        assert_eq!(device.worked(), [StartWork::FindingLibraries, StartWork::Opening]);
    });
}

/// A first library whose settings can't be read can't open, so startup says
/// why and doesn't try.
#[test]
fn an_unreadable_first_library_answers_why() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        let store = device.library("Household").await;
        device.installation.store_dir(&store).damage_storage_settings();

        let started = device.start().await;

        assert!(
            matches!(&started.answer, StartupAnswer::Unreadable { store: first, .. } if *first == store),
            "{started:?}"
        );
        assert_eq!(device.worked(), [StartWork::FindingLibraries]);
    });
}

/// bae passes over a library whose name can't be read, though it was the one
/// open last, and opens the next one.
#[test]
fn a_library_whose_name_cannot_be_read_is_passed_over() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        device.app_dir.save_active_library(device.unnamed_library()).unwrap();
        let next = device.library("Household").await;

        let started = device.start().await;

        assert!(
            matches!(&started.answer, StartupAnswer::Library { store, .. } if *store == next),
            "{started:?}"
        );
    });
}

/// A device whose one library has a name that can't be read opens none, and
/// shows the first screen, which lists it.
#[test]
fn a_library_whose_name_cannot_be_read_does_not_open() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        device.unnamed_library();

        let started = device.start().await;

        assert!(matches!(started.answer, StartupAnswer::NoLibrary), "{started:?}");
        assert_eq!(device.worked(), [StartWork::FindingLibraries]);
    });
}

/// bae can't open its damaged copy of a library in storage, so startup answers
/// the reset that loads the library again, with the place it loads from.
#[test]
fn a_damaged_copy_answers_the_reset_with_its_place() {
    on_device_runtime(async || {
        let device = Device::new();
        let (_storage, store) = connected_copy(&device.installation).await;
        bae_preferences::plant_unknown_replay_gain_mode_for_test(device.directory.path());
        let device = Arc::new(device);

        let started = device.start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    store: first,
                    opened: OpenOutcome::Failed(OpenFailure::ResetOffered {
                        from: StoredAt::Cloud(coven::CloudProvider::S3),
                        ..
                    }),
                } if *first == store
            ),
            "{started:?}"
        );
    });
}

/// A reset that stopped partway finishes as bae starts, and the library it
/// loaded opens. No cancel can stop the reset.
#[test]
fn a_stopped_reset_finishes_and_the_library_opens() {
    on_device_runtime(async || {
        let (device, store, _) = Device::with_stopped_reset().await;

        let started = device.start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::Opened { library, warning: None },
                    ..
                } if *library == store
            ),
            "{started:?}"
        );
        assert!(matches!(device.listed().await, LibraryState::Openable(Some(_))));
        assert_eq!(
            device.worked(),
            [
                StartWork::FindingLibraries,
                StartWork::Opening,
                StartWork::FinishingReset(StoredAt::Cloud(coven::CloudProvider::S3)),
                StartWork::Opening,
            ]
        );
        let cancellable = device.cancellable.lock().unwrap();
        assert!(!cancellable.is_empty());
        assert!(cancellable.iter().all(|cancellable| !cancellable));
    });
}

/// Finishing a reset fails while storage can't be reached. Startup answers
/// that the reset is unfinished, with the place it loads from, and opening the
/// library finishes it once storage can be reached.
#[test]
fn a_reset_whose_finishing_failed_answers_why_with_its_place() {
    on_device_runtime(async || {
        let (device, store, storage) = Device::with_stopped_reset().await;
        storage.set_online(false);

        let started = device.start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::ResetUnfinished {
                        from: StoredAt::Cloud(coven::CloudProvider::S3),
                        error: RestoreFromCodeError::Restore(_),
                    },
                    ..
                }
            ),
            "{started:?}"
        );

        storage.set_online(true);
        let (_sender, cancel) = watch::channel(false);
        let opened = device.library_start(cancel).open(store).await;
        assert!(matches!(opened, OpenOutcome::Opened { warning: None, .. }), "{opened:?}");
    });
}

/// Dropbox refuses the sign-in that coven kept for a reset. Startup answers
/// that the device is signed out of Dropbox, and signing in again finishes the
/// reset and opens the library.
#[test]
fn a_reset_whose_sign_in_is_refused_answers_the_sign_in() {
    on_device_runtime(async || {
        let sign_in = Arc::new(DropboxSignIn::start().await);
        let mut device = Device::new();
        let (storage, _) = dropbox_library(&device.installation, &sign_in).await;
        let [listed] = &device.installation.stores().await.unwrap()[..] else {
            panic!("one library");
        };
        let store = listed.id();
        device.storage = Some(Arc::new(storage.for_device()));
        device.sign_in = Some(sign_in.clone());
        stop_reset(&device.installation, device.builder(), store).await;
        // The owner's sign-in was the first, and the reset kept it.
        storage.reject_access_token("access-0").await;
        let device = Arc::new(device);

        let started = device.start().await;

        let StartupAnswer::Library { opened: OpenOutcome::ResetUnfinished { from, error }, .. } =
            started.answer
        else {
            panic!("the reset's finishing needs a sign-in: {started:?}");
        };
        assert_eq!(from, StoredAt::Cloud(coven::CloudProvider::Dropbox));
        assert_eq!(error.category(), UiErrorCategory::SignedOut(coven::CloudProvider::Dropbox));

        let (_sender, cancel) = watch::channel(false);
        let opened = device.library_start(cancel).finish_reset_signed_in(store).await;
        assert!(matches!(opened, OpenOutcome::Opened { warning: None, .. }), "{opened:?}");
        // A cancel stops the sign-in, and not the reset after it.
        let cancellable = device.cancellable.lock().unwrap();
        assert!(cancellable.contains(&true));
        assert_eq!(cancellable.last(), Some(&false));
    });
}

/// A restore that stopped partway finishes as bae starts, and the library it
/// loaded opens.
#[test]
fn a_stopped_restore_finishes_and_the_library_opens() {
    on_device_runtime(async || {
        let (device, store, _) = Device::with_stopped_restore().await;

        let started = device.start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::Opened { library, warning: None },
                    ..
                } if *library == store
            ),
            "{started:?}"
        );
        assert!(matches!(device.listed().await, LibraryState::Openable(Some(_))));
        assert_eq!(
            device.worked(),
            [
                StartWork::FindingLibraries,
                StartWork::Opening,
                StartWork::FinishingRestore(store),
                StartWork::Opening,
            ]
        );
        assert!(device.cancellable.lock().unwrap().iter().all(|cancellable| *cancellable));
    });
}

/// The person cancels finishing a restore before this device registered, which
/// gives the restore up. Startup answers the screen that asks for the restore
/// code, and doesn't open the old copy.
#[test]
fn a_restore_cancelled_before_registering_answers_the_code_screen() {
    on_device_runtime(async || {
        let (device, _, _) = Device::with_stopped_restore().await;

        let started = device.start_and_cancel().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::RestoreUnfinished(RestoreFromCodeError::Cancelled),
                    ..
                }
            ),
            "{started:?}"
        );
        assert!(matches!(device.listed().await, LibraryState::Openable(Some(_))));
    });
}

/// The person cancels finishing a restore while this device registers, which
/// coven can't take back. Startup answers the screen that asks for the restore
/// code, and the restore stays to finish.
#[test]
fn a_restore_cancelled_after_registering_answers_the_code_screen() {
    on_device_runtime(async || {
        let (device, store, storage) = Device::with_stopped_restore().await;
        let (started, registering) = tokio::sync::oneshot::channel();
        let (release, released) = tokio::sync::oneshot::channel();
        storage.hold_next_creation(coven::ObjectPrefix::all(store), started, released).await;
        let (sender, cancel) = watch::channel(false);
        let start = device.library_start(cancel);

        let (started, ()) = tokio::join!(start.start(), async {
            registering.await.unwrap();
            sender.send_replace(true);
            release.send(()).unwrap();
        });

        let StartupAnswer::Library { opened: OpenOutcome::RestoreUnfinished(error), .. } =
            started.answer
        else {
            panic!("the cancel leaves the restore unfinished: {started:?}");
        };
        assert_eq!(error.category(), UiErrorCategory::RestoreRegistered);
        assert!(matches!(device.listed().await, LibraryState::RestoreUnfinished));
    });
}

/// The app stopped waiting before bae began to finish the restore, so bae
/// doesn't begin: the restore stays to finish, where a cancel would give it up.
#[test]
fn a_cancel_before_the_finishing_leaves_the_restore() {
    on_device_runtime(async || {
        let (device, _, _) = Device::with_stopped_restore().await;
        let (sender, cancel) = watch::channel(false);
        sender.send_replace(true);

        let started = device.library_start(cancel).start().await;

        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::RestoreUnfinished(RestoreFromCodeError::Cancelled),
                    ..
                }
            ),
            "{started:?}"
        );
        assert!(matches!(device.listed().await, LibraryState::RestoreUnfinished));
    });
}

/// A removed library left files on this device, so bae opens no library until
/// the person finishes the removal.
#[test]
fn a_removal_with_files_left_opens_no_library() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        device.library("Household").await;
        let removed = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
        device.app_dir.seed_registered_library(removed);
        device.app_dir.record_removal(removed, SavedCode::Stays).unwrap();

        let started = device.start().await;

        let StartupAnswer::RemovalUnfinished(removal) = &started.answer else {
            panic!("the removal comes first: {started:?}");
        };
        assert!(removal.files_remain());
        assert!(removal.to_string().contains(&removed.to_string()), "{removal}");
        assert!(started.not_removed.is_none());
        assert_eq!(device.worked(), [StartWork::FindingLibraries]);
    });
}

/// A removal stopped before coven deleted the store. Startup opens the library
/// and says once that the removal didn't finish.
#[test]
fn a_removal_that_stopped_before_its_store_was_deleted_is_told_once() {
    on_device_runtime(async || {
        let device = Arc::new(Device::new());
        let store = device.library("Household").await;
        device.app_dir.record_removal(store, SavedCode::Stays).unwrap();

        let started = device.start().await;

        let removal = started.not_removed.as_ref().expect("the removal didn't finish");
        assert!(!removal.files_remain());
        assert!(removal.to_string().contains(&store.to_string()), "{removal}");
        assert!(
            matches!(
                started.answer,
                StartupAnswer::Library { opened: OpenOutcome::Opened { .. }, .. }
            ),
            "{started:?}"
        );

        assert!(device.start().await.not_removed.is_none());
    });
}

/// A removal stopped once this device began to leave the library, so coven
/// lists the store as being deleted and refuses to open it. Startup answers
/// that the removal is unfinished, and carries the notice of its record.
#[test]
fn a_removal_that_stopped_while_leaving_answers_that_it_is_unfinished() {
    on_device_runtime(async || {
        let mut device = Device::new();
        let (storage, store) = connected_copy(&device.installation).await;
        device.storage = Some(storage.clone());
        storage
            .set_faults(coven::Faults { refuse_after_storing: 1, ..coven::Faults::none() })
            .await;
        let handle = bae_store::configure_store(device.builder(), bae_app_base::SCHEMA)
            .open(store, |_| ())
            .await
            .unwrap();
        handle.delete_store(coven::IfUnsent::Discard, |_| ()).await.expect_err("storage refused");
        storage.set_faults(coven::Faults::none()).await;
        device.app_dir.record_removal(store, SavedCode::Stays).unwrap();
        let device = Arc::new(device);

        let started = device.start().await;

        assert!(started.not_removed.is_some(), "{started:?}");
        assert!(
            matches!(
                &started.answer,
                StartupAnswer::Library {
                    opened: OpenOutcome::Failed(OpenFailure::Failed(
                        bae_app_base::BootstrapError::DeletionUnfinished
                    )),
                    ..
                }
            ),
            "{started:?}"
        );
    });
}
