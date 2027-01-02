use super::*;
use crate::handle::tests::{create_opened_library, test_host};

/// A runtime that stands for the app's own.
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn app_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Runtime::new().unwrap()
}

async fn start(host: &Arc<BridgeHost>) -> (BridgeStartup, Arc<BridgeLibraryLoading>) {
    let loading = BridgeLibraryLoading::new(host.clone());
    let started =
        host.clone().start_app(false, loading.clone(), BridgeCancellation::new()).await.unwrap();
    (started, loading)
}

/// Startup opens the first library, and the app follows what runs. A later
/// open of the closed library is a call of its own.
#[test]
fn the_app_starts_on_its_first_library_and_opens_it_again() {
    let root = bae_util::test_files::TestFolder::new();
    let host = test_host(root.path());
    let app = app_runtime();

    let (started, loading) = app.block_on(start(&host));
    assert!(matches!(started.answer, BridgeStartupAnswer::NoLibrary));
    let work = loading.subscribe_work();
    let said = app.block_on(work.next()).unwrap();
    assert_eq!(said, BridgeStartWork::FindingLibraries);

    let created = create_opened_library(&host, &app, "First Library");
    let id = created.library_id();
    drop(created);
    let (started, loading) = app.block_on(start(&host));
    assert!(started.not_removed.is_none());
    let BridgeStartupAnswer::Opened { library_id, opened } = started.answer else {
        panic!("the first library opens");
    };
    assert!(opened.warning.is_none());
    assert_eq!(library_id, id);
    let said = app.block_on(loading.subscribe_work().next()).unwrap();
    assert_eq!(said, BridgeStartWork::Opening);
    opened.library.close_library(None).unwrap();

    let loading = BridgeLibraryLoading::new(host.clone());
    let opened = app
        .block_on(host.clone().open_library(id, false, loading, BridgeCancellation::new()))
        .map_err(|error| error.to_string())
        .unwrap();
    opened.library.close_library(None).unwrap();
}

/// Opening the library `id` on a device with none fails with no recovery.
#[track_caller]
fn assert_does_not_open(id: &str) {
    let root = bae_util::test_files::TestFolder::new();
    let host = test_host(root.path());
    let loading = BridgeLibraryLoading::new(host.clone());
    let opened = app_runtime().block_on(host.open_library(
        id.to_string(),
        false,
        loading,
        BridgeCancellation::new(),
    ));
    assert!(matches!(opened, Err(BridgeOpenError::Failed { .. })));
}

#[test]
fn a_library_that_is_not_here_does_not_open() {
    assert_does_not_open("00000000-0000-4000-8000-000000000001");
}

#[test]
fn an_id_that_names_no_library_does_not_open() {
    assert_does_not_open("not a library");
}

/// Dropping the call, as the app does when it quits, sends no cancel, which
/// would give up a restore that core finishes.
#[test]
fn a_dropped_start_is_not_cancelled() {
    let root = bae_util::test_files::TestFolder::new();
    let host = test_host(root.path());
    let cancellation = BridgeCancellation::new();
    let loading = BridgeLibraryLoading::new(host.clone());
    app_runtime().block_on(async {
        tokio::select! {
            biased;
            _ = host.start_app(false, loading, cancellation.clone()) => {
                panic!("the start waits for core")
            }
            () = std::future::ready(()) => {}
        }
    });
    assert!(!*cancellation.signal().borrow());
}

/// A UI test's launch creates the device's first library and writes its
/// fixture into it once: the library keeps what the launch wrote when the app
/// starts again. Once that library is removed, a start finds none.
#[cfg(all(debug_assertions, feature = "test-hooks", desktop))]
#[test]
fn a_test_launch_creates_its_library_and_writes_its_fixture_once() {
    let root = bae_util::test_files::TestFolder::new();
    let fixture = root.write(
        "fixture.json",
        r#"{"albums": [], "watched_folders": [], "playlists": [{"name": "Evening", "tracks": []}], "works": []}"#,
    );
    let host = test_host(root.path());
    host.set_test_launch(BridgeTestLaunch {
        first_library: BridgeTestLibrary {
            name: Some("Test Library".into()),
            creator_name: "UI Test".into(),
            device_name: "Test Device".into(),
        },
        fixture_path: Some(fixture.into_os_string().into_string().unwrap()),
    });
    let app = app_runtime();
    let open = || {
        let (started, _) = app.block_on(start(&host));
        match started.answer {
            BridgeStartupAnswer::Opened { opened, .. } => Some(opened.library),
            BridgeStartupAnswer::NoLibrary => None,
            _ => panic!("the launch's library opens"),
        }
    };
    for _ in 0..2 {
        let library = open().expect("the launch's library");
        assert_eq!(app.block_on(library.settings().library_name()).unwrap(), "Test Library");
        let playlists = library.playlists().subscribe_playlists();
        assert_eq!(app.block_on(playlists.next()).unwrap().len(), 1);
        library.close_library(None).unwrap();
    }
    let library = open().expect("the launch's library");
    let closing = crate::BridgeLibraryClosing::new(host.clone());
    let removal = app.block_on(library.remove_library(closing));
    assert!(matches!(removal, Ok(crate::BridgeLibraryRemoval::Removed)));
    assert!(open().is_none());
}
