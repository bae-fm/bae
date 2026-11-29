//! `bae_app::bootstrap_on_fixture` brings a library up on the state a debug UI
//! test names: the fixture is in the library before any service starts, so
//! the services start on it.

use bae_app::bootstrap_on_fixture;
use bae_app_dir::AppDir;
use bae_library::create_library;
use bae_util::test_files::TestFolder;

struct TestApp {
    services: bae_app::AppServices,
    runtime: tokio::runtime::Runtime,
}

impl TestApp {
    fn start(
        services: bae_app::AppServices,
        runtime: tokio::runtime::Runtime,
    ) -> Result<Self, bae_app::BootstrapError> {
        Ok(Self { services, runtime })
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
    let runtime = bae_library::test_libraries::multi_thread_runtime();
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
    let builder = bae_store::test_devices::test_builder(installation);
    bootstrap_on_fixture(
        fixture,
        app_dir.clone(),
        library_id.to_string(),
        200,
        true,
        bae_app::PlaybackOutput::Device(Box::new(bae_playback::audio_output::FailingAudioDevice)),
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        installation,
        builder,
        bae_library::OtherDeviceStaging::new(installation, std::sync::Arc::new(coven::SystemClock))
            .unwrap(),
        |_| (),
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
        }));

    let app = open(&app_dir, &library_id, fixture, &installation);

    let albums = app.runtime.block_on(app.services.get_albums(&[])).unwrap();
    assert_eq!(
        albums.iter().map(|album| album.title.as_str()).collect::<Vec<_>>(),
        ["Album Title"]
    );
}

/// The library opens holding the albums of the fixture's other device,
/// whose files that device alone holds.
#[test]
fn a_library_opens_holding_its_fixtures_other_devices_albums() {
    let originals = TestFolder::new();
    let file = originals
        .write("01.wav", bae_audio::test_samples::wav_with_fmt(1, 16, 2, 44_100, &[0; 44_100 * 4]));
    let (_dir, app_dir, library_id, fixture, installation) =
        library_with_fixture(serde_json::json!({
            "albums": [],
            "watched_folders": [],
            "other_device": {
                "name": "Other Device",
                "albums": [{
                    "title": "Elsewhere Album",
                    "artists": ["Artist Name"],
                    "tracks": [{ "title": "Elsewhere Track", "file": file }],
                }],
            },
        }));

    let app = open(&app_dir, &library_id, fixture, &installation);

    let albums = app.runtime.block_on(app.services.get_albums(&[])).unwrap();
    assert_eq!(
        albums.iter().map(|album| album.title.as_str()).collect::<Vec<_>>(),
        ["Elsewhere Album"]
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
        }),
    );

    let app = open(&app_dir, &library_id, fixture, &installation);

    let watched = app.runtime.block_on(app.services.import_watched_folders()).unwrap();
    assert_eq!(
        watched.iter().map(|folder| folder.path.as_path()).collect::<Vec<_>>(),
        [std::path::Path::new(&music)]
    );
    let candidate = app
        .runtime
        .block_on(app.services.import_get_candidate(&bae_import::CandidateKey::folder(
            &std::path::Path::new(&music).join("Album Folder"),
        )))
        .unwrap();
    assert!(candidate.is_some(), "the folder's candidate is listed");
}

/// A fixture that cannot be read fails the open, naming why.
#[test]
fn a_fixture_that_cannot_be_read_fails_the_open() {
    let (dir, app_dir, library_id, _, installation) = library_with_fixture(serde_json::json!({}));

    let failed = bootstrap_on_fixture(
        dir.path().join("missing.json"),
        app_dir.clone(),
        library_id,
        200,
        true,
        bae_app::PlaybackOutput::Device(Box::new(bae_playback::audio_output::FailingAudioDevice)),
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        &installation,
        bae_store::test_devices::test_builder(&installation),
        bae_library::OtherDeviceStaging::new(
            &installation,
            std::sync::Arc::new(coven::SystemClock),
        )
        .unwrap(),
        |_| (),
        TestApp::start,
    );

    let Err(error) = failed else {
        panic!("an open on a missing fixture must fail");
    };
    let error = error.error();
    assert!(error.to_string().contains("missing.json"), "the failure names the fixture: {error}");
}
