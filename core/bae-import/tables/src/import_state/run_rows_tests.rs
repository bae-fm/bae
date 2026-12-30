//! What each run published, and the signals it read, stored beside the
//! standings while the run stands.

use super::support::*;
use super::*;
use crate::import_state::signal_rows::StoredPaneSignals;
use crate::import_state::tests::{pane_candidate_key, stored_pane_candidate};
use crate::test_fixtures::{
    extracted_signals, manual_only, published, run, signals_context, triangulating,
};
use bae_catalogs::catalog::LookupCatalog;
use bae_identify::signals::PaneSignals;
use bae_import_base::candidate_standing::IdentificationStage;
use bae_import_base::Admission;
use std::collections::BTreeMap;

/// The run that `key`'s stored runtime holds, keyed by its run ID.
pub(crate) async fn stored_runs(
    tables: &ImportTables,
    key: &CandidateKey,
) -> BTreeMap<IdentifyRunId, PublishedRun> {
    tables
        .load_candidate_runtime(key)
        .await
        .expect("a test reads the runs table")
        .run
        .into_iter()
        .collect()
}

/// The signals of the run that `key` shows, as the pane's read has them;
/// `None` when it shows none or the run read none.
async fn shown_signals(tables: &ImportTables, key: &CandidateKey) -> Option<PaneSignals> {
    let rows = tables.store.read_rows(RuntimeOfParams { key: key.clone() }).await.unwrap();
    let state = rows.first()?.runtime.state.as_ref()?;
    StoredPaneSignals::of(state.signals.as_ref()).map(|signals| signals.signals().unwrap())
}

/// A folder candidate's run has its row only while the standing names it:
/// the write that moves the standing off the run deletes it, and a publish
/// after that stores nothing.
#[tokio::test]
async fn a_run_s_published_state_goes_in_the_write_that_moves_its_standing_off_it() {
    let (tables, key, files, _tmp) = scanned().await;
    let key = &key;
    admit(&tables, key, &files, Admission::Automatic).await;
    report(&tables, key, &files, run(1), manual_only()).await;
    assert_eq!(
        stored_runs(&tables, key).await,
        BTreeMap::from([(run(1), published(manual_only()))]),
        "the answer being written keeps what its run published"
    );

    admit(&tables, key, &files, Admission::Requested).await;
    assert!(
        stored_runs(&tables, key).await.is_empty(),
        "waiting for the next run, the standing names none"
    );
    assert!(!tables.publish_candidate_run(key, run(1), &triangulating(), None).await.unwrap());
    assert!(stored_runs(&tables, key).await.is_empty());

    report(&tables, key, &files, run(2), triangulating()).await;
    assert_eq!(
        stored_runs(&tables, key).await,
        BTreeMap::from([(run(2), published(triangulating()))])
    );
    change(&tables, key, IdentificationChange::RunEnded { run: run(2) }).await;
    assert!(stored_runs(&tables, key).await.is_empty());
}

/// A run publishes no `Idle` while it runs, so a folder candidate's run
/// publishing one is a bug of bae's own: the write fails with the bug the
/// store reports.
#[tokio::test]
async fn a_folder_candidate_s_run_publishing_idle_is_a_bug() {
    for starting in [false, true] {
        let (db, _tmp, heard) =
            bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;
        let (_, content_hash) = stored_pane_candidate(&db).await;
        let files = CandidateFiles { content_hash, file_edit_revision: 0 };
        let tables = ImportTables::new(db);
        let key = pane_candidate_key();
        admit(&tables, &key, &files, Admission::Automatic).await;
        report(&tables, &key, &files, run(1), triangulating()).await;

        let failed = match starting {
            true => tables
                .start_candidate_run(&key, &files, run(2), &IdentifyState::Idle, || false)
                .await
                .map(|_| ()),
            false => tables
                .publish_candidate_run(&key, run(1), &IdentifyState::Idle, None)
                .await
                .map(|_| ()),
        }
        .unwrap_err();

        let bug = crate::tests::the_reported_bug(&heard, &failed);
        assert!(bug.contains("published no state"), "{bug}");
    }
}

/// No run outlives the process: opening the library empties the runs table,
/// a library release's runs included.
#[tokio::test]
async fn opening_the_library_empties_every_run_s_published_state() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    tables.publish_release_run(release, run(1), &triangulating(), None).await.unwrap();
    assert!(!stored_runs(&tables, release).await.is_empty());

    tables.clear_candidate_standings().await.unwrap();
    assert!(stored_runs(&tables, release).await.is_empty());
}

/// A library release's run that ends, publishing `Idle`, goes; another run
/// of it stays.
#[tokio::test]
async fn a_release_run_that_ends_goes_alone() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    tables.publish_release_run(release, run(1), &manual_only(), None).await.unwrap();
    tables.publish_release_run(release, run(2), &triangulating(), None).await.unwrap();
    tables.publish_release_run(release, run(1), &IdentifyState::Idle, None).await.unwrap();
    assert_eq!(
        stored_runs(&tables, release).await,
        BTreeMap::from([(run(2), published(triangulating()))])
    );
}

/// A run whose clues named nothing, its title search waiting to go out.
fn search_waiting() -> bae_identify::IdentifyState {
    let mut context = signals_context(9);
    context.providers = vec![bae_catalogs::catalog::LookupCatalog::MusicBrainz];
    context.search.query = bae_identify::TitleSearch::of("Kind of Blue", "Miles Davis");
    bae_identify::IdentifyState::Triangulating {
        discid: bae_identify::DiscidProgress::Skipped,
        barcode: bae_identify::BarcodeProgress::Skipped,
        catalog: bae_identify::CatalogProgress::Skipped,
        isrc: bae_identify::IsrcProgress::Skipped,
        search: bae_identify::SearchProgress::Pending,
        context,
    }
}

/// What extraction read partway through: its artwork still being scanned,
/// with one barcode and one line of text so far.
fn scanning_signals() -> bae_identify::signals::Signals {
    bae_identify::signals::Signals {
        pane: bae_identify::signals::PaneSignals {
            origin: bae_catalogs::AudioOrigin { source: None, not_cd_rate: Some(96_000) },
            disc_id: bae_identify::signals::DiscIdSignal::Absent,
            barcode: bae_identify::signals::BarcodeSignal::Scanning {
                codes: vec![bae_identify::signals::SourcedValue::in_file(
                    "0123456789012".to_string(),
                    "back.jpg".to_string(),
                )],
            },
            text: bae_identify::signals::TextSignal::Scanning {
                catalogs: vec!["CK 40579".to_string()],
                free_text: Vec::new(),
            },
            isrcs: Vec::new(),
            track_titles: Vec::new(),
        },
        text_pool: vec![bae_identify::signals::TextLine {
            text: "Kind of Blue CK 40579".to_string(),
            origin: bae_identify::signals::TextOrigin::Artwork,
        }],
    }
}

/// A run in flight is stored in the verdict's shape — its steps still being
/// read, its cells looking up, the release its answers so far found, its
/// search waiting — with the signals it last read, and reads back as it
/// published, judged against those signals.
#[tokio::test]
async fn a_run_in_flight_reads_back_as_it_published() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    let signals = scanning_signals();
    let state = barcode_half_answered();
    tables.publish_release_run(release, run(1), &state, Some(&signals)).await.unwrap();
    let outcome = bae_identify::RunOutcome::of(&state).unwrap();
    let bae_identify::RunOutcome::Running { findings, .. } = &outcome else {
        panic!("a run partway through is running");
    };
    assert_eq!(findings.matches.len(), 1, "the half-answered barcode found one release");
    let found = findings.matches[0].release_id.clone();
    // The search form names the image the run is reading.
    assert_eq!(
        tables.load_search_head_for_test(release).await.artwork_image,
        Some(bae_identify::signals::ArtworkImageNumber { position: 1, total: 2 })
    );
    let stored = stored_runs(&tables, release).await;
    assert_eq!(stored.keys().collect::<Vec<_>>(), [&run(1)]);
    let published = &stored[&run(1)];
    assert_eq!(published.outcome, outcome);
    assert_eq!(shown_signals(&tables, release).await, Some(signals.pane.clone()));
    let bae_import_base::CandidateRuntimeView {
        identify_state: bae_import_base::ShownIdentifyState::State(shown),
        ..
    } = tables.subscribe_candidate_runtime(release).next_inline().await.unwrap().unwrap()
    else {
        panic!("a run in flight is shown as a state");
    };
    assert_eq!(
        shown.not_cd_rate,
        Some(96_000),
        "the shown state names the rate that rules out a CD"
    );
    // The run's rows hold the one card its write laid out for the release it
    // found.
    let leads: Vec<Vec<String>> = published
        .cards
        .cards
        .groups
        .iter()
        .map(|group| group.pressings().map(|row| row.lead().release_id.clone()).collect())
        .collect();
    assert_eq!(leads, [vec![found]]);

    // A later state without new signals keeps the ones the run read.
    tables.publish_release_run(release, run(1), &search_waiting(), None).await.unwrap();
    assert_eq!(
        stored_runs(&tables, release).await,
        BTreeMap::from([(
            run(1),
            bae_identify::PublishedRun {
                outcome: bae_identify::RunOutcome::of(&search_waiting()).unwrap(),
                cards: Default::default(),
            }
        )])
    );
    assert_eq!(
        shown_signals(&tables, release).await,
        Some(signals.pane.clone()),
        "the run keeps the signals it read"
    );
}

/// A folder candidate's run holds the signals it last read, and once the
/// standing moves off the run they are gone with it.
#[tokio::test]
async fn a_run_s_signals_go_with_it() {
    let (tables, key, files, _tmp) = scanned().await;
    let key = &key;
    admit(&tables, key, &files, Admission::Automatic).await;
    report(&tables, key, &files, run(1), triangulating()).await;
    assert_eq!(shown_signals(&tables, key).await, None);

    let scanning = scanning_signals();
    assert!(tables
        .publish_candidate_run(key, run(1), &triangulating(), Some(&scanning))
        .await
        .unwrap());
    assert_eq!(shown_signals(&tables, key).await, Some(scanning.pane));

    let settled = extracted_signals();
    assert!(tables
        .publish_candidate_run(key, run(1), &manual_only(), Some(&settled))
        .await
        .unwrap());
    change(&tables, key, IdentificationChange::RunAnswered { run: run(1), reads_pick: false })
        .await;
    assert_eq!(
        shown_signals(&tables, key).await,
        Some(settled.pane.clone()),
        "the answer being written still shows the signals it was judged against"
    );

    admit(&tables, key, &files, Admission::Requested).await;
    assert_eq!(shown_signals(&tables, key).await, None);
}

/// Every row a run owns goes with the run: its verdict-shaped rows, its
/// matches, its ledger and its signals.
#[tokio::test]
async fn a_run_s_rows_go_with_it() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    tables
        .publish_release_run(release, run(1), &barcode_half_answered(), Some(&scanning_signals()))
        .await
        .unwrap();
    // Each table's rows of run 1: by its own owner column, or through the
    // verdict or signals header its rows name.
    let owned = [
        "import_candidate_verdict",
        "import_candidate_match",
        "import_candidate_lookup_value",
        "import_candidate_lookup",
        "import_candidate_lookup_release",
        "import_candidate_lookup_provider",
        "import_candidate_signals",
        "import_candidate_signal_value",
        "import_candidate_text_line",
    ];
    let count = |table: &'static str| {
        let tables = tables.clone();
        async move {
            tables
                .store
                .read(move |sql| {
                    Ok(bae_store::statement_rows(
                        &sql,
                        &super::test_reads::RunRowCountsParams { run: 1 },
                    )?
                    .into_iter()
                    .find(|row| row.table_name == table)
                    .map(|row| row.held)
                    .expect("each owned table has its count"))
                })
                .await
                .unwrap()
        }
    };
    for table in owned {
        assert!(count(table).await > 0, "the run holds rows of {table}");
    }
    tables.publish_release_run(release, run(1), &IdentifyState::Idle, None).await.unwrap();
    for table in owned {
        assert_eq!(count(table).await, 0, "{table} keeps rows of a run that ended");
    }
}

/// Start a search of one query for `key`, every catalog asked, as a person
/// types it.
async fn start_typed_search(tables: &ImportTables, key: &CandidateKey) {
    let availability: Vec<_> = LookupCatalog::ALL
        .into_iter()
        .map(|catalog| bae_preferences::CatalogAvailability {
            catalog,
            state: bae_preferences::SourceAvailability::On,
        })
        .collect();
    tables.start_candidate_search(key, &typed_query(), &availability).await.unwrap();
}

fn typed_query() -> bae_catalogs::search::SearchQuery {
    bae_catalogs::search::SearchQuery::General {
        artist: "Artist Name".to_string(),
        album: "Album Title".to_string(),
    }
}

/// The search [`start_typed_search`] starts, as its read returns it before
/// any catalog answers.
fn typed_search() -> bae_import_base::candidate_search::CandidateSearch {
    bae_import_base::candidate_search::CandidateSearch {
        query: typed_query(),
        sources: LookupCatalog::ALL
            .into_iter()
            .map(|catalog| (catalog, bae_import_base::SourceSearch::Searching))
            .collect(),
        groups: Vec::new(),
        status: bae_import_base::SearchStatus::Searching,
    }
}

/// One query loads the runtime of every key at once: a folder candidate
/// holding only its standing and a search, a release holding two runs in
/// flight, which shows the later one, a release holding one, and a release
/// holding only a search; each under its own key, and the keys in key order.
#[tokio::test]
async fn every_key_read_together_holds_what_it_holds_alone() {
    let (tables, key, files, _tmp) = scanned().await;
    admit(&tables, &key, &files, Admission::Automatic).await;
    let first = CandidateKey::reidentify("release-1");
    let second = CandidateKey::reidentify("release-2");
    let third = CandidateKey::reidentify("release-3");
    tables.publish_release_run(&first, run(2), &search_waiting(), None).await.unwrap();
    tables
        .publish_release_run(&first, run(1), &barcode_half_answered(), Some(&scanning_signals()))
        .await
        .unwrap();
    tables.publish_release_run(&second, run(3), &search_waiting(), None).await.unwrap();
    start_typed_search(&tables, &key).await;
    start_typed_search(&tables, &third).await;

    let together = tables.load_candidate_runtimes().await.unwrap();
    let keys: Vec<_> = together.iter().map(|(held, _)| held.clone()).collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted, "the keys come in key order");
    assert_eq!(keys.len(), 4);
    let of = |key: &CandidateKey| together.iter().find(|(held, _)| held == key).map(|(_, r)| r);

    let folder = of(&key).unwrap();
    assert!(folder.run.is_none());
    assert!(folder.standing.identification.is_some());
    assert_eq!(tables.load_candidate_search_for_test(&key).await, Some(typed_search()));

    let two = of(&first).unwrap();
    assert_eq!(two.run, Some((run(2), published(search_waiting()))));

    let one = of(&second).unwrap();
    assert_eq!(one.run, Some((run(3), published(search_waiting()))));

    let search_only = of(&third).unwrap();
    assert!(search_only.run.is_none());
    assert!(search_only.standing.identification.is_none());

    for key in &keys {
        assert_eq!(of(key).unwrap(), &tables.load_candidate_runtime(key).await.unwrap());
    }
    assert_eq!(
        tables.load_candidate_runtime(&CandidateKey::reidentify("nothing")).await.unwrap(),
        StoredRuntime::default(),
        "loading a key with nothing running returns an empty runtime"
    );
}

/// A cell a run in flight has queued or under way names that run, so the
/// database holds it only while the verdict stands for the run.
#[tokio::test]
async fn a_run_s_cell_under_way_names_the_run_that_asks_it() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    tables
        .publish_release_run(release, run(4), &barcode_half_answered(), Some(&scanning_signals()))
        .await
        .unwrap();

    let asking: Vec<(String, i64, i64)> = tables
        .store
        .read(|sql| {
            Ok(bae_store::statement_rows(&sql, &super::test_reads::AskingCellsParams {})?
                .into_iter()
                .map(|cell| {
                    let asked_by = cell.asked_by.expect("an asked cell names the run that asked");
                    let run = cell.identify_run.expect("a lookup's verdict has its run");
                    (cell.answer, asked_by, run)
                })
                .collect())
        })
        .await
        .unwrap();
    assert_eq!(asking, [("looking_up".to_string(), 4, 4)]);
}

/// A run's wait on MusicBrainz stands through what the run publishes while it
/// runs, and the write that stores its answer ends it.
#[tokio::test]
async fn a_run_s_wait_on_musicbrainz_ends_in_the_write_of_its_answer() {
    let (tables, _tmp) = library().await;
    let release = &CandidateKey::reidentify("release-1");
    let busy = |tables: ImportTables| async move {
        tables
            .subscribe_candidate_runtime(release)
            .next_inline()
            .await
            .unwrap()
            .unwrap()
            .musicbrainz_busy
    };
    tables.publish_release_run(release, run(1), &triangulating(), None).await.unwrap();
    assert!(!busy(tables.clone()).await);

    tables.set_candidate_run_musicbrainz_wait(release, run(1), true).await.unwrap();
    tables.publish_release_run(release, run(1), &triangulating(), None).await.unwrap();
    assert!(busy(tables.clone()).await);

    tables.publish_release_run(release, run(1), &manual_only(), None).await.unwrap();
    assert!(!busy(tables.clone()).await);
}

/// A failure is recorded for a job's candidates in one write: for none of them
/// where a decision refused the run, and for none that a decision left no
/// identification.
#[tokio::test]
async fn a_job_s_failure_is_recorded_whole_or_not_at_all() {
    let (tables, key, files, _tmp) = scanned().await;
    let (copy, gone) = (CandidateKey::test("copy"), CandidateKey::test("gone"));
    let members: Vec<_> = [&key, &copy, &gone].map(|m| (m.clone(), files.clone())).into();
    let failure = bae_import_base::SaveFailure::NotWritten { error: "disk is full".to_string() };
    let stage = |key: CandidateKey| {
        let tables = tables.clone();
        async move {
            let standing = tables.load_candidate_standing(&key).await.unwrap();
            standing.identification.map(|identification| identification.stage)
        }
    };
    let queued = IdentificationStage::Queued { admission: Admission::Automatic };
    admit(&tables, &copy, &files, Admission::Automatic).await;
    admit(&tables, &key, &files, Admission::Automatic).await;
    report(&tables, &key, &files, run(1), triangulating()).await;

    change(&tables, &key, IdentificationChange::Ended).await;
    let failed = failure.clone();
    let written = tables.record_job_failure(run(1), members.clone(), failed).await;
    assert!(!written.unwrap(), "the run's answer is refused");
    assert_eq!(stage(copy.clone()).await, Some(queued));
    assert_eq!(stage(key.clone()).await, None);

    admit(&tables, &key, &files, Admission::Automatic).await;
    report(&tables, &key, &files, run(2), triangulating()).await;
    let written = tables.record_job_failure(run(2), members, failure.clone()).await;
    assert!(written.unwrap());
    let failed = Some(IdentificationStage::Failed { failure });
    assert_eq!(stage(key.clone()).await, failed);
    assert_eq!(stage(copy).await, failed);
    assert_eq!(stage(gone).await, None);
}
