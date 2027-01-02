//! An import run: its failure as stored, a retry after a source could not
//! be opened, an import that panics, what it spends and keeps, its reading
//! progress, and committing after a pass found its folder unchanged.

use super::*;
use crate::folder_scanner::ScanItem;
use crate::identification::tests::{list_subscription, next_page, page_rows, page_window, Fixture};
use crate::service::tests::*;
use crate::tables::import_state::test_reads::draft_rows;
use bae_util::test_channels::HANG_GUARD;

fn local_import_command(
    import_id: &str,
    candidate_key: &crate::CandidateKey,
    folder: &Path,
) -> ImportCommand {
    ImportCommand {
        import_id: import_id.to_string(),
        candidate_key: candidate_key.clone(),
        source: crate::release_candidate::CandidateSource {
            path: folder.to_path_buf(),
            scope: crate::ReleaseFileScope::Recursive,
            parts: Vec::new(),
        },
        selected_cover: None,
        destination: ImportDestination::ThisDevice,
        pick: None,
        read_file_tags: false,
        user_edit: None,
    }
}

/// The release this device imported from the files of the release the scan
/// stores at `key`.
async fn imported_release(test: &TestService, key: &crate::CandidateKey) -> Option<String> {
    let entry = test.service.tables.load_candidate_entry(key).await.unwrap();
    entry.expect("the scan stores the release").imported
}

/// A source file that cannot be opened mid-import fails the import with the
/// open's own error and leaves nothing of the release behind: no album, no
/// release, and the candidate's failure recorded for its pane. Importing the
/// same candidate again once the file opens lands the whole release.
#[tokio::test]
async fn an_import_that_cannot_open_a_source_writes_nothing_and_a_retry_lands_it() {
    let test = setup_import_service().await;
    let tables = test.service.tables.clone();
    let folder = test.temp.path().join("box-set");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for disc in 1..=2 {
        let disc_dir = folder.join(format!("CD{disc}"));
        test.temp.create_folder(&disc_dir);
        for track in 1..=3 {
            test.temp.copy_fixture(&fixture, disc_dir.join(format!("0{track} Track {track}.flac")));
        }
    }
    let (candidate_key, stored) = store_scanned_candidate(&test, &folder, "Box Set").await;
    let candidate = stored.candidate.clone();
    let expectation = || stored.clone();

    // The scan read every file; now one stops opening. Its size and
    // modification time are unchanged, so the import's identity check passes
    // and the failure is the open itself.
    let blocked_name = Path::new("CD2").join("02 Track 2.flac");
    let blocked =
        crate::tests::files::UnopenableFile::block(&test.temp, &folder.join(&blocked_name));
    test.service.queue_import_for_test(&candidate_key, "import-blocked").await;
    test.service
        .do_import(local_import_command("import-blocked", &candidate_key, &folder), expectation())
        .await;
    drop(blocked);

    let failure = tables
        .load_import_candidate_pane_rows(&candidate.content_hash)
        .await
        .unwrap()
        .failure
        .expect("the failed import is recorded on its candidate");
    let bae_diagnostics::UiError::Diagnostic { detail, .. } = &failure.error;
    assert!(
        detail.contains(&*blocked_name.to_string_lossy()),
        "the failure names the file that would not open: {detail}"
    );
    assert!(
        crate::test_fixtures::library_rows::library_counts(&test.db).await.albums == 0,
        "a failed import writes no album"
    );
    assert!(
        imported_release(&test, &candidate_key).await.is_none(),
        "a failed import writes no release of its files"
    );

    test.service.queue_import_for_test(&candidate_key, "import-retry").await;
    test.service
        .prepare_and_run_folder_import(
            "import-retry".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            expectation(),
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the retried import lands");

    assert_eq!(
        crate::test_fixtures::library_rows::library_counts(&test.db).await.albums,
        1,
        "the retry writes the release once"
    );
    assert_eq!(crate::test_fixtures::library_rows::library_counts(&test.db).await.releases, 1);
    let release = imported_release(&test, &candidate_key)
        .await
        .expect("the retried import records the release of its files");
    assert_eq!(
        bae_records::test_fixtures::test_records(&test.db)
            .get_tracks_for_release(&release)
            .await
            .unwrap()
            .len(),
        6
    );
}

/// Ids for an import whose first id panics, as a broken dependency of the
/// import's own work would.
struct IdsThatPanicOnce {
    panicked: std::sync::atomic::AtomicBool,
}

impl coven::IdSource for IdsThatPanicOnce {
    fn new_id(&self) -> uuid::Uuid {
        if !self.panicked.swap(true, std::sync::atomic::Ordering::SeqCst) {
            bae_diagnostics::test_panic::panics("the id source broke");
        }
        coven::IdSource::new_id(&coven::UuidIds)
    }
}

/// An import whose work panics fails as one that errs: its failure is
/// recorded on its candidate, the import doesn't report the panic again (the
/// panic hook reported it), and the worker takes up the next import of the
/// candidate, which lands.
#[tokio::test]
async fn an_import_that_panics_is_recorded_as_failed_and_the_next_import_runs() {
    let mut test = setup_import_service().await;
    let tables = test.service.tables.clone();
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    test.service.diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let folder = test.temp.path().join("album");
    test.temp.create_folder(&folder);
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for track in 1..=2 {
        test.temp.copy_fixture(&fixture, folder.join(format!("0{track} Track {track}.flac")));
    }
    let (candidate_key, stored) = store_scanned_candidate(&test, &folder, "Album").await;
    test.service.ids =
        Arc::new(IdsThatPanicOnce { panicked: std::sync::atomic::AtomicBool::new(false) });

    test.service.queue_import_for_test(&candidate_key, "import-panics").await;
    test.service
        .do_import(local_import_command("import-panics", &candidate_key, &folder), stored.clone())
        .await;

    let failure = tables
        .load_import_candidate_pane_rows(&stored.candidate.content_hash)
        .await
        .unwrap()
        .failure
        .expect("the panicked import is recorded on its candidate");
    let bae_diagnostics::UiError::Diagnostic { detail, .. } = failure.error;
    assert_eq!(detail, "internal import error: an import panicked: the id source broke");
    assert_eq!(bugs.reports(), Vec::new(), "the panic hook reported the panic");

    test.service.queue_import_for_test(&candidate_key, "import-again").await;
    test.service
        .do_import(local_import_command("import-again", &candidate_key, &folder), stored)
        .await;
    assert_eq!(
        crate::test_fixtures::library_rows::library_counts(&test.db).await.albums,
        1,
        "the next import lands the release"
    );
}

/// An import that fails after its candidate changed has no failure to record
/// on it, and that refusal is not a bug: the crash reporter hears nothing of it.
#[tokio::test]
async fn a_failed_import_whose_candidate_changed_meanwhile_files_no_bug_report() {
    let mut test = setup_import_service().await;
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    test.service.diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let folder = test.temp.path().join("album");
    test.temp.create_folder(&folder);
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    test.temp.copy_fixture(&fixture, folder.join("01 Track 1.flac"));
    let (candidate_key, mut stored) = store_scanned_candidate(&test, &folder, "Album").await;
    // The revision the import was queued against; the stored state has moved on.
    stored.candidate.file_edit_revision += 1;

    test.service.queue_import_for_test(&candidate_key, "import-stale").await;
    test.service
        .do_import(local_import_command("import-stale", &candidate_key, &folder), stored)
        .await;

    assert_eq!(bugs.reports(), Vec::new());
    assert!(
        !test.service.runtime.import_claimed(&candidate_key).await.unwrap(),
        "the import that ended claims its candidate no more"
    );
}

/// A failed import whose end the store refuses goes on until the store takes
/// it: its row says so, bae reports the refusal once, and the row ends with the
/// failure once the store works again.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_import_ends_once_the_store_takes_its_end() {
    let mut test = setup_import_service().await;
    let bugs = Arc::new(bae_diagnostics::HeardBugReports::new());
    test.service.diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let folder = test.temp.path().join("album");
    test.temp.create_folder(&folder);
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    test.temp.copy_fixture(&fixture, folder.join("01 Track 1.flac"));
    let (key, stored) = store_scanned_candidate(&test, &folder, "Album").await;
    let content_hash = stored.candidate.content_hash.clone();
    test.service.ids =
        Arc::new(IdsThatPanicOnce { panicked: std::sync::atomic::AtomicBool::new(false) });
    test.service.queue_import_for_test(&key, "import-fails").await;
    let step = crate::tables::import_state::StandingColumn::ImportStep;
    let validating = "validating_source_files";
    crate::tables::ImportTables::fail_standing_writes_leaving_for_test(
        test.temp.path(),
        step,
        validating,
    )
    .await;

    let import =
        test.service.do_import(local_import_command("import-fails", &key, &folder), stored);
    let repair = async {
        let (operation, _) =
            bae_diagnostics::test_panic::report_about(&bugs, "Recording that failure").await;
        assert_eq!(operation, "Record a failed import");
        assert!(test.service.runtime.import_claimed(&key).await.unwrap(), "the import goes on");
        crate::tables::ImportTables::allow_standing_writes_leaving_for_test(
            test.temp.path(),
            step,
            validating,
        )
        .await;
    };
    tokio::join!(import, repair);

    assert!(!test.service.runtime.import_claimed(&key).await.unwrap(), "the import is over");
    let failure = test.service.tables.load_import_failure(&content_hash).await.unwrap();
    assert!(failure.is_some(), "its failure is the candidate's");
}

/// The library album a person picks for an import to join: an album of its
/// own holding one release of one track, credited to "Picked Artist".
async fn picked_album(test: &TestService) -> bae_records::DbAlbum {
    let records = bae_records::test_fixtures::test_records(&test.db);
    let artist = crate::handle::tests::make_person("Picked Artist", None, None);
    records.insert_person(&artist).await.unwrap();
    let album = bae_records::DbAlbum::new_test("Picked Album", &coven::UuidIds);
    let release = bae_records::DbRelease::new_test(
        &album.id,
        &coven::IdSource::new_id(&coven::UuidIds).to_string(),
    );
    records
        .insert_album_with_release_and_tracks(
            &album,
            &[bae_records::DbAlbumPerson::new_test(&album.id, &artist.id)],
            &release,
            &[bae_records::DbReleaseMedium::new_test(&release.id)],
            &[bae_records::DbTrack::new_test(
                &release.id,
                &coven::IdSource::new_id(&coven::UuidIds).to_string(),
                "Track 1",
                1,
            )],
            &[],
        )
        .await
        .unwrap();
    album
}

/// The rows an import spends, written under `content_hash` the way the pane
/// and a run leave them: a found verdict with its release and the ledger
/// whose disc ID lookup found it, the lookups the person let it use, where
/// the pane was, a picked album and a link to an album, beside the draft and
/// the folder's cover the candidate holds.
async fn seed_spent_rows(
    test: &TestService,
    candidate_key: &crate::CandidateKey,
    content_hash: &str,
) {
    let tables = test.tables();
    let verdict = crate::tables::import_state::tests::sample_verdict();
    let row = crate::tables::import_state::tests::new_candidate_row(
        content_hash,
        &candidate_key.test_folder(),
        &verdict,
    );
    assert!(
        test.preparations.store_verdict(&row, &coven::UuidIds).await.unwrap(),
        "the verdict lands"
    );
    tables
        .save_import_candidate_lookup_choices(
            content_hash,
            &bae_identify::LookupChoices {
                chosen_catalogs: vec!["CAT-1".to_string()],
                ..bae_identify::LookupChoices::default()
            },
        )
        .await
        .unwrap();
    tables
        .save_import_pane_failure(
            candidate_key,
            Some(crate::PaneFailure {
                command: crate::PaneCommand::Unlink,
                error: bae_diagnostics::UiError::diagnostic(
                    bae_diagnostics::UiErrorCategory::Internal,
                    "the unlink failed",
                ),
            }),
        )
        .await
        .unwrap();
    let album = picked_album(test).await;
    tables
        .set_candidate_album_pick(
            candidate_key,
            crate::AlbumPick::Album { album_id: album.id.clone() },
        )
        .await
        .unwrap();
    let link = crate::ReleaseLink::Album(
        bae_identify::AlbumLink::new([bae_catalogs::records::MetadataRef::new(
            bae_catalogs::catalog::Catalog::MusicBrainz,
            "mb-group",
        )
        .unwrap()])
        .expect("one album of one catalog"),
    );
    test.preparations.replace_link(content_hash, Some(&link), &[]).await.unwrap();
}

/// How many rows each spent table holds under `content_hash`.
async fn spent_row_counts(test: &TestService, content_hash: &str) -> Vec<(String, i64)> {
    crate::tables::import_state::test_reads::spent_row_counts(&test.db, content_hash).await
}

/// The tab, title and artists of the candidate's row, as `tab|title|artists`,
/// with `-` for no artists.
async fn candidate_placements(test: &TestService) -> Vec<String> {
    crate::import_list::test_reads::candidate_placements(&test.db).await
}

/// A three-track folder with a front cover image, stored as a scanned
/// candidate named "Box Set".
async fn spent_rows_candidate(
    test: &TestService,
) -> (PathBuf, crate::CandidateKey, crate::tables::ImportExpectation) {
    let folder = test.temp.path().join("box-set");
    test.temp.create_folder(&folder);
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for track in 1..=3 {
        test.temp.copy_fixture(&fixture, folder.join(format!("0{track} Track {track}.flac")));
    }
    write_test_jpeg(&test.temp, &folder.join("front.jpg"));
    let (candidate_key, expectation) = store_scanned_candidate(test, &folder, "Box Set").await;
    (folder, candidate_key, expectation)
}

/// The import's own write deletes what the candidate holds that nothing reads
/// once its release is in — the verdict, its releases and its ledger, the
/// lookup choices, where the pane was, the artist and label decisions, the
/// picked album, and the draft with its source, its link and its cover — and
/// the folder's Done row shows the library album the release was filed
/// under.
#[tokio::test]
async fn an_import_deletes_what_it_spent_and_the_done_row_still_shows() {
    let test = setup_import_service().await;
    let (folder, candidate_key, expectation) = spent_rows_candidate(&test).await;
    let content_hash = expectation.candidate.content_hash.clone();
    seed_spent_rows(&test, &candidate_key, &content_hash).await;
    assert!(
        spent_row_counts(&test, &content_hash).await.iter().all(|(_, count)| *count > 0),
        "every spent table holds the candidate's rows before the import"
    );

    test.service.queue_import_for_test(&candidate_key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            expectation,
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the import lands");

    assert_eq!(
        spent_row_counts(&test, &content_hash)
            .await
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .collect::<Vec<_>>(),
        Vec::new(),
        "the import's write leaves none of what it spent"
    );
    let done = candidate_placements(&test).await;
    assert_eq!(
        done,
        vec!["done|Picked Album|Picked Artist".to_string()],
        "the picked album and its credit"
    );
}

/// An import that fails leaves the candidate's rows as they were, so a retry
/// reads what the person and the run settled.
#[tokio::test]
async fn a_failed_import_keeps_what_a_retry_reads() {
    let test = setup_import_service().await;
    let (folder, candidate_key, expectation) = spent_rows_candidate(&test).await;
    let content_hash = expectation.candidate.content_hash.clone();
    seed_spent_rows(&test, &candidate_key, &content_hash).await;
    let before = spent_row_counts(&test, &content_hash).await;

    let blocked =
        crate::tests::files::UnopenableFile::block(&test.temp, &folder.join("02 Track 2.flac"));
    test.service.queue_import_for_test(&candidate_key, "import-blocked").await;
    test.service
        .do_import(local_import_command("import-blocked", &candidate_key, &folder), expectation)
        .await;
    drop(blocked);

    assert!(imported_release(&test, &candidate_key).await.is_none(), "the import failed");
    assert_eq!(spent_row_counts(&test, &content_hash).await, before);
}

/// Store the scanned folder `folder` again as its watched root's next scan
/// reads it, as `name`.
async fn rescan_folder(test: &TestService, folder: &Path, name: &str) {
    let tables = &test.service.tables;
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();
    let generation = tables.begin_folder_scan(folder, crate::VolumeKind::Local).await.unwrap();
    crate::store_scan_item(
        tables,
        &bae_diagnostics::Diagnostics::noop(),
        folder,
        generation,
        &ScanItem::Valid(crate::folder_scanner::FolderCandidate {
            path: folder.to_path_buf(),
            file_root: folder.to_path_buf(),
            name: name.to_string(),
            files,
            watched_folder_path: folder.to_path_buf(),
            scope: crate::ReleaseFileScope::Recursive,
            file_edit_revision: 0,
            relative_folder: crate::RelativeFolder::test(name),
            grouping: None,
        }),
    )
    .await
    .unwrap()
    .expect("the stored scan generation is current");
    tables.finish_folder_scan(folder, generation, None).await.unwrap();
}

/// What the folder's row shows: its tab, title and artists.
async fn shown_row(test: &TestService) -> Vec<String> {
    candidate_placements(test).await
}

/// An imported candidate holds no draft, and a scan seeds none for it. The
/// write that deletes its release seeds the folder's blank draft and cover,
/// so the folder is back in Found as a new folder is when the scan reads no
/// tags: its blank draft, which nobody wrote, under its folder's name.
#[tokio::test]
async fn deleting_an_imported_release_seeds_the_folder_blank_draft_and_cover() {
    let test = setup_import_service().await;
    let tables = test.service.tables.clone();
    let (folder, candidate_key, expectation) = spent_rows_candidate(&test).await;
    let content_hash = expectation.candidate.content_hash.clone();
    test.service.queue_import_for_test(&candidate_key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            expectation,
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the import lands");
    let drafts = || async { draft_rows(&test.db, &content_hash).await.edits };
    // Under another name, so the scan writes the folder's row anew.
    rescan_folder(&test, &folder, "Box Set Renamed").await;
    assert_eq!(drafts().await, 0, "a scan seeds no draft for files imported here");
    let covers = || async { draft_rows(&test.db, &content_hash).await.covers };
    assert_eq!(covers().await, 0, "a scan seeds no cover for files imported here");

    let release_id = imported_release(&test, &candidate_key).await.expect("the import is recorded");
    bae_records::test_fixtures::delete_release(
        &bae_records::test_fixtures::test_records(&test.db),
        &release_id,
    )
    .await;
    assert_eq!(drafts().await, 1, "the deletion seeds the blank draft");
    assert_eq!(covers().await, 1, "the deletion stores the folder's cover");
    assert_eq!(shown_row(&test).await, vec!["pending|Box Set Renamed|-".to_string()]);
    let pane = test
        .import_list()
        .load_import_candidate(&candidate_key)
        .await
        .unwrap()
        .expect("the folder is listed");
    let draft = pane.draft().expect("a folder nobody imported holds a draft");
    assert!(draft.metadata_draft.is_blank(), "{:?}", draft.metadata_draft);
    assert_eq!(draft.metadata_draft.tracks.len(), 3);
    let stored = tables.load_import_candidate_states().await.unwrap();
    let state = stored.get(&content_hash).expect("the folder stores its state");
    assert_eq!(state.metadata_author, crate::MetadataAuthor::Nobody);
    assert_eq!(draft.metadata_provenance, None);
    assert_eq!(
        draft.cover.as_ref().map(|cover| cover.selection().clone()),
        Some(crate::CoverSelection::Local("front.jpg".to_string())),
        "the folder's own cover"
    );
    rescan_folder(&test, &folder, "Box Set").await;
    assert_eq!(drafts().await, 1, "the scan leaves a stored state as it is");
    assert_eq!(shown_row(&test).await, vec!["pending|Box Set|-".to_string()]);

    prepare_named_candidate(
        &test.service,
        &test.preparations,
        &content_hash,
        &candidate_key,
        "Box Set Again",
    )
    .await;
    assert_eq!(drafts().await, 1, "the first write changes the draft in place");
    assert_eq!(shown_row(&test).await, vec!["pending|Box Set Again|Artist Name".to_string()]);
}

#[tokio::test]
async fn reading_progress_advances_while_coven_prepares_a_dominant_file() {
    assert_reading_progress(ImportDestination::Cloud).await;
}

/// A local import reads each original whole too, for the hashes its move to
/// the cloud is checked against, so its progress counts the bytes read.
#[tokio::test]
async fn local_reading_progress_advances_while_coven_reads_a_dominant_file() {
    assert_reading_progress(ImportDestination::ThisDevice).await;
}

async fn assert_reading_progress(destination: ImportDestination) {
    let test = setup_import_service().await;
    let folder = test.temp.path().join("reading-progress-candidate");
    test.temp.create_folder(&folder);
    test.temp.write(folder.join("01-payload.bin"), vec![0x5a; 1024 * 1024]);
    test.temp.copy_fixture(
        bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac"),
        folder.join("00-track.flac"),
    );
    let track_bytes = test.temp.metadata(folder.join("00-track.flac")).len();
    // The percent once the track, read first, is read: what counting whole
    // files alone would report until the payload is read too.
    let after_track = (track_bytes * 100 / (track_bytes + 1024 * 1024)) as u8;
    let (candidate_key, expectation) =
        store_scanned_candidate(&test, &folder, "Reading Progress Candidate").await;
    let service = &test.service;

    let mut events = service.event_tx.every_event();
    service.queue_import_for_test(&candidate_key, "import-reading-progress").await;
    service
        .prepare_and_run_folder_import(
            "import-reading-progress".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder,
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            expectation,
            destination,
        )
        .await
        .unwrap();

    let mut reading_percents = Vec::new();
    loop {
        match events.try_recv() {
            Ok(crate::ImportEvent::ImportProgress {
                progress:
                    ImportProgress::Progress {
                        percent: Some(percent),
                        phase: ImportPhase::ReadingFiles,
                        ..
                    },
                ..
            }) => reading_percents.push(percent),
            Ok(_) => {}
            Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
            Err(error) => panic!("import progress event stream failed: {error}"),
        }
    }
    assert_eq!(reading_percents.first(), Some(&0));
    assert_eq!(reading_percents.last(), Some(&100));
    assert!(
        reading_percents.iter().any(|percent| (after_track + 1..100).contains(percent)),
        "a release dominated by one file must advance while that file is read, past \
         {after_track}%: {reading_percents:?}",
    );
    assert!(
        reading_percents.windows(2).all(|pair| pair[0] <= pair[1]),
        "the candidate's Reading Files progress must never move backward: {reading_percents:?}",
    );
}

/// A pass that finds a folder unchanged stamps its file-tag reading with the
/// pass's generation. An import queued against that reading before the pass
/// still commits: what the files say did not change.
#[tokio::test]
async fn an_import_commits_after_a_pass_finds_its_folder_unchanged() {
    let test = setup_import_service().await;
    let tables = test.service.tables.clone();
    let root = test.temp.path().join("watched");
    let folder = root.join("Album");
    test.temp.create_folder(&folder);
    test.temp.write(folder.join("01.flac"), flac());
    let root_text = root.to_string_lossy().into_owned();
    let key = crate::CandidateKey::folder(&folder);
    tables.add_watched_import_folder(std::path::Path::new(&root_text)).await.unwrap();
    let (scan, _) = test.scan();
    scan.rescan(&root).await.unwrap();
    let candidate = tables.load_release_candidate(&key).await.unwrap().unwrap().unwrap();
    let hash = candidate.files.content_hash();
    let revision =
        prepare_named_candidate(&test.service, &test.preparations, &hash, &key, "Album Title")
            .await;
    let reading = async || {
        tables.load_candidate_file_tag_snapshot(&key).await.unwrap().unwrap().snapshot.unwrap()
    };
    let queued = reading().await;

    scan.rescan(&root).await.unwrap();
    assert_eq!(reading().await, queued, "the pass keeps the reading");

    test.service.queue_import_for_test(&key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            key,
            candidate.source(),
            crate::tables::ImportExpectation {
                candidate: crate::CandidateAsRead {
                    content_hash: hash,
                    file_edit_revision: candidate.file_edit_revision,
                    metadata_revision: revision,
                },
                file_tag_snapshot: queued,
            },
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the reading the import was queued against still stands");
}

/// A release keeps what its scan read of each document: its rip log, its
/// AccurateRip report, its playlist and its text file come back as those
/// kinds of document, and a PDF, which is no document, as a PDF.
#[tokio::test]
async fn an_imported_release_keeps_each_documents_kind() {
    use bae_records::{DocumentKind, ReleaseFileRole};
    use bae_util::content_type::ContentType;
    let test = setup_import_service().await;
    let folder = test.temp.path().join("Album");
    test.temp.create_folder(&folder);
    test.temp.write(folder.join("01.flac"), flac());
    test.temp.write(folder.join("Album.log"), b"Exact Audio Copy V1.0\n");
    test.temp.write(folder.join("Album.accurip"), b"[AccurateRip ID: 0001] found.\n");
    test.temp.write(folder.join("Album.m3u"), b"01.flac\n");
    test.temp.write(folder.join("notes.txt"), b"Recorded live.\n");
    test.temp.write(folder.join("booklet.pdf"), b"%PDF-1.4\n");
    let (candidate_key, stored) = store_scanned_candidate(&test, &folder, "Album").await;

    test.service.queue_import_for_test(&candidate_key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            stored,
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the release imports");

    let release = imported_release(&test, &candidate_key)
        .await
        .expect("the import records the release of its files");
    let files = bae_records::test_fixtures::test_records(&test.db)
        .get_files_for_release(&release)
        .await
        .unwrap();
    let stored_as = |name: &str| {
        let file = files
            .iter()
            .find(|file| file.original_filename == name)
            .unwrap_or_else(|| panic!("{name} is among the release's files"));
        (file.role, file.content_type.clone())
    };
    assert_eq!(
        stored_as("Album.log"),
        (ReleaseFileRole::Document(DocumentKind::RipLog), ContentType::PlainText)
    );
    assert_eq!(
        stored_as("Album.accurip"),
        (ReleaseFileRole::Document(DocumentKind::AccurateRipReport), ContentType::PlainText)
    );
    assert_eq!(
        stored_as("Album.m3u"),
        (ReleaseFileRole::Document(DocumentKind::Playlist), ContentType::PlainText)
    );
    assert_eq!(
        stored_as("notes.txt"),
        (ReleaseFileRole::Document(DocumentKind::Text), ContentType::PlainText)
    );
    assert_eq!(stored_as("booklet.pdf"), (ReleaseFileRole::Other, ContentType::Pdf));
}

/// A release keeps what the person decided about its CUE sheet in the import
/// pane (the audio of each `FILE` line, the disc of the sheet), naming the
/// release's own files, so identifying it again reads them.
#[tokio::test]
async fn an_imported_release_keeps_the_sheet_decisions_the_person_made() {
    let test = setup_import_service().await;
    let folder = test.temp.path().join("Album");
    test.temp.create_folder(&folder);
    let fixture = bae_audio::test_fixtures::cue_flac_dir();
    test.temp.copy_fixture(fixture.join("Test Album.flac"), folder.join("Test Album.flac"));
    test.temp.copy_fixture(fixture.join("Test Album.cue"), folder.join("Test Album.cue"));
    let (candidate_key, stored) = store_scanned_candidate(&test, &folder, "Album").await;
    let content_hash = stored.candidate.content_hash.clone();
    let mut decided = crate::folder_scanner::CandidateFileEdits::default();
    decided.sheet_bindings.set_reference(
        "Test Album.cue".to_string(),
        "Test Album.flac".to_string(),
        crate::folder_scanner::UserSheetBinding::Describes {
            file_id: "Test Album.flac".to_string(),
        },
    );
    decided.sheet_places.set(
        "Test Album.cue".to_string(),
        crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(1)),
    );
    test.service.tables.store_file_edits_for_test(&content_hash, decided.clone()).await;

    test.service.queue_import_for_test(&candidate_key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            stored,
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the release imports");

    let release = imported_release(&test, &candidate_key)
        .await
        .expect("the import records the release of its files");
    let kept = test.service.tables.load_release_sheet_decisions(&release).await.unwrap();
    assert_eq!(kept, decided);
}

/// Audio the draft has no track for is left out of the import: the release has
/// a track and a file for each of the draft's tracks, and no file of the rest.
#[tokio::test]
async fn an_import_leaves_out_the_audio_its_draft_has_no_track_for() {
    let test = setup_import_service().await;
    let tables = test.service.tables.clone();
    let folder = test.temp.path().join("Album");
    test.temp.create_folder(&folder);
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for track in 1..=3 {
        test.temp.copy_fixture(&fixture, folder.join(format!("0{track} Track {track}.flac")));
    }
    test.temp.write(folder.join("rip.log"), "a rip log");
    let (candidate_key, mut expectation) = store_scanned_candidate(&test, &folder, "Album").await;
    let content_hash = expectation.candidate.content_hash.clone();
    let mut preparation = crate::tables::preparations::stored_preparation(&tables, &content_hash)
        .await
        .unwrap()
        .expect("the scanned candidate is prepared");
    preparation.metadata.draft.tracks.remove(1);
    expectation.candidate.metadata_revision = tables
        .apply_source(
            &expectation.candidate,
            &candidate_key,
            &preparation.metadata,
            &coven::UuidIds,
        )
        .await
        .unwrap();

    test.service.queue_import_for_test(&candidate_key, "import-1").await;
    test.service
        .prepare_and_run_folder_import(
            "import-1".to_string(),
            candidate_key.clone(),
            crate::release_candidate::CandidateSource {
                path: folder.clone(),
                scope: crate::ReleaseFileScope::Recursive,
                parts: Vec::new(),
            },
            expectation,
            ImportDestination::ThisDevice,
        )
        .await
        .expect("the release imports");

    let release = imported_release(&test, &candidate_key)
        .await
        .expect("the import records the release of its files");
    let records = bae_records::test_fixtures::test_records(&test.db);
    assert_eq!(records.get_tracks_for_release(&release).await.unwrap().len(), 2);
    let mut files: Vec<_> = records
        .get_files_for_release(&release)
        .await
        .unwrap()
        .into_iter()
        .map(|file| file.original_filename)
        .collect();
    files.sort();
    assert_eq!(files, ["01 Track 1.flac", "03 Track 3.flac", "rip.log"]);
}

/// An import reads as importing from its start until the write of its
/// release, which takes the row to Done: the import is held with every step
/// but that write done, and the list reads it as importing from the start to
/// the hold. No delivery after shows the row on Found with its import ended,
/// gone from Found with no release, or on Done still importing.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_reads_as_importing_until_its_release_is_written() {
    let fixture = Fixture::importing("standing-import-to-done").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.identify_ready(&dir, "mb-standing-import", "rg-standing-import").await;

    let list = list_subscription(&fixture, page_window(50)).await;
    let initial = next_page(&fixture, &list).await;
    assert!(page_rows(&initial)[&key].1.import_step().is_none());
    let import_list = crate::import_list::ImportList::new(fixture.db.clone());
    assert_eq!(import_list.load_tab_counts().await.unwrap().done, 0);
    // The pane reads where the candidate stands and whether this device
    // imported it in one read; it is followed beside the list so no read of
    // it is passed over.
    let mut pane = fixture.import.follow_candidate_head_for_test(Some(key.clone()));
    pane.next_inline().await.expect("the query stays open").result.unwrap();
    let pane_saw_both = bae_util::test_spawn::task(async move {
        loop {
            let detail = pane
                .next_inline()
                .await
                .expect("the query stays open")
                .result
                .unwrap()
                .expect("the candidate stays stored");
            if matches!(detail.stage, crate::CandidateStage::Imported { .. }) {
                return detail.live.facts.importing();
            }
        }
    });

    let writes = fixture.import.hold_imports(crate::import_cancel::HoldPoint::Write);
    fixture.import.start_import(&key).await.unwrap();
    let started =
        fixture.import.read_list_for_test(list.request().clone(), Vec::new()).await.unwrap();
    assert!(
        page_rows(&started)[&key].1.import_step().is_some(),
        "the row reads as importing once the import starts"
    );
    tokio::time::timeout(HANG_GUARD, writes.reached())
        .await
        .expect("the import reaches the write of its release");
    let held = next_page(&fixture, &list).await;
    assert!(
        page_rows(&held)[&key].1.import_step().is_some(),
        "the list reads the row as importing while its release is not written"
    );
    assert_eq!(import_list.load_tab_counts().await.unwrap().done, 0);

    writes.release();
    loop {
        let snapshot = next_page(&fixture, &list).await;
        match page_rows(&snapshot).remove(&key) {
            Some((_, live)) => assert!(
                live.import_step().is_some(),
                "a delivery shows the row on Found with its import ended: {live:?}"
            ),
            None => {
                assert_eq!(
                    import_list.load_tab_counts().await.unwrap().done,
                    1,
                    "the row left Found without its release"
                );
                break;
            }
        }
    }
    assert!(
        !tokio::time::timeout(HANG_GUARD, pane_saw_both)
            .await
            .expect("the pane reads the release")
            .expect("the pane is followed to the end"),
        "a read shows the release beside the import still going"
    );
}
