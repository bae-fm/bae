//! Only a fully opened, unlocked library advances the active-library pointer.

use bae_app_base::{bootstrap, BootstrapError};
use bae_app_dir::AppDir;
use bae_util::test_files::TestFolder;
use coven::Storage;

struct Home {
    _directory: TestFolder,
    app_dir: AppDir,
    installation: coven::Coven,
}

impl Home {
    fn new() -> Self {
        let directory = TestFolder::new();
        let app_dir = AppDir::under_home(directory.path()).unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        Self { _directory: directory, app_dir, installation }
    }

    fn library_builder(&self) -> coven::CovenBuilder {
        bae_store::test_devices::test_builder(&self.installation)
    }

    fn create(&self, name: &str) -> coven::StoreId {
        let runtime = bae_app_base::test_libraries::multi_thread_runtime();
        runtime.block_on(async {
            let handle = bae_app_base::create_library(
                self.library_builder(),
                bae_store::EnteredName::parse(name).unwrap(),
                bae_store::EnteredName::parse("Creator").unwrap(),
                "Test Device",
                &bae_diagnostics::Diagnostics::noop(),
            )
            .await
            .unwrap();
            let id = handle.store_id();
            handle.close().await.unwrap();
            id
        })
    }

    fn open(&self, id: coven::StoreId) -> TestApp {
        bootstrap(
            bae_app_base::LibrarySource::Registered(bae_app_base::RegisteredLibrary {
                library_id: id.to_string(),
                builder: self.library_builder(),
                on_progress: Box::new(|_| ()),
            }),
            self.app_dir.clone(),
            200,
            true,
            bae_app_base::PlaybackOutput::Device(Box::new(
                bae_playback::audio_output::FailingAudioDevice,
            )),
            bae_app_base::ReceiverDiscovery::Empty,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &self.installation,
            bae_diagnostics::Diagnostics::noop(),
            std::sync::Arc::new(coven::SystemClock),
            coven::FileBudget::for_test(),
            std::sync::Arc::new(coven::SequentialIds::new()),
            TestApp::start,
        )
        .unwrap()
    }

    fn active(&self) -> Option<String> {
        self.app_dir.active_library_id().unwrap()
    }
}

struct TestApp {
    library: bae_app_base::OpenLibrary,
    runtime: tokio::runtime::Runtime,
}

impl TestApp {
    fn start(
        library: bae_app_base::OpenLibrary,
        runtime: tokio::runtime::Runtime,
    ) -> Result<Self, BootstrapError> {
        Ok(Self { library, runtime })
    }
    fn close(self) {
        self.runtime.block_on(self.library.close()).unwrap();
    }
}

#[test]
fn bootstrap_of_unlocked_library_advances_active_pointer() {
    let home = Home::new();
    let id = home.create("Library A");
    let app = home.open(id);
    assert_eq!(home.active(), Some(id.to_string()));
    app.close();
}

#[test]
fn bootstrap_that_fails_leaves_active_pointer() {
    let home = Home::new();
    let first = home.create("Library A");
    home.open(first).close();
    let second = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
    let result = bootstrap(
        bae_app_base::LibrarySource::Registered(bae_app_base::RegisteredLibrary {
            library_id: second.to_string(),
            builder: home.library_builder(),
            on_progress: Box::new(|_| ()),
        }),
        home.app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &home.installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        TestApp::start,
    );
    assert!(result.is_err());
    assert_eq!(home.active(), Some(first.to_string()));
}

#[test]
fn bootstrap_that_cannot_compose_the_frontend_leaves_active_pointer() {
    let home = Home::new();
    let first = home.create("Library A");
    home.open(first).close();
    let second = home.create("Library B");
    let result: Result<(), _> = bootstrap(
        bae_app_base::LibrarySource::Registered(bae_app_base::RegisteredLibrary {
            library_id: second.to_string(),
            builder: home.library_builder(),
            on_progress: Box::new(|_| ()),
        }),
        home.app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &home.installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        |library, runtime| {
            runtime.block_on(library.close()).unwrap();
            Err(BootstrapError::Internal("frontend owner failed to start".into()))
        },
    );
    assert!(result.is_err());
    assert_eq!(home.active(), Some(first.to_string()));
}

#[test]
fn bootstrap_that_panics_while_composing_the_frontend_returns_an_error() {
    let home = Home::new();
    let id = home.create("Library A");
    let result: Result<(), _> = bootstrap(
        bae_app_base::LibrarySource::Registered(bae_app_base::RegisteredLibrary {
            library_id: id.to_string(),
            builder: home.library_builder(),
            on_progress: Box::new(|_| ()),
        }),
        home.app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &home.installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        |library, runtime| {
            runtime.block_on(library.close()).unwrap();
            panic!("frontend owner panicked")
        },
    );
    assert!(
        matches!(result, Err(bae_app_base::OpenFailure::Failed(BootstrapError::Internal(message))) if message.contains("frontend owner panicked"))
    );
}

#[test]
fn closing_running_app_releases_the_store_lock_for_reopen() {
    let home = Home::new();
    let id = home.create("Library A");
    home.open(id).close();
    home.open(id).close();
}

#[test]
fn bootstrap_of_locked_library_leaves_active_pointer() {
    let home = Home::new();
    let first = home.create("Library A");
    home.open(first).close();
    let storage = std::sync::Arc::new(
        coven::MemoryStorage::builder()
            .clock(std::sync::Arc::new(coven::SystemClock))
            .build()
            .unwrap(),
    );
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let id = runtime.block_on(async {
        let handle = bae_app_base::create_library(
            home.library_builder().storage_connector(storage.clone()),
            bae_store::EnteredName::parse("Locked Library").unwrap(),
            bae_store::EnteredName::parse("Creator").unwrap(),
            "Test Device",
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        handle
            .setup_s3_storage(
                storage.config(),
                "key".into(),
                coven::SecretText::new("secret".into()),
                &|_| (),
            )
            .await
            .unwrap();
        handle.stop_sync().await.unwrap();
        handle.forget_store_keys().await.unwrap();
        let id = handle.store_id();
        handle.close().await.unwrap();
        id
    });
    let app = bootstrap(
        bae_app_base::LibrarySource::Registered(bae_app_base::RegisteredLibrary {
            library_id: id.to_string(),
            builder: home.library_builder().storage_connector(storage),
            on_progress: Box::new(|_| ()),
        }),
        home.app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &home.installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        TestApp::start,
    )
    .unwrap();
    assert_eq!(app.library.store().store_key_state().unwrap(), coven::StoreKeyState::Locked);
    assert_eq!(home.active(), Some(first.to_string()));
    app.close();
}
