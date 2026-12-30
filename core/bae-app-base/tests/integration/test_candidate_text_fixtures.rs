//! Regression corpus for the signal-extraction service: each fixture in
//! `tests/fixtures/candidate_text/*.json` declares a candidate's sources, is
//! built into a temp folder, run through `ExtractionService` with a stub
//! analyzer, and checked for which catalog numbers and free text survive.

use bae_identify::signals::TextSignal;
use bae_import::extraction::service::{ExtractionService, ExtractionSource, Pictures};
use bae_import::extraction::{ArtworkAnalysis, ArtworkAnalyzer, ArtworkUnreadable};
use bae_import::ImportEventBus;
use bae_util::test_files::TestFolder;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Deserialize)]
struct Fixture {
    name: String,
    #[serde(rename = "notes")]
    _notes: Option<String>,
    sources: Sources,
    expected: Expected,
}

#[derive(Debug, Deserialize)]
struct Sources {
    path_components: Vec<String>,
    folder_brackets: Vec<String>,
    filenames_generic: Vec<String>,
    cue_fields: Vec<String>,
    text_files: Vec<TextFile>,
    artwork: Vec<Artwork>,
}

#[derive(Debug, Deserialize)]
struct Artwork {
    path: String,
    lines: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TextFile {
    path: String,
    lines: Vec<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Expected {
    catalogs: Option<Vec<String>>,
    catalogs_contains: Option<Vec<String>>,
    free_text: Option<Vec<String>>,
    free_text_contains: Option<Vec<String>>,
    free_text_not_contains: Option<Vec<String>>,
}

fn fixtures_dir() -> PathBuf {
    bae_util::test_files::crate_folder().join("tests/fixtures/candidate_text")
}

fn load_fixture(path: &std::path::Path) -> Fixture {
    let bytes = bae_util::test_files::read_fixture(path);
    serde_json::from_slice(&bytes)
        .unwrap_or_else(|e| panic!("failed to parse fixture {path:?}: {e}"))
}

const PROBEABLE_MP3: &[u8] = bae_audio::test_fixtures::PLACEHOLDER_MP3;

/// Just the JPEG magic, enough to pass as an image.
fn minimal_jpeg() -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00]
}

/// Returns the fixture's OCR lines for an absolute path, none for others.
struct FixtureAnalyzer {
    /// The lines each image reads, by the name its bytes hold.
    responses: Mutex<HashMap<String, Vec<String>>>,
}

impl FixtureAnalyzer {
    fn new(responses: HashMap<String, Vec<String>>) -> Self {
        Self { responses: Mutex::new(responses) }
    }
}

impl ArtworkAnalyzer for FixtureAnalyzer {
    fn analyze(&self, image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable> {
        let text_lines = self
            .responses
            .lock()
            .unwrap()
            .get(bae_import::test_fixtures::image_name(image))
            .cloned()
            .unwrap_or_default();
        Ok(ArtworkAnalysis { barcodes: Vec::new(), text_lines })
    }
}

/// Build a fixture's release folder in `tmp`, returning it and the OCR lines
/// keyed by each artwork file's name.
fn materialize(fixture: &Fixture, tmp: &TestFolder) -> (PathBuf, HashMap<String, Vec<String>>) {
    // `{tmp}/{parent}/{release}`, from the last two path components.
    let (parent_name, release_base) = match fixture.sources.path_components.as_slice() {
        [] => (None, "release".to_string()),
        [single] => (None, single.clone()),
        components => {
            let len = components.len();
            (Some(components[len - 2].clone()), components[len - 1].clone())
        }
    };

    // Folder brackets go on the release folder's name.
    let mut release_folder_name = release_base.clone();
    for bracket in &fixture.sources.folder_brackets {
        release_folder_name.push_str(&format!(" [{bracket}]"));
    }

    let parent_dir = match parent_name {
        Some(p) => tmp.path().join(p),
        None => tmp.path().to_path_buf(),
    };
    tmp.create_folder(&parent_dir);
    let folder = parent_dir.join(&release_folder_name);
    tmp.create_folder(&folder);

    // One audio file so the folder is a candidate; audio file names feed no
    // pool.
    tmp.write(folder.join("sentinel.mp3"), PROBEABLE_MP3);

    // File names land on images, whose names the pass reads.
    for stem in &fixture.sources.filenames_generic {
        let name = format!("{stem}.jpg");
        tmp.write(folder.join(&name), minimal_jpeg());
    }

    // Each CUE field becomes a top-level TITLE.
    if !fixture.sources.cue_fields.is_empty() {
        let cue_body: String =
            fixture.sources.cue_fields.iter().map(|s| format!("TITLE \"{s}\"\n")).collect();
        tmp.write(folder.join("fixture.cue"), cue_body);
    }

    // Each text file becomes a `.txt` named after its declared path.
    for (idx, tf) in fixture.sources.text_files.iter().enumerate() {
        let basename = Path::new(&tf.path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("fixture-text-{idx}.txt"));
        let name = if Path::new(&basename).extension().is_some() {
            basename
        } else {
            format!("{basename}.txt")
        };
        tmp.write(folder.join(&name), tf.lines.join("\n"));
    }

    // Each artwork file is a stub JPEG; the OCR map carries its lines.
    let mut ocr_map: HashMap<String, Vec<String>> = HashMap::new();
    for art in &fixture.sources.artwork {
        let basename = Path::new(&art.path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Cover.jpg".to_string());
        let materialized = folder.join(&basename);
        tmp.write(&materialized, bae_import::test_fixtures::image_named(&basename));
        // The analyzer receives the bytes, which hold the name.
        ocr_map.insert(basename, art.lines.clone());
    }

    let canonical_folder = tmp.canonicalize(&folder);
    (canonical_folder, ocr_map)
}

/// Store `candidate`, the release at the watched folder `folder`, as a scan
/// of it does, so its run takes what the scan read.
async fn store_as_scanned(
    db: &bae_store::Store,
    folder: &Path,
    candidate: &bae_import::FolderCandidate,
) {
    let tables = bae_import::tables::ImportTables::new(db.clone());
    tables.add_watched_import_folder(folder).await.expect("the folder is watched");
    let generation = tables
        .begin_folder_scan(folder, bae_import::VolumeKind::Local)
        .await
        .expect("a scan of the folder begins");
    bae_import::store_scan_item(
        &tables,
        &bae_diagnostics::Diagnostics::noop(),
        folder,
        generation,
        &bae_import::folder_scanner::ScanItem::Valid(candidate.clone()),
    )
    .await
    .expect("the scan stores the folder")
    .expect("the scan's generation is current");
}

#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn drive_fixture(
    fixture: &Fixture,
    folder: PathBuf,
    ocr_map: HashMap<String, Vec<String>>,
) -> (Vec<String>, Vec<String>) {
    let (db, _lib_tmp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let candidates = bae_import::CandidateRuntime::for_test_over(db.clone());
    let tx = ImportEventBus::new(candidates.clone());
    let tasks = bae_diagnostics::OwnedTasks::new(
        bae_diagnostics::Diagnostics::noop(),
        tokio::runtime::Handle::current(),
        tokio_util::sync::CancellationToken::new(),
    );
    let handle: ExtractionService = ExtractionService::new(
        tasks,
        tx,
        candidates,
        db.clone(),
        bae_import::tables::ImportTables::new(db.clone()),
        bae_records::test_fixtures::test_records(&db),
        db.test_sources().files().clone(),
        bae_import::ScansRunningWatch::of_no_scans(),
        bae_diagnostics::Diagnostics::noop(),
    );
    let analyzer: Arc<dyn ArtworkAnalyzer> = Arc::new(FixtureAnalyzer::new(ocr_map));
    handle.register_analyzer(analyzer);

    let key = bae_import::CandidateKey::from(format!("fixture:{}", fixture.name).into_bytes());
    let files = bae_import::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        bae_import::ReleaseFileScope::Recursive,
        &bae_import::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("fixture scan");
    let candidate = bae_import::FolderCandidate {
        name: folder.file_name().unwrap().to_string_lossy().into_owned(),
        relative_folder: bae_import::RelativeFolder::root(),
        watched_folder_path: folder.clone(),
        file_root: folder.clone(),
        path: folder.clone(),
        files,
        scope: bae_import::ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        grouping: None,
    };
    store_as_scanned(&db, &folder, &candidate).await;
    let mut run = handle.start(
        bae_import::IdentifyRunId::for_test(1),
        key,
        ExtractionSource::Candidate { candidate },
        // What the pictures say is what the fixtures are for.
        Pictures::Check { handed_out: tokio::sync::oneshot::channel().0 },
    );

    // The run's watch holds its latest snapshot until the text settles.
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            if let Some(snapshot) = run.snapshot() {
                if let TextSignal::Settled { free_text, .. } = &snapshot.signals.text {
                    return (snapshot.signals.text.catalogs().to_vec(), free_text.clone());
                }
            }
            run.changed().await.expect("the extraction settles before it ends");
        }
    })
    .await
    .expect("the signals settle")
}

async fn assert_fixture(fixture_path: &Path) {
    let fixture = load_fixture(fixture_path);
    let tmp = TestFolder::new();
    let (folder, ocr_map) = materialize(&fixture, &tmp);
    let (catalogs, free_text) = drive_fixture(&fixture, folder, ocr_map).await;

    let fixture_name = fixture_path.file_name().unwrap().to_string_lossy();

    // Exact-match expectations override contains-only checks.
    if let Some(expected) = &fixture.expected.catalogs {
        assert_eq!(
            catalogs,
            expected.clone(),
            "[{fixture_name}] catalogs mismatch — got {catalogs:?}, expected {expected:?}",
        );
    }
    if let Some(expected) = &fixture.expected.free_text {
        assert_eq!(
            free_text,
            expected.clone(),
            "[{fixture_name}] free_text mismatch — got {free_text:?}, expected {expected:?}",
        );
    }

    // Loose-shape contains / not-contains checks.
    if let Some(required) = &fixture.expected.catalogs_contains {
        for s in required {
            assert!(
                catalogs.contains(s),
                "[{fixture_name}] expected catalog {s:?} to survive, got {catalogs:?}",
            );
        }
    }
    if let Some(required) = &fixture.expected.free_text_contains {
        for s in required {
            assert!(
                free_text.contains(s),
                "[{fixture_name}] expected free_text {s:?} to survive, got {free_text:?}",
            );
        }
    }
    if let Some(banned) = &fixture.expected.free_text_not_contains {
        for s in banned {
            assert!(
                !free_text.contains(s),
                "[{fixture_name}] free_text {s:?} should have been filtered, got {free_text:?}",
            );
        }
    }
}

/// Each fixture file is a test of its own, so the corpus runs in parallel.
macro_rules! candidate_text_fixtures {
    ($($test:ident: $file:literal,)*) => {
        $(
            #[tokio::test(flavor = "multi_thread")]
            async fn $test() {
                assert_fixture(&fixtures_dir().join($file)).await;
            }
        )*

        /// Every fixture file in the folder has a test above.
        #[test]
        fn every_candidate_text_fixture_has_a_test() {
            let mut tested: Vec<String> = vec![$($file.to_string()),*];
            let mut found: Vec<String> = bae_util::test_files::fixture_entries(&fixtures_dir())
                .into_iter()
                .filter(|name| name.ends_with(".json"))
                .collect();
            tested.sort_unstable();
            found.sort_unstable();
            assert_eq!(found, tested);
        }
    };
}

candidate_text_fixtures! {
    a_catalog_number_only_the_folder_name_carries_survives: "folder_name_only_catalog.json",
    a_booklet_of_credits_and_legal_prose_keeps_the_artist_and_album: "heavy_booklet.json",
    one_name_read_clean_and_garbled_keeps_its_clean_form: "ocr_variant_cluster.json",
    a_cover_alone_gives_the_artist_and_album: "single_image_minimal.json",
    a_double_sided_vinyl_drops_its_side_headers_and_credits: "vinyl_double_side.json",
}
