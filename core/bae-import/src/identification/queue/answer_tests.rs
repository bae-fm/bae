//! What a run's answer stores: the signals its run read, whether or not an
//! earlier write of the run's progress succeeded, and nothing where a person's
//! decision ended the run before its settle, at its folder or at another with
//! the same files.

use super::regrouping_tests::commit_waiters;
use super::*;
use crate::identification::settle::settle_answer;
use crate::identification::tests::*;
use bae_catalogs::test_releases::mb_release_json;
use bae_identify::signals::{BarcodeSignal, DiscIdSignal};
use bae_util::test_channels::HANG_GUARD;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A folder with a rip log and a picture, whose Disc ID names one release,
/// with automatic identification off.
async fn pictured_disc(fixture: &Fixture) -> PathBuf {
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.temp.write(dir.join("cover.jpg"), crate::test_fixtures::image_named("Album"));
    fixture.route_disc_id_match(&dir, "mb-answer", "rg-answer", 2);
    fixture.provider.route("/release?", 200, "{}");
    fixture.scan(1).await;
    dir
}

async fn drain(fixture: &Fixture) {
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue drains");
}

/// Identify `dir` as a person does, and wait for the queue to be done.
async fn identify(fixture: &Fixture, dir: &Path) {
    fixture.start_explicit_lookup(dir).await;
    drain(fixture).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_stores_its_signals_when_their_publish_failed() {
    let fixture = Fixture::new("publish-failed").await;
    let dir = pictured_disc(&fixture).await;
    crate::tables::ImportTables::fail_settled_run_signal_writes_for_test(fixture.temp.path()).await;

    identify(&fixture, &dir).await;

    let key = crate::CandidateKey::folder(&dir);
    assert_eq!(fixture.identification_status(&key).await, None, "no failure");
    let row = fixture.stored_for(&dir).await.expect("the candidate's row");
    assert!(row.identify.is_some(), "the answer is stored");
    let signals = row.signals.expect("the answer's signals are stored");
    assert!(matches!(signals.disc_id, DiscIdSignal::Computed { .. }), "{:?}", signals.disc_id);
    let reports = fixture.bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_stores_its_signals_when_their_publish_failed() {
    let fixture = Fixture::new("check-publish-failed").await;
    let dir = pictured_disc(&fixture).await;
    // With no reader registered, the check of the answer waits.
    identify(&fixture, &dir).await;
    let hash = fixture.content_hash(&dir);
    assert!(fixture.tables().load_picture_check(&hash).await.unwrap().is_some());
    crate::tables::ImportTables::fail_settled_run_signal_writes_for_test(fixture.temp.path()).await;

    fixture
        .import
        .register_artwork_analyzer(Arc::new(BarcodeAnalyzer { barcode: PAIRED_BARCODE.into() }));
    drain(&fixture).await;

    let key = crate::CandidateKey::folder(&dir);
    assert_eq!(fixture.identification_status(&key).await, None, "no failure");
    assert!(
        fixture.tables().load_picture_check(&hash).await.unwrap().is_none(),
        "the check's answer is stored"
    );
    let row = fixture.stored_for(&dir).await.expect("the candidate's row");
    let signals = row.signals.expect("the check's signals are stored");
    let BarcodeSignal::Settled { codes } = &signals.barcode else {
        panic!("the check read the picture: {:?}", signals.barcode);
    };
    assert_eq!(codes.len(), 1);
    let reports = fixture.bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
}

/// A run of `dir` that answered, with its answer held: no queue hears it, so
/// nothing has settled it.
async fn held_answer(fixture: &Fixture, dir: &Path) -> (FolderCandidate, IdentifyRunId, RunAnswer) {
    let key = crate::CandidateKey::folder(dir);
    let candidate = fixture.import.answerable_candidate(&key).await.unwrap().expect("answerable");
    let start = candidate_run_start(&fixture.context(), &candidate).await.unwrap();
    let mut events = fixture.import.every_event();
    let run = fixture.import.new_identification_run();
    fixture.import.ask_identification(&key).await.unwrap();
    let taken = fixture.import.take_next_identification(run, vec![key.clone()]).await.unwrap();
    assert_eq!(taken.expect("the candidate waits").taken().candidate.key(), key);
    let source = ExtractionSource::Candidate { candidate: candidate.clone() };
    let started = fixture
        .import
        .start_identification(
            run,
            key,
            source,
            CallClass::AWAITED,
            start.choices,
            start.title_search,
        )
        .await
        .unwrap();
    assert!(started);
    let answer = tokio::time::timeout(HANG_GUARD, async {
        loop {
            match events.recv().await.expect("the import event bus stays open") {
                ImportEvent::IdentifyStateChanged {
                    run: answered,
                    report: RunReport::Answered(answer),
                    ..
                } if answered == run => return answer,
                _ => continue,
            }
        }
    })
    .await
    .expect("the run answers");
    (candidate, run, answer)
}

/// The release the held answers pick.
const ANSWERED: &str = "mb-held";

/// The release the person picks instead.
const CHOSEN: &str = "mb-chosen";

/// What the person decides while the answer is held.
#[derive(Clone, Copy, Debug)]
enum Decision {
    Pick,
    FileTags,
    ClearDraft,
    LinkAlbum,
    SkipAndUnskip,
}

async fn decide(fixture: &Fixture, decision: Decision, key: crate::CandidateKey) {
    let import = &fixture.import;
    match decision {
        Decision::Pick => {
            let record = bae_catalogs::records::LookupRef::new(
                bae_catalogs::catalog::LookupCatalog::MusicBrainz,
                CHOSEN,
            );
            let link = bae_identify::PressingLink { record, partners: Vec::new() };
            let steps = crate::CatalogApplySteps::unread();
            import.select_candidate_release(key, link, steps).await.unwrap();
        }
        Decision::FileTags => {
            import.select_candidate_file_tags(key).await.unwrap();
        }
        Decision::ClearDraft => {
            import.clear_candidate_metadata(key).await.unwrap();
        }
        Decision::LinkAlbum => {
            import.link_candidate_shared_album(key).await.unwrap();
        }
        Decision::SkipAndUnskip => {
            import.set_candidate_skipped(key.clone(), true).await.unwrap();
            import.set_candidate_skipped(key, false).await.unwrap();
        }
    }
}

/// A decision made before the held answer's settle stands: the settle stores
/// nothing, records no failure and logs no error.
fn a_decision_beats_the_held_answer(decision: Decision) {
    let runtime =
        tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("the test runtime");
    let (fixture, dir, candidate, run, answer, decided) = runtime.block_on(async {
        let fixture = Fixture::new("held-answer").await;
        fixture.set_identify_automatically(false).await;
        let dir = fixture.disc_id_candidate("Album");
        match decision {
            // Only a lookup that offers several pressings has an album to link.
            Decision::LinkAlbum => route_two_pressings(&fixture, fixture.probed_total_ms(&dir)),
            _ => {
                fixture.route_disc_id_match(&dir, ANSWERED, "rg-held", 2);
                let lengths = [fixture.probed_total_ms(&dir), 0];
                fixture.provider.route(
                    &format!("/release/{CHOSEN}?"),
                    200,
                    mb_release_json(CHOSEN, "rg-chosen", &lengths),
                );
            }
        }
        fixture.scan(1).await;
        if let Decision::LinkAlbum = decision {
            let (candidate, run, answer) = held_answer(&fixture, &dir).await;
            let token = CancellationToken::new();
            settle_answer(&fixture.context(), &candidate, run, answer, &token).await;
        }
        let (candidate, run, answer) = held_answer(&fixture, &dir).await;
        decide(&fixture, decision, candidate.key()).await;
        let decided = fixture.stored_for(&dir).await;
        (fixture, dir, candidate, run, answer, decided)
    });

    let mut settled = None;
    let logged = bae_util::test_logs::capture_logs_at(tracing::Level::ERROR, || {
        settled = Some(runtime.block_on(settle_answer(
            &fixture.context(),
            &candidate,
            run,
            answer,
            &CancellationToken::new(),
        )));
    });

    assert!(matches!(settled, Some(Settled::RunEnded)), "{settled:?}");
    assert_eq!(logged, "");
    runtime.block_on(async {
        assert_eq!(fixture.identification_status(&candidate.key()).await, None);
        assert_eq!(fixture.stored_for(&dir).await, decided);
    });
}

#[test]
fn a_pick_beats_the_held_answer() {
    a_decision_beats_the_held_answer(Decision::Pick);
}

#[test]
fn file_tags_beat_the_held_answer() {
    a_decision_beats_the_held_answer(Decision::FileTags);
}

#[test]
fn a_cleared_draft_beats_the_held_answer() {
    a_decision_beats_the_held_answer(Decision::ClearDraft);
}

#[test]
fn a_linked_album_beats_the_held_answer() {
    a_decision_beats_the_held_answer(Decision::LinkAlbum);
}

#[test]
fn a_skip_undone_beats_the_held_answer() {
    a_decision_beats_the_held_answer(Decision::SkipAndUnskip);
}

/// Which of two folders with the same files a person picks a release for. The
/// run that answers for both is of the one asked for last.
#[derive(Clone, Copy, Debug)]
enum PickedCopy {
    Run,
    Other,
}

/// Where the run of the two folders stands when the person picks.
#[derive(Clone, Copy, Debug)]
enum PickedWhile {
    LookingUp,
    Writing,
}

/// A pick for one of two folders with the same files stands: the run that
/// answers for both stores nothing over it, and the other folder starts no run
/// that asks a source.
async fn a_pick_for_a_copy_stands(picked: PickedCopy, at: PickedWhile) {
    let fixture = Fixture::new("copy-pick").await;
    fixture.set_identify_automatically(false).await;
    let other = fixture.disc_id_candidate("Album");
    let run_of = fixture.disc_id_candidate("Album copy");
    fixture.route_disc_id_match(&other, ANSWERED, "rg-held", 2);
    let lengths = [fixture.probed_total_ms(&other), 0];
    fixture.provider.route(
        &format!("/release/{CHOSEN}?"),
        200,
        mb_release_json(CHOSEN, "rg-chosen", &lengths),
    );
    fixture.scan(2).await;
    assert_eq!(fixture.content_hash(&other), fixture.content_hash(&run_of));
    let keys = [&other, &run_of].map(|dir| crate::CandidateKey::folder(dir));

    fixture.provider.hold_each(&["/discid/"]);
    // The second request cancels the first folder's run, so each of the two
    // runs has asked by the time the person picks.
    for (asked, (dir, key)) in [&other, &run_of].into_iter().zip(&keys).enumerate() {
        fixture.start_explicit_lookup(dir).await;
        fixture.await_identification_status(key, crate::IdentificationStatus::Running).await;
        fixture.provider.wait_for_request("/discid/", asked + 1).await;
    }
    let commit = match at {
        PickedWhile::LookingUp => None,
        PickedWhile::Writing => {
            Some(fixture.import.folder_state_commit().lock("hold the run's write").await)
        }
    };
    let import = fixture.import.clone();
    let key = match picked {
        PickedCopy::Run => keys[1].clone(),
        PickedCopy::Other => keys[0].clone(),
    };
    let deciding = bae_util::test_spawn::task(async move {
        let record = bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            CHOSEN,
        );
        let link = bae_identify::PressingLink { record, partners: Vec::new() };
        import.select_candidate_release(key, link, crate::CatalogApplySteps::unread()).await
    });
    if let Some(commit) = commit {
        commit_waiters(&fixture, 1).await;
        fixture.provider.release();
        commit_waiters(&fixture, 2).await;
        drop(commit);
    }
    tokio::time::timeout(HANG_GUARD, deciding)
        .await
        .expect("the pick returns")
        .expect("the pick does not panic")
        .expect("bae stores the pick");
    fixture.provider.release();
    drain(&fixture).await;

    let row = fixture.stored_for(&other).await.expect("the folders' row");
    let Some(crate::ReleaseLink::Pressing(link)) = &row.release_link else {
        panic!("the folders are linked to the release picked: {:?}", row.release_link);
    };
    assert_eq!(link.record.key(), CHOSEN);
    for key in &keys {
        assert_eq!(fixture.identification_status(key).await, None, "{key}");
    }
    assert_eq!(fixture.provider.count_containing("/discid/"), 2);
}

macro_rules! a_pick_for_a_copy_stands {
    ($($test:ident: $picked:ident, $at:ident;)*) => {$(
        #[tokio::test(flavor = "multi_thread")]
        async fn $test() {
            a_pick_for_a_copy_stands(PickedCopy::$picked, PickedWhile::$at).await;
        }
    )*};
}

a_pick_for_a_copy_stands! {
    a_pick_for_the_folder_of_the_run_stands_during_its_lookup: Run, LookingUp;
    a_pick_for_the_folder_of_the_run_stands_during_its_write: Run, Writing;
    a_pick_for_a_copy_of_the_run_s_folder_stands_during_its_lookup: Other, LookingUp;
    a_pick_for_a_copy_of_the_run_s_folder_stands_during_its_write: Other, Writing;
}

/// A queue whose one run is `run`, its answer held before its settle, with the
/// token that gives that settle up.
fn settling(
    context: &Context,
    candidate: &FolderCandidate,
    run: IdentifyRunId,
) -> (Queue, CancellationToken) {
    let abandon = CancellationToken::new();
    let mut queue = Queue::default();
    queue.runs.push(Run {
        candidate: candidate.clone(),
        files: CandidateFiles::of(candidate),
        admission: Admission::Requested,
        run,
        work: context.catalogs.new_work(),
        state: RunState::Settling { abandon: abandon.clone() },
    });
    (queue, abandon)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_before_the_write_stores_nothing_and_fails_nothing() {
    let fixture = Fixture::new("cancel-held-answer").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.route_disc_id_match(&dir, ANSWERED, "rg-held", 2);
    fixture.scan(1).await;
    let context = fixture.context();
    let (candidate, run, answer) = held_answer(&fixture, &dir).await;
    let before = fixture.stored_for(&dir).await;
    let (mut queue, abandon) = settling(&context, &candidate, run);

    let asked = vec![candidate.key()];
    let cancelled = fixture.import.cancel_identifications(asked.clone()).await.unwrap();
    end_cancelled(&context, &mut queue, &asked, &cancelled).await;
    let settled = settle_answer(&context, &candidate, run, answer, &abandon).await;

    assert!(matches!(settled, Settled::NoWrite(NoWrite::Abandoned)), "{settled:?}");
    assert_eq!(fixture.identification_status(&candidate.key()).await, None);
    assert_eq!(fixture.stored_for(&dir).await, before);
}

#[tokio::test(flavor = "multi_thread")]
async fn identifying_again_before_the_write_stores_the_match_and_its_cover_to_fetch() {
    let fixture = Fixture::new("again-held-answer").await;
    fixture.set_identify_automatically(false).await;
    let dir = fixture.disc_id_candidate("Album");
    fixture.route_disc_id_match(&dir, ANSWERED, "rg-held", 2);
    fixture.scan(1).await;
    let context = fixture.context();
    let (candidate, run, answer) = held_answer(&fixture, &dir).await;
    let (mut queue, abandon) = settling(&context, &candidate, run);

    fixture.import.ask_identification(&candidate.key()).await.unwrap();
    follow_rows(&context, &mut queue).await;
    assert!(queue.runs.is_empty(), "the later run decides the candidate's identification");
    let settled = settle_answer(&context, &candidate, run, answer, &abandon).await;

    assert!(matches!(settled, Settled::Stored { cover_to_fetch: true, .. }), "{settled:?}");
    let row = fixture.stored_for(&dir).await.expect("the candidate's row");
    assert!(
        matches!(row.release_link, Some(crate::ReleaseLink::Pressing(_))),
        "{:?}",
        row.release_link
    );
    let hash = fixture.content_hash(&dir);
    let pick = fixture.tables().load_pick_cover(&hash).await.unwrap().expect("a cover to fetch");
    assert!(!pick.automatic_import, "the later run holds the import");
}
