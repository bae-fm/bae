//! The pane's commands as the app composes them over the import service and
//! the identification queue.

use super::*;
use bae_import::identification::MAX_IN_FLIGHT;
use bae_import::{CandidateKey, ImportServiceHandle};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_host::FakeHost;
use std::path::PathBuf;
use std::sync::Arc;

/// The app's services over a library whose providers are `provider`, and the
/// import service under them.
struct Library {
    services: ImportServices,
    import: ImportServiceHandle,
    identification: bae_import::IdentificationHandle,
    db: bae_store::Store,
    provider: FakeHost,
    root: PathBuf,
    temp_folder: TestFolder,
}

impl Library {
    async fn open() -> Self {
        bae_util::test_logs::install();
        let temp = TestFolder::new();
        let db = bae_store::Store::new_test(
            bae_app_base::SCHEMA,
            temp.path(),
            Arc::new(coven::SystemClock),
        )
        .await;
        let provider = FakeHost::start().await;
        let http = bae_util::http::Http::for_test()
            .serve("musicbrainz.org", provider.base_url())
            .serve("coverartarchive.org", provider.base_url())
            .serve("api.discogs.com", provider.base_url());
        let providers = bae_catalogs::providers::Providers::for_test(
            http.clone(),
            Arc::new(bae_catalogs::musicbrainz::MusicBrainz::new(
                http.clone(),
                bae_diagnostics::Diagnostics::noop(),
            )),
            Arc::new(bae_catalogs::discogs::client::Discogs::new(
                http.clone(),
                bae_diagnostics::Diagnostics::noop(),
            )),
            Arc::new(bae_catalogs::wikidata::Wikidata::new(
                http,
                bae_diagnostics::Diagnostics::noop(),
            )),
        );
        let library = bae_app_base::test_libraries::TestLibrary::open(
            db.clone(),
            bae_app_dir::AppDir::under_home(temp.path()).unwrap(),
            providers,
            bae_util::http::Http::for_test(),
        )
        .await;
        let open = bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start");
        let import = open.import().clone();
        let identification = open.identification().clone();
        #[expect(
            clippy::disallowed_methods,
            reason = "test code: it takes the runtime the test runs on"
        )]
        let runtime = bae_bridge_shared::OperationRuntime::new(
            tokio::runtime::Handle::current(),
            bae_diagnostics::Diagnostics::noop(),
        );
        let services = ImportServices::new(open, runtime);
        let root = temp.create_folder("watched");
        Self { services, import, identification, db, provider, root, temp_folder: temp }
    }

    /// A candidate folder of two FLACs and one image, so identification runs
    /// through the artwork's barcode.
    fn barcode_candidate(&self, folder: &str) -> PathBuf {
        let dir = self.root.join(folder);
        for name in ["01 Test Track 1.flac", "02 Test Track 2.flac"] {
            self.temp_folder
                .copy_fixture(bae_import::test_fixtures::flac_dir().join(name), dir.join(name));
        }
        // The image holds its folder's name, which the analyzer reads.
        let folder_name = dir.file_name().and_then(|name| name.to_str()).expect("a named folder");
        self.temp_folder
            .write(dir.join("cover.jpg"), bae_import::test_fixtures::image_named(folder_name));
        dir
    }

    /// Watch the root and read it, returning once the list holds `expected`
    /// candidates.
    async fn scan(&self, expected: usize) {
        self.services.library.import().add_watched_folder(self.root.clone()).await.unwrap();
        self.services.library.import().refresh_watched_folder(self.root.clone()).await.unwrap();
        tokio::time::timeout(
            HANG_GUARD,
            self.import.wait_for_tab_counts(|counts| {
                counts.pending as usize + counts.done as usize + counts.skipped as usize == expected
            }),
        )
        .await
        .expect("the read lists every candidate");
    }

    /// Whether the queue holds `key` waiting for a slot.
    async fn is_queued(&self, key: &CandidateKey) -> bool {
        self.import
            .candidate_runtime(key)
            .await
            .unwrap()
            .and_then(|runtime| runtime.identification_in_flight())
            == Some(bae_import::IdentificationInFlight::Queued)
    }

    /// Wait until the queue holds `key` waiting for a slot, through its live
    /// runtime read: a rerun is asked for without waiting on the queue, which
    /// takes it after the call returns.
    async fn until_queued(&self, key: &CandidateKey) {
        let runtime = self.services.subscribe_candidate_runtime(key);
        tokio::time::timeout(HANG_GUARD, until_shown_queued(runtime))
            .await
            .expect("the queue takes the request");
    }

    /// Wait until the queue holds one of the candidates of `dirs` waiting for
    /// a slot, through each one's live runtime read, and return its folder:
    /// which one waits depends on the order the queue took them in.
    async fn until_one_queued(&self, dirs: &[PathBuf]) -> PathBuf {
        let (queued, mut first) = tokio::sync::mpsc::unbounded_channel();
        let waits: Vec<_> = dirs
            .iter()
            .map(|dir| {
                let runtime = self.services.subscribe_candidate_runtime(&CandidateKey::folder(dir));
                let (dir, queued) = (dir.clone(), queued.clone());
                bae_util::test_spawn::task(async move {
                    until_shown_queued(runtime).await;
                    queued.send(dir).expect("the test reads the folders until it stops the waits");
                })
            })
            .collect();
        drop(queued);
        let waiting = tokio::time::timeout(HANG_GUARD, first.recv())
            .await
            .expect("one candidate is over the cap and waiting")
            .expect("a candidate's runtime read ends only with the library");
        for wait in waits {
            wait.abort();
        }
        waiting
    }

    /// Whether identification stored a verdict for `key`.
    async fn identified(&self, key: &CandidateKey) -> bool {
        bae_import::tables::ImportTables::new(self.db.clone())
            .load_import_candidate_states()
            .await
            .unwrap()
            .into_iter()
            .any(|(_, state)| state.candidate_key == *key && state.identify.is_some())
    }
}

/// Return once a candidate's live runtime values show it waiting for a slot.
async fn until_shown_queued(
    runtime: bae_store::live_query::LiveValues<bae_import::CandidateRuntimeView>,
) {
    while runtime.next().await.unwrap().identify_state != bae_import::ShownIdentifyState::Queued {}
}

/// A person cancelling a waiting candidate from its pane takes it off the
/// queue and stores nothing for it, so its pane opens on the draft.
#[tokio::test(flavor = "multi_thread")]
async fn cancelling_from_the_pane_takes_a_waiting_candidate_off_the_queue() {
    let library = Library::open().await;
    library
        .import
        .register_artwork_analyzer(Arc::new(bae_import::test_fixtures::PerFolderBarcodeAnalyzer));
    // Folders over the cap, each asking the provider a distinct question,
    // with the lookups held so the cap's worth run and the rest wait.
    let mut dirs = Vec::new();
    for index in 0..MAX_IN_FLIGHT + 1 {
        let dir = library.barcode_candidate(&format!("Album {index}"));
        library.temp_folder.write(dir.join(format!("playlist-{index}.m3u")), format!("{index}"));
        dirs.push(dir);
    }
    library.provider.route("/release?", 200, "{}");
    library.provider.hold("/release?");
    library.scan(MAX_IN_FLIGHT + 1).await;
    library.provider.wait_for_request("query=barcode", MAX_IN_FLIGHT).await;
    let waiting = library.until_one_queued(&dirs).await;
    let key = CandidateKey::folder(&waiting);

    library.services.library.identification().pane_cancel_identification(&key).await.unwrap();

    assert!(
        library.import.candidate_runtime(&key).await.unwrap().is_none(),
        "nothing is waiting or running for it"
    );
    assert_eq!(
        library
            .import
            .load_candidate(&key)
            .await
            .unwrap()
            .expect("the candidate is still listed")
            .opens_on(),
        bae_import::MetadataPresentation::Draft,
        "the pane opens on the draft"
    );
    library.provider.release();
    tokio::time::timeout(HANG_GUARD, library.identification.drained_for_test())
        .await
        .expect("every job still on the queue ends");
    for dir in dirs.iter().filter(|dir| **dir != waiting) {
        assert!(
            library.identified(&CandidateKey::folder(dir)).await,
            "no run stored a verdict for {}",
            dir.display()
        );
    }
    assert_eq!(
        library.provider.count_containing("query=barcode"),
        MAX_IN_FLIGHT,
        "the cancelled candidate was never looked up: {:?}",
        library.provider.requests()
    );
    assert!(!library.identified(&key).await);
}

/// The candidate the pane's read is set to goes ahead of the requests
/// waiting before it: when a slot frees, its run takes it.
#[tokio::test(flavor = "multi_thread")]
async fn the_candidate_the_pane_shows_runs_ahead_of_waiting_requests() {
    let library = Library::open().await;
    library
        .import
        .register_artwork_analyzer(Arc::new(bae_import::test_fixtures::PerFolderBarcodeAnalyzer));
    library.services.library.preferences().set_identify_automatically(false).await.unwrap();
    let keys: Vec<CandidateKey> = (0..MAX_IN_FLIGHT + 2)
        .map(|index| {
            let dir = library.barcode_candidate(&format!("Album {index}"));
            library
                .temp_folder
                .write(dir.join(format!("playlist-{index}.m3u")), format!("{index}"));
            CandidateKey::folder(&dir)
        })
        .collect();
    library.provider.route("/release?", 200, "{}");
    library.provider.hold("query=barcode");
    library.scan(MAX_IN_FLIGHT + 2).await;
    // Asked for in order: the cap's worth run, and the last two wait, the
    // second behind the first.
    for key in &keys {
        library.services.library.identification().rerun_identify(key.clone());
    }
    library.provider.wait_for_request("query=barcode", MAX_IN_FLIGHT).await;
    let (first_waiting, shown) = (&keys[MAX_IN_FLIGHT], &keys[MAX_IN_FLIGHT + 1]);
    library.until_queued(first_waiting).await;
    library.until_queued(shown).await;

    // The pane shows a running candidate first, then moves to the waiting
    // one. The read tells the queue before it delivers each.
    let pane = library.services.subscribe_import_candidate_head();
    for key in [&keys[0], shown] {
        pane.set(Some(key.clone())).unwrap();
        tokio::time::timeout(HANG_GUARD, async {
            while pane.next().await.unwrap().id.as_ref() != Some(key) {}
        })
        .await
        .expect("the pane reads the candidate");
    }
    tokio::time::timeout(HANG_GUARD, library.identification.commands_taken_for_test())
        .await
        .expect("the queue takes what the pane shows");

    library.provider.let_one_through();
    let shown_barcode =
        bae_types::barcode::with_check_digit(&format!("01234567{:04}", MAX_IN_FLIGHT + 1));
    library.provider.wait_for_request(&shown_barcode, 1).await;
    assert!(library.is_queued(first_waiting).await, "the request ahead of it keeps waiting");

    pane.cancel().await;
    library.provider.release();
}
