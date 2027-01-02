//! Combining and separating while bae identifies: what the person decides ends
//! the identification, no answer of the ended run changes a release
//! afterward, and the releases the decision makes or returns are identified.

use super::*;
use crate::identification::settle::settle_answer;
use crate::identification::tests::*;
use crate::tables::{AnswerPictures, NewImportCandidateVerdict};
use bae_identify::{IdentifyState, TerminalVerdict};
use bae_import_base::candidate_standing::IdentificationRuntime;
use bae_import_base::triage::SelectionOffer;
use bae_import_base::CandidateAction;
use bae_util::test_channels::HANG_GUARD;
use std::path::PathBuf;

/// Where the two releases a test combines are, which decides how bae reads
/// them as one.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Releases picked from anywhere.
    Picked,
    /// Every release below one folder, which is a reading of that folder.
    Folder,
}

impl Way {
    fn folders(self) -> [&'static str; 2] {
        match self {
            Way::Picked => ["One", "Second"],
            Way::Folder => ["Both/One", "Both/Second"],
        }
    }
}

/// The person's decision, about releases a test is identifying.
#[derive(Clone, Copy, Debug)]
enum Decision {
    /// Combine the two releases.
    Combine,
    /// Keep the release they were combined into as separate releases.
    Separate,
}

/// Where the identification stands as the person decides.
#[derive(Clone, Copy, Debug)]
enum Held {
    /// Waiting for a run.
    Queued,
    /// Its run waits on a lookup.
    Lookup,
    /// Its run answered, and the answer waits to be written.
    Write,
}

/// A release's folder at `folder` under the watched folder. Folders given the
/// same `mark` have the same files.
fn release_folder(fixture: &Fixture, folder: &str, mark: &str) -> PathBuf {
    let dir = fixture.disc_id_candidate(folder);
    let playlist = dir.join("playlist.m3u");
    fixture.temp.write(&playlist, mark);
    stamp_fixture_modified_at(&fixture.temp, &playlist);
    dir
}

/// A fixture whose lookups find nothing, with the folders of `way`'s two
/// releases, and automatic identification off, so a test says which runs go.
async fn two_releases(way: Way) -> (Fixture, [PathBuf; 2]) {
    let fixture = Fixture::new("regrouping").await;
    fixture.set_identify_automatically(false).await;
    fixture.provider.route("/discid/", 200, "{}");
    fixture.provider.route("/release?", 200, "{}");
    let dirs = way.folders().map(|folder| release_folder(&fixture, folder, folder));
    (fixture, dirs)
}

fn keys_of(dirs: &[PathBuf; 2]) -> [crate::CandidateKey; 2] {
    dirs.each_ref().map(|dir| crate::CandidateKey::folder(dir))
}

async fn content_hash_of(fixture: &Fixture, key: &crate::CandidateKey) -> String {
    let release = fixture.import.get_release_candidate(key).await.unwrap();
    release.expect("the release is stored").files.content_hash()
}

/// Whether an identification's answer is stored for the files hashed `hash`.
async fn answered(fixture: &Fixture, hash: &str) -> bool {
    fixture.stored().await.get(hash).is_some_and(|row| row.identify.is_some())
}

/// Ask to identify `key`, returning once the queue has taken the request.
async fn identify(fixture: &Fixture, key: &crate::CandidateKey) {
    fixture.identification().rerun_identify(key.clone()).await.unwrap();
    tokio::time::timeout(HANG_GUARD, fixture.identification().commands_taken_for_test())
        .await
        .expect("the queue takes the request");
}

async fn drain(fixture: &Fixture) {
    tokio::time::timeout(HANG_GUARD, fixture.identification().drained_for_test())
        .await
        .expect("the queue drains");
}

/// Wait until `count` callers wait for the commit lock.
pub(super) async fn commit_waiters(fixture: &Fixture, count: usize) {
    tokio::time::timeout(HANG_GUARD, fixture.import.folder_state_commit().waiting_reaches(count))
        .await
        .unwrap_or_else(|_| panic!("{count} callers wait for the commit lock"));
}

/// Make `decision` about the releases at `keys`, or about `combined`, the
/// release they are combined into, and return the releases it made.
async fn decide(
    import: ImportServiceHandle,
    decision: Decision,
    keys: [crate::CandidateKey; 2],
    combined: Option<crate::CandidateKey>,
) -> Result<Vec<crate::CandidateKey>, crate::ImportError> {
    match decision {
        Decision::Combine => Ok(vec![import.combine_candidates(keys.to_vec()).await?]),
        Decision::Separate => {
            import.separate_candidate(&combined.expect("the releases are combined")).await
        }
    }
}

/// No key's identification failed, in any of the writes heard since `changes`
/// began.
fn assert_no_failure(changes: &mut crate::CandidateRuntimeChanges) {
    while let Ok(change) = changes.try_recv() {
        if let crate::CandidateRuntimeChange::Updated { key, runtime } = change {
            assert!(
                !matches!(runtime.identification, Some(IdentificationRuntime::SaveFailed(_))),
                "{key}: {:?}",
                runtime.identification
            );
        }
    }
}

/// A decision made while identification holds a release is offered and done:
/// it ends the identification, the run's answer changes nothing, and
/// automatic identification takes up the releases it made or returned.
async fn a_decision_ends_the_identification(way: Way, decision: Decision, held: Held) {
    let (fixture, dirs) = two_releases(way).await;
    // Runs that hold every place, so the release the test asks for waits.
    let fillers: Vec<PathBuf> = match held {
        Held::Queued => (1..=MAX_IN_FLIGHT)
            .map(|number| {
                let folder = format!("Filler number {}", "I".repeat(number));
                release_folder(&fixture, &folder, &folder)
            })
            .collect(),
        Held::Lookup | Held::Write => Vec::new(),
    };
    fixture.scan(2 + fillers.len()).await;
    let keys = keys_of(&dirs);
    let combined = match decision {
        Decision::Combine => None,
        Decision::Separate => Some(fixture.import.combine_candidates(keys.to_vec()).await.unwrap()),
    };
    // The release identification goes for, which the decision is about.
    let target = combined.clone().unwrap_or_else(|| keys[0].clone());
    let target_hash = content_hash_of(&fixture, &target).await;

    fixture.provider.hold_each(&["/discid/", "/release?"]);
    for filler in &fillers {
        identify(&fixture, &crate::CandidateKey::folder(filler)).await;
    }
    identify(&fixture, &target).await;
    match held {
        Held::Queued => assert_eq!(
            fixture.identification_status(&target).await,
            Some(crate::IdentificationStatus::Queued)
        ),
        Held::Lookup | Held::Write => {
            fixture.await_identification_status(&target, crate::IdentificationStatus::Running).await
        }
    }
    match decision {
        // A selection of both offers Combine; a row's own menu never does.
        Decision::Combine => {
            let keys = keys.clone();
            let selection = fixture
                .db
                .read(move |sql| bae_import_list::selected_reads::selection(&sql, &keys))
                .await
                .unwrap();
            let combine = SelectionOffer::new(CandidateAction::Combine, 2, true);
            assert!(selection.offers.contains(&combine), "{:?}", selection.offers);
        }
        Decision::Separate => {
            let offered = queue_item(&fixture, &target).await.1.row.actions;
            assert!(offered.contains(&CandidateAction::Separate), "{offered:?}");
        }
    }

    let mut changes = fixture.import.every_runtime_change_for_test();
    fixture.set_identify_automatically(true).await;
    let commit = match held {
        Held::Write => {
            Some(fixture.import.folder_state_commit().lock("hold the run's write").await)
        }
        Held::Queued | Held::Lookup => None,
    };
    let deciding = bae_util::test_spawn::task(decide(
        fixture.import.clone(),
        decision,
        keys.clone(),
        combined,
    ));
    if let Some(commit) = commit {
        commit_waiters(&fixture, 1).await;
        fixture.provider.release();
        commit_waiters(&fixture, 2).await;
        drop(commit);
    }
    let made = tokio::time::timeout(HANG_GUARD, deciding)
        .await
        .expect("the decision returns")
        .expect("the decision does not panic")
        .expect("bae makes the decision while it identifies");
    if let Held::Lookup = held {
        fixture.identification().commands_taken_for_test().await;
        assert!(!fixture.import.is_identifying(&target), "the ended run stops");
    }
    fixture.provider.release();
    drain(&fixture).await;

    assert!(!answered(&fixture, &target_hash).await, "the ended run's answer changes nothing");
    assert_no_failure(&mut changes);
    for key in &made {
        let hash = content_hash_of(&fixture, key).await;
        assert!(answered(&fixture, &hash).await, "{key} is identified");
        assert_eq!(fixture.identification_status(key).await, None, "{key}");
    }
}

macro_rules! a_decision_ends_the_identification {
    ($($test:ident: $way:ident, $decision:ident, $held:ident;)*) => {$(
        #[tokio::test(flavor = "multi_thread")]
        async fn $test() {
            a_decision_ends_the_identification(Way::$way, Decision::$decision, Held::$held).await;
        }
    )*};
}

a_decision_ends_the_identification! {
    combining_picked_releases_ends_a_queued_identification: Picked, Combine, Queued;
    combining_picked_releases_ends_a_held_lookup: Picked, Combine, Lookup;
    combining_picked_releases_refuses_an_answer_before_its_write: Picked, Combine, Write;
    combining_a_folder_ends_a_queued_identification: Folder, Combine, Queued;
    combining_a_folder_ends_a_held_lookup: Folder, Combine, Lookup;
    combining_a_folder_refuses_an_answer_before_its_write: Folder, Combine, Write;
    separating_picked_releases_ends_a_queued_identification: Picked, Separate, Queued;
    separating_picked_releases_ends_a_held_lookup: Picked, Separate, Lookup;
    separating_picked_releases_refuses_an_answer_before_its_write: Picked, Separate, Write;
    separating_a_folder_ends_a_queued_identification: Folder, Separate, Queued;
    separating_a_folder_ends_a_held_lookup: Folder, Separate, Lookup;
    separating_a_folder_refuses_an_answer_before_its_write: Folder, Separate, Write;
}

/// An answer that a run reached: nothing found.
fn found_nothing() -> IdentifyState {
    TerminalVerdict::NotFoundAnywhere { ledger: None }.standing_for_tests()
}

/// A settle that starts after the decision ended its run stores nothing,
/// fails nothing and logs no error.
fn an_ended_runs_settle_fails_nothing(way: Way, decision: Decision) {
    let runtime =
        tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("the test runtime");
    let (fixture, candidate, run, target, target_hash) = runtime.block_on(async {
        let (fixture, dirs) = two_releases(way).await;
        fixture.scan(2).await;
        let keys = keys_of(&dirs);
        let combined = match decision {
            Decision::Combine => None,
            Decision::Separate => {
                Some(fixture.import.combine_candidates(keys.to_vec()).await.unwrap())
            }
        };
        let target = combined.clone().unwrap_or_else(|| keys[0].clone());
        let target_hash = content_hash_of(&fixture, &target).await;
        let candidate = fixture.import.get_release_candidate(&target).await.unwrap().unwrap();
        let run = fixture.import.new_identification_run();
        fixture.import.hold_answer_for_test(&target, run, &found_nothing()).await;
        decide(fixture.import.clone(), decision, keys, combined).await.unwrap();
        (fixture, candidate, run, target, target_hash)
    });
    let logged = bae_util::test_logs::capture_logs_at(tracing::Level::ERROR, || {
        runtime.block_on(settle_answer(
            &fixture.context(),
            &candidate,
            run,
            concluded(found_nothing()),
            &CancellationToken::new(),
        ));
    });
    assert_eq!(logged, "");
    runtime.block_on(async {
        assert_eq!(fixture.identification_status(&target).await, None);
        assert!(!answered(&fixture, &target_hash).await);
    });
}

#[test]
fn the_settle_of_a_run_ended_by_combining_picked_releases_fails_nothing() {
    an_ended_runs_settle_fails_nothing(Way::Picked, Decision::Combine);
}

#[test]
fn the_settle_of_a_run_ended_by_combining_a_folder_fails_nothing() {
    an_ended_runs_settle_fails_nothing(Way::Folder, Decision::Combine);
}

#[test]
fn the_settle_of_a_run_ended_by_separating_picked_releases_fails_nothing() {
    an_ended_runs_settle_fails_nothing(Way::Picked, Decision::Separate);
}

#[test]
fn the_settle_of_a_run_ended_by_separating_a_folder_fails_nothing() {
    an_ended_runs_settle_fails_nothing(Way::Folder, Decision::Separate);
}

/// Store the answer `run` reached for `candidate`, and say what the write did.
async fn write_answer(
    fixture: &Fixture,
    candidate: &crate::FolderCandidate,
    run: IdentifyRunId,
) -> crate::VerdictWrite {
    let row = NewImportCandidateVerdict {
        content_hash: candidate.files.content_hash(),
        file_edit_revision: candidate.file_edit_revision,
        candidate_key: candidate.key(),
        verdict: TerminalVerdict::NotFoundAnywhere { ledger: None },
        signals: settled_signals(),
        pick: None,
        releases: Vec::new(),
        pictures: AnswerPictures::Read,
    };
    fixture.import.save_candidate_verdict_if_current(&candidate.key(), run, &row).await.unwrap()
}

/// The answer of a run that a combine ended is refused when the release it
/// read is back as it was, its files the same.
async fn an_ended_runs_answer_is_refused_once_its_release_is_back(way: Way) {
    let (fixture, dirs) = two_releases(way).await;
    fixture.scan(2).await;
    let keys = keys_of(&dirs);
    let candidate = fixture.import.get_release_candidate(&keys[0]).await.unwrap().unwrap();
    let run = fixture.import.new_identification_run();
    fixture.import.hold_answer_for_test(&keys[0], run, &found_nothing()).await;

    let combined = fixture.import.combine_candidates(keys.to_vec()).await.unwrap();
    fixture.import.separate_candidate(&combined).await.unwrap();

    assert!(matches!(write_answer(&fixture, &candidate, run).await, crate::VerdictWrite::Refused));
    assert!(!answered(&fixture, &candidate.files.content_hash()).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_is_refused_after_picked_releases_were_combined_and_separated() {
    an_ended_runs_answer_is_refused_once_its_release_is_back(Way::Picked).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_is_refused_after_a_folder_was_combined_and_separated() {
    an_ended_runs_answer_is_refused_once_its_release_is_back(Way::Folder).await;
}

/// A folder's grouping keeps its key when it is separated and combined again,
/// and the answer of a run the separation ended is refused all the same.
#[tokio::test(flavor = "multi_thread")]
async fn an_answer_is_refused_after_a_folder_was_separated_and_combined_again() {
    let (fixture, dirs) = two_releases(Way::Folder).await;
    fixture.scan(2).await;
    let keys = keys_of(&dirs);
    let combined = fixture.import.combine_candidates(keys.to_vec()).await.unwrap();
    let candidate = fixture.import.get_release_candidate(&combined).await.unwrap().unwrap();
    let run = fixture.import.new_identification_run();
    fixture.import.hold_answer_for_test(&combined, run, &found_nothing()).await;

    fixture.import.separate_candidate(&combined).await.unwrap();
    assert_eq!(fixture.import.combine_candidates(keys.to_vec()).await.unwrap(), combined);

    assert!(matches!(write_answer(&fixture, &candidate, run).await, crate::VerdictWrite::Refused));
    assert!(!answered(&fixture, &candidate.files.content_hash()).await);
}

/// When the ended run's answer comes to bae's queue.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// Its write waits, and runs after the decision's.
    AtItsWrite,
    /// The queue settles it before it hears that the decision was made. A
    /// folder's reading alone can be held there: a picked combine or
    /// separation stops the run before it announces the decision.
    BeforeTheDecisionIsAnnounced,
}

/// Another listed folder has the same files as the release being identified,
/// so one run answers both. Combining the release the run is of, and also
/// separating it again, leaves the other copy and the returned release
/// identified.
async fn releases_that_share_an_ended_runs_files_are_identified(
    way: Way,
    answer: Answer,
    separate_again: bool,
) {
    let (fixture, dirs) = two_releases(way).await;
    let copy = release_folder(&fixture, "Elsewhere/Copy of it", way.folders()[0]);
    fixture.scan(3).await;
    let keys = keys_of(&dirs);
    let copy_key = crate::CandidateKey::folder(&copy);
    assert_eq!(fixture.content_hash(&copy), fixture.content_hash(&dirs[0]));

    fixture.provider.hold_each(&["/discid/", "/release?"]);
    identify(&fixture, &copy_key).await;
    // Asked for last, so the job's run is of this release.
    identify(&fixture, &keys[0]).await;
    fixture.await_identification_status(&keys[0], crate::IdentificationStatus::Running).await;
    assert_eq!(
        fixture.identification_status(&copy_key).await,
        Some(crate::IdentificationStatus::Queued)
    );

    fixture.set_identify_automatically(true).await;
    let bus = fixture.import.event_bus();
    let commit = match answer {
        Answer::AtItsWrite => {
            Some(fixture.import.folder_state_commit().lock("hold the run's write").await)
        }
        Answer::BeforeTheDecisionIsAnnounced => {
            bus.hold_send_where(|event| {
                matches!(event, ImportEvent::Scan(ScanEvent::CandidateRemoved { .. }))
            });
            None
        }
    };
    let deciding = bae_util::test_spawn::task(decide(
        fixture.import.clone(),
        Decision::Combine,
        keys.clone(),
        None,
    ));
    match commit {
        Some(commit) => {
            commit_waiters(&fixture, 1).await;
            fixture.provider.release();
            commit_waiters(&fixture, 2).await;
            drop(commit);
        }
        None => {
            tokio::time::timeout(HANG_GUARD, bus.send_held()).await.expect("the send is held");
            fixture.provider.release();
            // The other copy's own run reaches its write, which waits for
            // the decision's.
            commit_waiters(&fixture, 1).await;
            bus.release_send();
        }
    }
    let combined = tokio::time::timeout(HANG_GUARD, deciding)
        .await
        .expect("the combine returns")
        .expect("the combine does not panic")
        .expect("bae combines while it identifies")
        .remove(0);
    if separate_again {
        fixture.import.separate_candidate(&combined).await.unwrap();
    }
    drain(&fixture).await;

    let mut identified = vec![copy_key];
    if separate_again {
        identified.push(keys[0].clone());
    }
    for key in identified {
        let hash = content_hash_of(&fixture, &key).await;
        assert!(answered(&fixture, &hash).await, "{key} is identified");
        assert_eq!(fixture.identification_status(&key).await, None, "{key}");
    }
}

macro_rules! releases_that_share_an_ended_runs_files_are_identified {
    ($($test:ident: $way:ident, $answer:ident, $separate_again:literal;)*) => {$(
        #[tokio::test(flavor = "multi_thread")]
        async fn $test() {
            releases_that_share_an_ended_runs_files_are_identified(
                Way::$way,
                Answer::$answer,
                $separate_again,
            )
            .await;
        }
    )*};
}

releases_that_share_an_ended_runs_files_are_identified! {
    a_copy_is_identified_after_its_double_is_combined_picked: Picked, AtItsWrite, false;
    a_copy_is_identified_after_its_double_is_combined_and_separated_picked:
        Picked, AtItsWrite, true;
    a_copy_is_identified_after_its_double_is_combined_folder: Folder, AtItsWrite, false;
    a_copy_is_identified_after_its_double_is_combined_and_separated_folder:
        Folder, AtItsWrite, true;
    a_copy_is_identified_when_the_queue_settles_before_it_hears_of_a_combine:
        Folder, BeforeTheDecisionIsAnnounced, false;
    a_copy_is_identified_when_the_queue_settles_before_it_hears_of_a_separation:
        Folder, BeforeTheDecisionIsAnnounced, true;
}

/// The release combined while its answer is held has no answer of the run the
/// combine ended: separated again, a new run identifies it.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_combined_and_separated_again_has_no_answer_until_a_new_run() {
    let (fixture, dirs) = two_releases(Way::Picked).await;
    fixture.scan(2).await;
    let keys = keys_of(&dirs);
    let hash = fixture.content_hash(&dirs[0]);
    fixture.provider.hold_each(&["/discid/", "/release?"]);
    identify(&fixture, &keys[0]).await;
    fixture.await_identification_status(&keys[0], crate::IdentificationStatus::Running).await;

    let commit = fixture.import.folder_state_commit().lock("hold the run's write").await;
    let deciding = bae_util::test_spawn::task(decide(
        fixture.import.clone(),
        Decision::Combine,
        keys.clone(),
        None,
    ));
    commit_waiters(&fixture, 1).await;
    fixture.provider.release();
    commit_waiters(&fixture, 2).await;
    drop(commit);
    let combined = tokio::time::timeout(HANG_GUARD, deciding)
        .await
        .expect("the combine returns")
        .expect("the combine does not panic")
        .expect("bae combines while it identifies")
        .remove(0);
    drain(&fixture).await;
    assert!(!answered(&fixture, &hash).await);

    fixture.set_identify_automatically(true).await;
    fixture.import.separate_candidate(&combined).await.unwrap();
    drain(&fixture).await;
    assert!(answered(&fixture, &hash).await);
}

/// The person's Cancel or Identify again while a run's answer waits to be
/// written ends no release, and bae stores the match the run reached.
async fn a_settling_answer_is_stored(cancel: bool) {
    let fixture = Fixture::new("settling-answer-stored").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.provider.route("/discid/", 200, "{}");
    fixture.provider.hold("/discid/");
    fixture.scan(1).await;
    identify(&fixture, &key).await;
    fixture.await_identification_status(&key, crate::IdentificationStatus::Running).await;

    let lock = fixture.import.folder_state_commit();
    let commit = lock.lock("hold the run's write").await;
    fixture.provider.release();
    commit_waiters(&fixture, 1).await;
    // Behind the held write, and ahead of any later run's.
    let between = bae_util::test_spawn::task({
        let lock = lock.clone();
        async move { lock.lock("look between the two writes").await }
    });
    commit_waiters(&fixture, 2).await;
    if cancel {
        fixture.identification().cancel(vec![key.clone()]).await.unwrap();
    } else {
        identify(&fixture, &key).await;
    }
    drop(commit);
    let between = between.await.expect("the lock is taken");
    assert!(answered(&fixture, &fixture.content_hash(&dir)).await);
    drop(between);
    drain(&fixture).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_during_a_settle_still_stores_the_match() {
    a_settling_answer_is_stored(true).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn identify_again_during_a_settle_still_stores_the_match() {
    a_settling_answer_is_stored(false).await;
}

/// The decision an import is claimed ahead of.
#[derive(Clone, Copy, Debug)]
enum Refused {
    Combine,
    Separate,
    /// A group header's "Combine as one release", which names the folder.
    CombineFolder,
}

/// An import claimed after the decision was offered and before its write
/// refuses it, and nothing changes.
async fn an_import_in_progress_refuses(way: Way, decision: Refused) {
    let (fixture, dirs) = two_releases(way).await;
    fixture.scan(2).await;
    let keys = keys_of(&dirs);
    let combined = match decision {
        Refused::Separate => Some(fixture.import.combine_candidates(keys.to_vec()).await.unwrap()),
        Refused::Combine | Refused::CombineFolder => None,
    };
    let claimed = combined.clone().unwrap_or_else(|| keys[1].clone());
    let listed = fixture.import.load_list(crate::ImportListRequest::of(Default::default())).await;
    let listed = listed.unwrap();

    let commit = fixture.import.folder_state_commit().lock("claim ahead of the write").await;
    let deciding = bae_util::test_spawn::task({
        let import = fixture.import.clone();
        let root = fixture.root.clone();
        let (keys, combined) = (keys.clone(), combined.clone());
        async move {
            match decision {
                Refused::Combine => {
                    decide(import, Decision::Combine, keys, combined).await.map(|_| ())
                }
                Refused::Separate => {
                    decide(import, Decision::Separate, keys, combined).await.map(|_| ())
                }
                Refused::CombineFolder => import
                    .combine_folder(crate::FolderReleaseDecisionKey {
                        watched_folder_path: root,
                        relative_folder: crate::RelativeFolder::test("Both"),
                    })
                    .await
                    .map(|_| ()),
            }
        }
    });
    commit_waiters(&fixture, 1).await;
    fixture.tables().claim_candidate_import(&claimed, "import-1", None).await.unwrap();
    drop(commit);

    let refused = tokio::time::timeout(HANG_GUARD, deciding)
        .await
        .expect("the decision returns")
        .expect("the decision does not panic");
    assert!(matches!(refused, Err(crate::ImportError::CandidateImportInProgress)), "{refused:?}");
    fixture.tables().move_candidate_import(&claimed, "import-1", None).await.unwrap();
    assert_eq!(
        fixture.import.load_list(crate::ImportListRequest::of(Default::default())).await.unwrap(),
        listed
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_claimed_before_the_write_refuses_combining_picked_releases() {
    an_import_in_progress_refuses(Way::Picked, Refused::Combine).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_claimed_before_the_write_refuses_combining_a_folder() {
    an_import_in_progress_refuses(Way::Folder, Refused::Combine).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_claimed_before_the_write_refuses_separating_picked_releases() {
    an_import_in_progress_refuses(Way::Picked, Refused::Separate).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_claimed_before_the_write_refuses_separating_a_folder() {
    an_import_in_progress_refuses(Way::Folder, Refused::Separate).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_refuses_the_group_headers_combine() {
    an_import_in_progress_refuses(Way::Folder, Refused::CombineFolder).await;
}

/// A picked combined release that takes in a release from below a folder is
/// one that reading the folder as one release replaces, wherever it is listed,
/// so an import of it refuses the reading.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_of_a_combination_taking_from_a_folder_refuses_reading_it_as_one() {
    let (fixture, dirs) = two_releases(Way::Folder).await;
    let elsewhere = release_folder(&fixture, "Elsewhere/Third", "third");
    fixture.scan(3).await;
    let keys = vec![crate::CandidateKey::folder(&dirs[0]), crate::CandidateKey::folder(&elsewhere)];
    let combined = fixture.import.combine_candidates(keys).await.unwrap();
    fixture.tables().claim_candidate_import(&combined, "import-1", None).await.unwrap();

    let refused = fixture
        .import
        .combine_folder(crate::FolderReleaseDecisionKey {
            watched_folder_path: fixture.root.clone(),
            relative_folder: crate::RelativeFolder::test("Both"),
        })
        .await;

    assert!(matches!(refused, Err(crate::ImportError::CandidateImportInProgress)), "{refused:?}");
    fixture.tables().move_candidate_import(&combined, "import-1", None).await.unwrap();
}

/// A combine made after the run's answer is stored, and before the queue takes
/// the settle's result, ends no run: the queue keeps the settle, and the other
/// releases with the same files are not identified again over the stored answer.
#[tokio::test(flavor = "multi_thread")]
async fn a_combine_after_the_answer_is_stored_leaves_the_settle() {
    let (fixture, dirs) = two_releases(Way::Picked).await;
    let copy = release_folder(&fixture, "Elsewhere/Copy of it", Way::Picked.folders()[0]);
    fixture.scan(3).await;
    let keys = keys_of(&dirs);
    let context = fixture.context();
    let copy = crate::CandidateKey::folder(&copy);
    fixture.import.ask_identification(&copy).await.unwrap();
    let candidate = fixture.import.answerable_candidate(&keys[0]).await.unwrap();
    let candidate = candidate.expect("the release can be answered");

    let (run, state) = (fixture.import.new_identification_run(), found_nothing());
    fixture.import.hold_answer_for_test(&keys[0], run, &state).await;
    let abandon = CancellationToken::new();
    let mut queue = Queue {
        runs: vec![Run {
            candidate: candidate.clone(),
            files: CandidateFiles::of(&candidate),
            admission: Admission::Requested,
            run,
            work: context.catalogs.new_work(),
            state: RunState::Settling { abandon: abandon.clone() },
        }],
        ..Queue::default()
    };
    let settled = settle_answer(&context, &candidate, run, concluded(state), &abandon).await;
    assert!(matches!(settled, Settled::Stored { .. }), "{settled:?}");
    fixture.import.combine_candidates(keys.to_vec()).await.unwrap();

    follow_rows(&context, &mut queue).await;

    assert!(!abandon.is_cancelled(), "the settle goes on");
    assert!(matches!(queue.runs[0].state, RunState::Settling { .. }));
    assert_eq!(fixture.identification_status(&copy).await, None, "the answer covers the copy");
}
