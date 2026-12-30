//! What one settled answer does to its job: the job ends, and a run that
//! stores an auto-importable verdict imports its candidate when "Import
//! automatically when identified" is on, or when a person asked for the
//! import while the pick was read.

use crate::identification::tests::*;
use bae_catalogs::test_releases::{mb_barcode_search_json, mb_release_json};
use bae_util::test_channels::HANG_GUARD;
use std::path::PathBuf;
use std::sync::Arc;

/// Which command asks for an import.
#[derive(Clone, Copy)]
enum Asked {
    FromThePane,
    FromASelection,
}

impl Fixture {
    /// Ask to import a disc-ID candidate, whose one release `release_id` its
    /// run picks unattended, once the run has picked it and before the pick is
    /// written. The commit lock decides the order: the ask waits for it ahead
    /// of the run's write, and finds the pick being read. The pick's cover is
    /// held. Returns the candidate's folder and key, what the ask did, and the
    /// commit lock, which the run's write waits for.
    async fn asking_while_its_pick_is_read(
        &self,
        release_id: &str,
        group_id: &str,
        asked: Asked,
    ) -> (PathBuf, crate::CandidateKey, crate::ImportStart, crate::FolderStateCommitGuard) {
        self.set_identify_automatically(false).await;
        let dir = self.disc_id_candidate("Album");
        let key = crate::CandidateKey::folder(&dir);
        self.route_disc_id_match(&dir, release_id, group_id, 2);
        self.provider.hold(&format!("/release-group/{group_id}/front"));
        self.scan(1).await;

        let commit = self.import.folder_state_commit();
        let held = commit.lock("hold for a test").await;
        let asking = bae_util::test_spawn::task({
            let import = self.import.clone();
            let key = key.clone();
            async move {
                match asked {
                    Asked::FromThePane => import.start_import(&key).await,
                    Asked::FromASelection => import.import_selected(&key).await,
                }
            }
        });
        self.commit_waiters_reach(1).await;
        // Behind the ask and ahead of the run's write, to read what the ask
        // left before the write ends the run.
        let between = bae_util::test_spawn::task({
            let commit = commit.clone();
            async move { commit.lock("look between the ask and the write").await }
        });
        self.commit_waiters_reach(2).await;
        self.start_explicit_lookup(&dir);
        self.commit_waiters_reach(3).await;
        drop(held);

        let started = tokio::time::timeout(HANG_GUARD, asking)
            .await
            .expect("the ask returns")
            .expect("the ask does not panic")
            .expect("the import is asked for");
        let between = between.await.expect("the lock is taken");
        assert_eq!(
            self.identification_status(&key).await,
            Some(crate::IdentificationStatus::ReadingPick { import_asked: true }),
            "the read goes on, asked to import"
        );
        assert!(
            self.import
                .candidate_runtime(&key)
                .await
                .unwrap()
                .is_some_and(|runtime| runtime.import.is_none()),
            "nothing is claimed while the pick is read"
        );
        (dir, key, started, between)
    }

    async fn commit_waiters_reach(&self, count: usize) {
        tokio::time::timeout(HANG_GUARD, self.import.folder_state_commit().waiting_reaches(count))
            .await
            .unwrap_or_else(|_| panic!("{count} callers wait for the commit lock"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_automatic_run_that_settles_auto_importable_imports_its_candidate_once() {
    let fixture = Fixture::importing("auto-importable").await;
    fixture.set_import_when_identified(true).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-auto", "rg-auto", 2);
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.drain_automatic().await;
    assert_eq!(fixture.judgement_for(&dir).await, (true, None));

    let (imports, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(imports.len(), 1, "one import of the candidate: {imports:?}");
    assert_eq!(failure, None, "the import completes");

    fixture.rescan(&fixture.import, 1).await;
    fixture.drain_automatic().await;
    assert_no_import(&fixture, &mut events, &key, "the watched folder was read again").await;
}

/// An unattended pick drafts from its run's read, and the import reads the
/// release no further: it commits the records that read stored, without the
/// Discogs release that the release's own page links, which the Disc ID
/// answer did not list.
#[tokio::test(flavor = "multi_thread")]
async fn an_automatic_import_reads_its_release_no_further() {
    let fixture = Fixture::importing("import-reads-no-further").await;
    fixture.set_import_when_identified(true).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    let mut page: serde_json::Value = serde_json::from_str(&mb_release_json(
        "mb-full",
        "rg-full",
        &[fixture.probed_total_ms(&dir), 0],
    ))
    .expect("the release fixture parses");
    page["relations"] = serde_json::json!([{
        "target-type": "url",
        "type": "discogs",
        "url": { "resource": "https://www.discogs.com/release/4242" }
    }]);
    fixture.provider.route("/release/mb-full?", 200, page.to_string());
    fixture.route_disc_id_match(&dir, "mb-full", "rg-full", 2);
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.drain_automatic().await;

    let (_, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(failure, None, "the import completes: {:?}", fixture.provider.requests());
    assert_eq!(fixture.count_release_lookups("mb-full"), 0, "{:?}", fixture.provider.requests());
    assert_eq!(release_records(&fixture.db).await, vec!["musicbrainz mb-full".to_string()]);
}

/// With the setting off, an auto-importable verdict waits for a person.
#[tokio::test(flavor = "multi_thread")]
async fn an_automatic_run_that_settles_auto_importable_with_the_setting_off_imports_nothing() {
    let fixture = Fixture::new("auto-import-setting-off").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-setting-off", "rg-setting-off", 2);
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.drain_automatic().await;

    assert_eq!(fixture.judgement_for(&dir).await, (true, None));
    assert_no_import(&fixture, &mut events, &key, "the run settled with the setting off").await;
}

/// Two pressings are a question for the person, so nothing is imported.
#[tokio::test(flavor = "multi_thread")]
async fn an_automatic_run_that_settles_needing_you_imports_nothing() {
    let fixture = Fixture::new("auto-import-needs-you").await;
    fixture.set_import_when_identified(true).await;
    fixture.import.register_artwork_analyzer(Arc::new(BarcodeAnalyzer {
        barcode: PAIRED_BARCODE.to_string(),
    }));
    let dir = fixture.barcode_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.provider.route(
        "/release?",
        200,
        mb_barcode_search_json(&[
            ("mb-two-1", "rg-two-1", PAIRED_BARCODE),
            ("mb-two-2", "rg-two-1", "9876543210987"),
        ]),
    );
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.drain_automatic().await;

    assert_eq!(fixture.judgement_for(&dir).await, (false, None));
    assert_no_import(&fixture, &mut events, &key, "the run settled needing a person").await;
}

/// Turning the setting on imports only what settles from then on: a candidate
/// already identified and ready stays where it is for the person.
#[tokio::test(flavor = "multi_thread")]
async fn a_candidate_auto_importable_before_the_setting_was_on_is_not_imported() {
    let fixture = Fixture::new("auto-import-earlier").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.identify_ready(&dir, "mb-earlier", "rg-earlier").await;
    let mut events = fixture.import.every_event();

    fixture.set_import_when_identified(true).await;
    fixture.rescan(&fixture.import, 1).await;
    fixture.drain_automatic().await;

    assert_no_import(&fixture, &mut events, &key, "the setting was turned on").await;
}

/// Identify or a retry is a run like an automatic one: what it picks
/// unattended is imported, whether or not identification also runs on its own.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_a_person_asked_for_imports_its_candidate_with_identifying_automatically_off() {
    let fixture = Fixture::importing("auto-import-requested").await;
    fixture.set_identify_automatically(false).await;
    fixture.set_import_when_identified(true).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-requested", "rg-requested", 2);
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.start_explicit_lookup(&dir);

    let (imports, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(imports.len(), 1, "one import of the candidate: {imports:?}");
    assert_eq!(failure, None, "the import completes");
}

/// With the setting off, what a person's run picks unattended waits for them.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_a_person_asked_for_with_the_setting_off_imports_nothing() {
    let fixture = Fixture::new("auto-import-requested-setting-off").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-requested-off", "rg-requested-off", 2);
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();

    fixture.start_explicit_lookup(&dir);
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the person's run ends");

    assert_eq!(fixture.judgement_for(&dir).await, (true, None));
    assert_no_import(&fixture, &mut events, &key, "the person's run settled with the setting off")
        .await;
}

/// Import from the pane while the pick is read does not cancel the read nor
/// import the draft stored now: it waits, and the candidate imports once,
/// after the pick is stored and its cover fetched, with importing when
/// identified off.
#[tokio::test(flavor = "multi_thread")]
async fn import_from_the_pane_while_the_pick_is_read_imports_it_once_stored() {
    let fixture = Fixture::importing("import-asked-from-the-pane").await;
    let mut events = fixture.import.every_event();
    let (dir, key, started, write_waits) =
        fixture.asking_while_its_pick_is_read("mb-pane", "rg-pane", Asked::FromThePane).await;
    assert_eq!(started, crate::ImportStart::WhenPickReady);
    drop(write_waits);

    fixture.provider.release();
    let (imports, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(imports.len(), 1, "one import of the candidate: {imports:?}");
    assert_eq!(failure, None, "the import completes");
    let row = fixture.stored_for(&dir).await.expect("the candidate's row");
    assert!(
        row.identify.is_none(),
        "the import's write deletes the verdict it imported the pick of"
    );
    assert_eq!(
        release_records(&fixture.db).await,
        vec!["musicbrainz mb-pane".to_string()],
        "what imported is the pick's draft, read from the picked release"
    );

    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue has nothing left to do");
    assert_no_import(&fixture, &mut events, &key, "the asked-for import ended").await;
}

/// An Import asked while the pick of a folder with unread pictures is read is
/// the person's decision: no check is owed, and the import goes ahead.
#[tokio::test(flavor = "multi_thread")]
async fn import_while_the_pick_of_a_pictured_folder_is_read_owes_no_check() {
    let fixture = Fixture::importing("import-asked-unchecked").await;
    let picture = fixture.root.join("Album").join("cover.png");
    fixture.temp.write(picture, cover_png());
    let mut events = fixture.import.every_event();
    let (dir, key, _, write_waits) =
        fixture.asking_while_its_pick_is_read("mb-asked", "rg-asked", Asked::FromThePane).await;
    drop(write_waits);
    fixture.provider.release();

    assert_eq!(await_import_ending(&mut events, &key).await.1, None);
    let hash = fixture.content_hash(&dir);
    assert!(fixture.tables().load_picture_check(&hash).await.unwrap().is_none());
    assert_eq!(release_records(&fixture.db).await, vec!["musicbrainz mb-asked".to_string()]);
}

/// Import of a selection reaching a row whose pick is read asks the same,
/// rather than refusing the row as one being identified.
#[tokio::test(flavor = "multi_thread")]
async fn importing_a_selection_while_the_pick_is_read_imports_it_once_stored() {
    let fixture = Fixture::importing("import-asked-from-a-selection").await;
    let mut events = fixture.import.every_event();
    let (_dir, key, started, write_waits) = fixture
        .asking_while_its_pick_is_read("mb-selection", "rg-selection", Asked::FromASelection)
        .await;
    assert_eq!(started, crate::ImportStart::WhenPickReady);
    drop(write_waits);

    fixture.provider.release();
    let (imports, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(imports.len(), 1, "one import of the candidate: {imports:?}");
    assert_eq!(failure, None, "the import completes");

    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue has nothing left to do");
    assert_no_import(&fixture, &mut events, &key, "the asked-for import ended").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn identified_progress_is_emitted_after_the_verdict_is_committed() {
    let fixture = Fixture::new("progress-after-commit").await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route(
        "/discid/",
        200,
        discid_json("mb-progress-commit", "rg-progress-commit", &[probed, 0]),
    );
    fixture.provider.route(
        "/release/mb-progress-commit?",
        200,
        mb_release_json("mb-progress-commit", "rg-progress-commit", &[probed, 0]),
    );
    fixture.scan(1).await;

    let mut counts = fixture.import.every_identification_count_for_test();
    let pass = fixture.drain_automatic_task();

    let mut opened = false;
    loop {
        let count = tokio::time::timeout(HANG_GUARD, counts.recv())
            .await
            .expect("identification progress arrives")
            .expect("the count stays open");
        match count {
            (0, 1) => opened = true,
            (0, 0) if opened => {
                assert!(
                    fixture.identified_for(&dir).await.is_some(),
                    "the identification result must be readable before the batch ends"
                );
                break;
            }
            _ => continue,
        }
    }

    pass.await.expect("the drain joins");
}

/// A finished candidate leaves nothing behind: its driver deregisters at its
/// verdict, and the queue holds no entry for it.
#[tokio::test(flavor = "multi_thread")]
async fn a_finished_candidate_leaves_no_driver_behind() {
    let fixture = Fixture::new("no-driver-left").await;
    let dir = fixture.disc_id_candidate("Album");
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route("/discid/", 200, discid_json("mb-drv-1", "rg-drv-1", &[probed, 0]));
    fixture.provider.route(
        "/release/mb-drv-1?",
        200,
        mb_release_json("mb-drv-1", "rg-drv-1", &[probed, 0]),
    );
    fixture.scan(1).await;
    let key = crate::CandidateKey::folder(&dir);

    fixture.drain_automatic().await;

    assert!(fixture.identified_for(&dir).await.is_some(), "the candidate really was identified");
    assert!(
        !fixture.import.is_identifying(&key),
        "and its driver is gone: the run ended at the verdict it reached"
    );
    assert_eq!(
        fixture.identification_status(&key).await,
        None,
        "and the queue holds nothing for a candidate it has finished with"
    );
}

/// The setting that decides an automatic import failing to read is recorded
/// as the candidate's failed import, as any other refused start is.
#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_import_setting_is_the_candidates_failed_import() {
    let fixture = Fixture::importing("import-setting-unreadable").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.scan(1).await;
    bae_preferences::plant_unknown_replay_gain_mode_for_test(fixture.temp.path());

    fixture.import.import_when_identified(&key, false, true).await;

    let pane = fixture
        .context
        .tables
        .load_import_candidate_pane_rows(&fixture.content_hash(&dir))
        .await
        .unwrap();
    assert!(pane.failure.is_some(), "the refused start is recorded");
}

/// Each catalog record of every release, as its catalog and key.
async fn release_records(db: &bae_store::Store) -> Vec<String> {
    crate::test_fixtures::library_rows::every_release_record(db).await
}

/// The row of a run reading its pick is Identified, counted under Identified
/// and not In Progress, shows no lookup at work, and offers importing beside
/// cancelling the run and skipping; its pane shows the pick being read until
/// it is stored.
#[tokio::test(flavor = "multi_thread")]
async fn a_row_whose_pick_is_being_read_is_identified() {
    let fixture = Fixture::new("reading-the-pick-row").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-row", "rg-row", 2);
    fixture.scan(1).await;
    let list = list_subscription(&fixture, page_window(50)).await;
    let initial = next_page(&fixture, &list).await;
    assert_eq!(counted(&initial, crate::PendingFilter::Identified), 0);

    // The pick's write waits here, which keeps the run reading its pick.
    let held = fixture.import.folder_state_commit().lock("hold for a test").await;
    fixture.start_explicit_lookup(&dir);
    let reading = tokio::time::timeout(HANG_GUARD, async {
        loop {
            let snapshot = next_page(&fixture, &list).await;
            if page_live(&snapshot)[&key].identification
                == Some(crate::IdentificationStatus::ReadingPick { import_asked: false })
            {
                return snapshot;
            }
        }
    })
    .await
    .expect("the row reads as its pick being read");

    let live = &page_live(&reading)[&key];
    assert_eq!(live.row.standing, Some(crate::PendingStanding::Identified));
    assert_eq!(live.identifying(), None, "an Identified row shows no lookup at work");
    assert_eq!(
        live.row.actions,
        vec![
            crate::CandidateAction::Import,
            crate::CandidateAction::CancelIdentification,
            crate::CandidateAction::Skip,
            crate::CandidateAction::RevealFolder
        ]
    );
    assert_eq!(counted(&reading, crate::PendingFilter::Identified), 1);
    assert_eq!(counted(&reading, crate::PendingFilter::InProgress), 0);
    let pane_reads_pick = || async {
        fixture
            .import
            .load_candidate(&key)
            .await
            .unwrap()
            .expect("the pane reads the candidate")
            .live
            .facts
            .identification
            .as_ref()
            .is_some_and(|status| matches!(status, crate::IdentificationStatus::ReadingPick { .. }))
    };
    assert!(pane_reads_pick().await, "the pane shows the pick being read");

    drop(held);
    fixture.finish_reading().await;
    assert!(!pane_reads_pick().await, "once the pick is stored, the pane shows none being read");
}

/// A cancel that arrives once the write of a run's pick has begun leaves the
/// match the write stores, which gets its cover. Nothing imports it, the
/// Import asked before the cancel included.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_cancelled_while_its_pick_is_stored_gets_its_cover_and_no_import() {
    let fixture = Fixture::importing("cancelled-while-stored").await;
    let mut events = fixture.import.every_event();
    let (dir, key, _, write_waits) = fixture
        .asking_while_its_pick_is_read("mb-cancelled", "rg-cancelled", Asked::FromThePane)
        .await;

    fixture.identification().cancel(vec![key.clone()]).await.unwrap();
    fixture.set_import_when_identified(true).await;
    drop(write_waits);
    fixture.finish_reading().await;

    let stored = fixture.stored_for(&dir).await.expect("the candidate's row");
    assert!(stored.identify.is_some(), "the write that had begun stores the match");
    let requests = fixture.provider.requests();
    assert!(requests.iter().any(|request| request.contains("/front")), "{requests:?}");
    assert_eq!(
        fixture.tables().load_pick_cover(&fixture.content_hash(&dir)).await.unwrap(),
        None,
        "the fetch ended"
    );
    assert_no_import(&fixture, &mut events, &key, "the run was cancelled").await;
}

/// An Import asked while the write of a run's pick waits is asked of the cover
/// that the write leaves to fetch, and taking the run off the queue for the ask
/// keeps it asked.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_behind_the_write_of_its_pick_waits_for_the_cover() {
    let fixture = Fixture::importing("asked-behind-the-write").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-behind", "rg-behind", 2);
    fixture.provider.route("/release-group/rg-behind/front", 200, cover_png());
    fixture.provider.hold("/release-group/rg-behind/front");
    fixture.scan(1).await;
    let mut events = fixture.import.every_event();
    let commit = fixture.import.folder_state_commit();

    let held = commit.lock("hold for a test").await;
    fixture.start_explicit_lookup(&dir);
    fixture.commit_waiters_reach(1).await;
    let asking = bae_util::test_spawn::task({
        let (import, key) = (fixture.import.clone(), key.clone());
        async move { import.start_import(&key).await }
    });
    fixture.commit_waiters_reach(2).await;
    drop(held);
    let started = tokio::time::timeout(HANG_GUARD, asking)
        .await
        .expect("the ask returns")
        .expect("the ask does not panic")
        .expect("the import is asked for");
    assert_eq!(started, crate::ImportStart::WhenPickReady);
    fixture.provider.release();

    let (imports, failure) = await_import_ending(&mut events, &key).await;
    assert_eq!(imports.len(), 1, "one import of the candidate: {imports:?}");
    assert_eq!(failure, None, "the import completes");
}

/// A later run admitted while the first run's pick is stored keeps that pick's
/// cover to fetch, which imports nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_replaced_while_its_pick_is_stored_keeps_its_cover_to_fetch() {
    let fixture = Fixture::importing("replaced-while-stored").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.route_disc_id_match(&dir, "mb-replaced", "rg-replaced", 2);
    fixture.provider.route("/release-group/rg-replaced/front", 200, cover_png());
    fixture.provider.hold("/release-group/rg-replaced/front");
    fixture.scan(1).await;
    let commit = fixture.import.folder_state_commit();

    let held = commit.lock("hold for a test").await;
    fixture.start_explicit_lookup(&dir);
    fixture.commit_waiters_reach(1).await;
    // Between the two runs' writes, to read what the first one left.
    let between = bae_util::test_spawn::task({
        let commit = commit.clone();
        async move { commit.lock("look between the two writes").await }
    });
    fixture.commit_waiters_reach(2).await;
    fixture.start_explicit_lookup(&dir);
    fixture.commit_waiters_reach(3).await;
    drop(held);
    let between = between.await.expect("the lock is taken");

    let pick = fixture.tables().load_pick_cover(&fixture.content_hash(&dir)).await.unwrap();
    let pick = pick.expect("the replaced run's pick has its cover to fetch");
    let held = crate::tables::AutomaticImport::Held;
    assert_eq!(pick.automatic_import, held, "which imports nothing");
    drop(between);
    fixture.finish_reading().await;

    let pane = fixture.pane(&dir).await.expect("the candidate reads back");
    let cover = pane.draft().and_then(|draft| draft.cover.clone()).expect("a cover");
    assert!(
        matches!(cover.selection(), crate::CoverSelection::Remote(..)),
        "the pick's cover arrives: {cover:?}"
    );
}

/// A run whose start could not be written leaves its release waiting, and its
/// settle, which finds no signals, ends that wait with the failure, so the
/// release says why and offers Retry.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_whose_start_was_not_written_fails_its_release_s_wait() {
    let fixture = Fixture::new("start-not-written").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.route_disc_id_match(&dir, "mb-1", "rg-1", 2);
    fixture.scan(1).await;
    crate::tables::ImportTables::fail_standing_writes_storing_for_test(
        fixture.temp.path(),
        crate::tables::import_state::StandingColumn::Identification,
        "running",
    )
    .await;

    fixture.start_explicit_lookup(&dir);
    tokio::time::timeout(HANG_GUARD, fixture.identification().commands_taken_for_test())
        .await
        .expect("the queue takes the request");
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue drains");

    let status = fixture.identification_status(&key).await;
    assert!(
        matches!(status, Some(crate::IdentificationStatus::FinalizationFailed { .. })),
        "{status:?}"
    );
}
