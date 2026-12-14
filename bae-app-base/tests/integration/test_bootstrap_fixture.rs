//! `bae_app_base::bootstrap` over a fixture source brings a library up on the state a debug UI
//! test names: the fixture is in the library before any service starts, so
//! the services start on it.

use bae_app_base::bootstrap;
use bae_app_base::create_library;
use bae_app_base::MemoryStorage;
use bae_app_dir::AppDir;
use bae_util::test_files::TestFolder;

struct TestApp {
    library: bae_app_base::OpenLibrary,
    runtime: tokio::runtime::Runtime,
}

impl TestApp {
    fn start(
        library: bae_app_base::OpenLibrary,
        runtime: tokio::runtime::Runtime,
    ) -> Result<Self, bae_app_base::BootstrapError> {
        Ok(Self { library, runtime })
    }
}

/// A fresh home with one library created in it, and the fixture `json`
/// written beside it. Bind the `TestFolder` for the whole test.
fn library_with_fixture(
    json: serde_json::Value,
) -> (TestFolder, AppDir, String, std::path::PathBuf, coven::Coven) {
    let dir = TestFolder::new();
    let app_dir = AppDir::under_home(dir.path()).unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let runtime = bae_app_base::test_libraries::multi_thread_runtime();
    let id = runtime.block_on(async {
        let handle = create_library(
            bae_store::test_devices::test_builder(&installation),
            bae_store::EnteredName::parse("Fixture Library").unwrap(),
            bae_store::EnteredName::parse("Creator").unwrap(),
            "Test Device",
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        let id = handle.store_id().to_string();
        handle.close().await.unwrap();
        id
    });
    let fixture = dir.write("fixture.json", serde_json::to_vec(&json).unwrap());
    (dir, app_dir, id, fixture, installation)
}

fn open(
    app_dir: &AppDir,
    library_id: &str,
    fixture: std::path::PathBuf,
    installation: &coven::Coven,
) -> TestApp {
    open_keeping_storage_in(app_dir, library_id, fixture, installation, memory_storage().1)
}

/// The memory a host's libraries keep their storage in, and the host's record
/// of which libraries do.
fn memory_storage() -> (std::sync::Arc<coven::MemoryLocations>, std::sync::Arc<MemoryStorage>) {
    let locations =
        std::sync::Arc::new(coven::MemoryLocations::new(std::sync::Arc::new(coven::SystemClock)));
    let storage = std::sync::Arc::new(MemoryStorage::of_build(locations.clone()));
    (locations, storage)
}

/// [`open`] by a host that keeps storage in `memory_storage`.
fn open_keeping_storage_in(
    app_dir: &AppDir,
    library_id: &str,
    fixture: std::path::PathBuf,
    installation: &coven::Coven,
    memory_storage: std::sync::Arc<MemoryStorage>,
) -> TestApp {
    let builder = bae_store::test_devices::test_builder(installation);
    bootstrap(
        bae_app_base::LibrarySource::Fixture {
            path: fixture,
            library: bae_app_base::RegisteredLibrary {
                library_id: library_id.to_string(),
                builder,
                on_progress: Box::new(|_| ()),
            },
            memory_storage,
        },
        app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        TestApp::start,
    )
    .expect("the library opens on its fixture")
}

/// The library opens holding the fixture's albums.
#[test]
fn a_library_opens_holding_its_fixtures_albums() {
    let (_dir, app_dir, library_id, fixture, installation) =
        library_with_fixture(serde_json::json!({
            "albums": [
                { "title": "Album Title", "artists": ["Artist Name"], "tracks": ["Track Title"] },
            ],
            "watched_folders": [],
            "playlists": [],
            "works": [],
        }));

    let app = open(&app_dir, &library_id, fixture, &installation);

    let albums = app.runtime.block_on(bae_views::test_fixtures::listed_albums(app.library.store()));
    assert_eq!(
        albums.iter().map(|album| album.title.as_str()).collect::<Vec<_>>(),
        ["Album Title"]
    );
}

/// The library opens watching the fixture's folders, with the candidates
/// their last read found.
#[test]
fn a_library_opens_watching_its_fixtures_folders() {
    let dir = TestFolder::new();
    let music = dir.path().join("music").to_string_lossy().into_owned();
    let (_home, app_dir, library_id, fixture, installation) = library_with_fixture(
        serde_json::json!({
            "albums": [],
            "watched_folders": [{
                "path": music,
                "candidates": [
                    { "folder": "Album Folder", "tracks": ["01 Track.flac"], "state": "not_looked_up" },
                ],
            }],
            "playlists": [],
            "works": [],
        }),
    );

    let app = open(&app_dir, &library_id, fixture, &installation);

    let watched = app.runtime.block_on(app.library.import().watched_folders()).unwrap();
    assert_eq!(
        watched.iter().map(|folder| folder.path.as_path()).collect::<Vec<_>>(),
        [std::path::Path::new(&music)]
    );
    let candidate = app
        .runtime
        .block_on(app.library.import().get_candidate(&bae_import::CandidateKey::folder(
            &std::path::Path::new(&music).join("Album Folder"),
        )))
        .unwrap();
    assert!(candidate.is_some(), "the folder's candidate is listed");
}

/// A fixture that asks for storage sets the library up on storage in the
/// host's memory, which another device over the same memory restores the
/// library from.
#[test]
fn a_fixture_with_storage_keeps_the_library_on_storage_in_memory() {
    let (_dir, app_dir, library_id, fixture, installation) =
        library_with_fixture(serde_json::json!({
            "albums": [],
            "watched_folders": [],
            "playlists": [],
            "works": [],
            "storage": true,
        }));
    let (locations, storage) = memory_storage();

    let app = open_keeping_storage_in(&app_dir, &library_id, fixture, &installation, storage);

    let code = app
        .runtime
        .block_on(app.library.store().generate_restore_code())
        .expect("a library with storage has a restore code");
    let second_dir = AppDir::temporary().unwrap();
    let second = installation.another_device(second_dir.coven_app_dir());
    let (_cancel, cancelled) = tokio::sync::watch::channel(false);
    let restored = app
        .runtime
        .block_on(bae_app_base::restore_from_code(
            bae_store::test_devices::test_builder(&second).storage_connector(locations),
            &code,
            Some(coven::S3Credentials {
                access_key_id: "test-access".into(),
                secret_access_key: coven::SecretText::new("test-secret".into()),
            }),
            "Second Device",
            |_| {},
            &cancelled,
            &bae_diagnostics::Diagnostics::noop(),
        ))
        .expect("the second device restores the library from storage in memory");
    assert_eq!(restored.store_id().to_string(), library_id);
    app.runtime.block_on(restored.close()).unwrap();
}

/// A fixture that cannot be read fails the open, naming why.
#[test]
fn a_fixture_that_cannot_be_read_fails_the_open() {
    let (dir, app_dir, library_id, _, installation) = library_with_fixture(serde_json::json!({}));

    let failed = bootstrap(
        bae_app_base::LibrarySource::Fixture {
            path: dir.path().join("missing.json"),
            library: bae_app_base::RegisteredLibrary {
                library_id,
                builder: bae_store::test_devices::test_builder(&installation),
                on_progress: Box::new(|_| ()),
            },
            memory_storage: memory_storage().1,
        },
        app_dir.clone(),
        200,
        true,
        bae_app_base::PlaybackOutput::Device(Box::new(
            bae_playback::audio_output::FailingAudioDevice,
        )),
        bae_app_base::ReceiverDiscovery::Empty,
        &installation,
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        TestApp::start,
    );

    let Err(error) = failed else {
        panic!("an open on a missing fixture must fail");
    };
    let error = error.error();
    assert!(error.to_string().contains("missing.json"), "the failure names the fixture: {error}");
}
