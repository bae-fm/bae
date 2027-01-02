//! The identification queue as its rows keep it: what goes on it, the order it
//! is taken in, and what each ending does to the candidates with the same files.

use super::*;
use crate::import_state::run_rows::support::{barcode_half_answered, change, library, report};
use crate::tests::candidate;
use bae_import_base::folder_scanner::ScanItem;
use bae_import_base::watched_path::host_root;

/// The release in the folder `name` of the watched folder. Each of them has the
/// same files, so they are copies.
fn copy(name: &str) -> FolderCandidate {
    candidate(&host_root("/music"), name)
}

/// The release in the folder `name`, whose files no other has.
fn release(name: &str) -> FolderCandidate {
    with_size(name, 2_000 + name.bytes().map(u64::from).sum::<u64>())
}

/// The release in the folder `name`, its one file of `size` bytes.
fn with_size(name: &str, size: u64) -> FolderCandidate {
    let mut release = copy(name);
    release.files.files[0].file.version.size = size;
    release
}

/// Tables over a library whose scan, still open, holds `releases`.
async fn scanned(
    releases: &[FolderCandidate],
) -> (ImportTables, u64, bae_util::test_files::TestFolder) {
    let (tables, tmp) = library().await;
    let root = host_root("/music");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    for release in releases {
        rescan(&tables, generation, release).await;
    }
    (tables, generation, tmp)
}

/// The open scan reads `release`.
async fn rescan(tables: &ImportTables, generation: u64, release: &FolderCandidate) {
    tables
        .save_folder_scan_item(&host_root("/music"), generation, &ScanItem::Valid(release.clone()))
        .await
        .unwrap()
        .expect("the open scan stores the release");
}

async fn admit(tables: &ImportTables, release: &FolderCandidate) {
    let (key, files) = (release.key(), CandidateFiles::of(release));
    tables
        .store
        .call(move |sql| admit_on(sql, &key, &files, Admission::Automatic).map(drop))
        .await
        .unwrap();
}

async fn queue(tables: &ImportTables) -> Vec<CandidateKey> {
    tables.queue_for_test().await.unwrap().into_iter().map(|(key, _)| key).collect()
}

async fn take(tables: &ImportTables, run: u64, shown: &[&FolderCandidate]) -> Option<CandidateKey> {
    let shown = shown.iter().map(|release| release.key()).collect();
    let taken = tables.take_next_identification(IdentifyRunId::for_test(run), shown).await;
    taken.unwrap().map(|next| next.taken().candidate.key())
}

async fn stage(tables: &ImportTables, release: &FolderCandidate) -> Option<IdentificationStage> {
    let standing = tables.load_candidate_standing(&release.key()).await.unwrap();
    standing.identification.map(|identification| identification.stage)
}

/// The queue takes the release the person has open first, then what a person
/// asked for, then the rest, each in the order it was asked.
#[tokio::test]
async fn the_shown_release_goes_first_then_requests_then_the_rest() {
    let [a, b, c, d, e] = ["a", "b", "c", "d", "e"].map(release);
    let (tables, _, _tmp) = scanned(&[a.clone(), b.clone(), c.clone(), d.clone(), e.clone()]).await;
    for found in [&a, &b, &c] {
        admit(&tables, found).await;
    }
    for asked in [&d, &e] {
        assert_eq!(tables.ask_identification(&asked.key()).await.unwrap(), vec![asked.key()]);
    }
    assert_eq!(queue(&tables).await, [&d, &e, &a, &b, &c].map(FolderCandidate::key));

    assert_eq!(take(&tables, 1, &[&b]).await, Some(b.key()));
    assert_eq!(take(&tables, 2, &[&b]).await, Some(d.key()), "a run has the shown release");
    assert_eq!(take(&tables, 3, &[]).await, Some(e.key()));
    // Asked again, a release waits again, behind what was asked before it.
    tables.ask_identification(&c.key()).await.unwrap();
    tables.ask_identification(&d.key()).await.unwrap();
    assert_eq!(take(&tables, 4, &[]).await, Some(c.key()));
    assert_eq!(take(&tables, 5, &[]).await, Some(d.key()));
    assert_eq!(take(&tables, 6, &[]).await, Some(a.key()));
    assert_eq!(take(&tables, 7, &[]).await, None);
}

/// A request for one of several releases with the same files moves the others
/// with it, behind it, as requests too, and one run answers them all.
#[tokio::test]
async fn a_request_moves_the_copies_with_it() {
    let (first, second, other) = (copy("first"), copy("second"), release("other"));
    let (tables, _, _tmp) = scanned(&[first.clone(), second.clone(), other.clone()]).await;
    for found in [&other, &first, &second] {
        admit(&tables, found).await;
    }

    let queued = tables.ask_identification(&second.key()).await.unwrap();

    assert_eq!(queued, [&second, &first].map(FolderCandidate::key));
    assert_eq!(
        tables.queue_for_test().await.unwrap(),
        vec![
            (second.key(), Admission::Requested),
            (first.key(), Admission::Requested),
            (other.key(), Admission::Automatic),
        ]
    );
    assert_eq!(take(&tables, 1, &[]).await, Some(second.key()));
    assert_eq!(take(&tables, 2, &[]).await, Some(other.key()), "the copy waits for the run");
    assert_eq!(take(&tables, 3, &[]).await, None);
}

/// A release that is set aside is not queued, one whose files are imported or
/// being imported is refused, and the queue drops one that was set aside while
/// it waited.
#[tokio::test]
async fn only_a_release_that_can_be_answered_is_queued() {
    let (aside, claimed) = (release("aside"), release("claimed"));
    let (tables, _, _tmp) = scanned(&[aside.clone(), claimed.clone()]).await;
    tables.claim_candidate_import(&claimed.key(), "import", None).await.unwrap();
    tables.ask_identification(&claimed.key()).await.expect_err("an import claims the release");
    assert_eq!(stage(&tables, &claimed).await, None);

    tables.set_candidate_skipped(&aside.key(), true).await.unwrap();
    assert_eq!(tables.ask_identification(&aside.key()).await.unwrap(), Vec::new());
    assert_eq!(queue(&tables).await, Vec::new());

    let (key, files) = (aside.key(), CandidateFiles::of(&aside));
    change(&tables, &key, IdentificationChange::admit_for_test(files, Admission::Requested)).await;
    assert_eq!(take(&tables, 1, &[]).await, None);
    assert_eq!(stage(&tables, &aside).await, None);
}

/// A change of what a release's lookups ask puts it on the queue in the write
/// that stores the change, and a change that is refused, or whose request can't
/// be stored, leaves the choices as they were.
#[tokio::test]
async fn a_changed_lookup_and_its_request_are_stored_together() {
    let (asked, claimed) = (release("asked"), release("claimed"));
    let (tables, _, tmp) = scanned(&[asked.clone(), claimed.clone()]).await;
    let choose =
        |number: &str| bae_identify::LookupChoiceEdit::ChooseCatalog { number: number.to_string() };
    let chosen = async |release: &FolderCandidate| {
        tables.load_candidate_lookup_choices(&release.key()).await.unwrap().chosen_catalogs
    };

    let queued = tables.edit_pane_lookup_choices(&asked.key(), choose("LBL 001")).await.unwrap();
    assert_eq!(queued, vec![asked.key()]);
    assert_eq!(tables.queue_for_test().await.unwrap(), vec![(asked.key(), Admission::Requested)]);

    tables.claim_candidate_import(&claimed.key(), "import", None).await.unwrap();
    tables
        .edit_pane_lookup_choices(&claimed.key(), choose("LBL 001"))
        .await
        .expect_err("an import claims the release");
    assert_eq!(chosen(&claimed).await, Vec::<String>::new());

    ImportTables::fail_standing_writes_storing_for_test(
        tmp.path(),
        crate::import_state::StandingColumn::Identification,
        "queued",
    )
    .await;
    tables
        .edit_pane_lookup_choices(&asked.key(), choose("LBL 002"))
        .await
        .expect_err("the request can't be stored");
    assert_eq!(chosen(&asked).await, vec!["LBL 001".to_string()]);
}

/// A waiting release whose stored rows are damaged fails its identification
/// with the damage, and the queue goes on to the next.
#[tokio::test]
async fn a_damaged_release_leaves_the_queue_as_failed() {
    let (damaged, good) = (release("damaged"), release("good"));
    let (tables, _, tmp) = scanned(&[damaged.clone(), good.clone()]).await;
    for asked in [&damaged, &good] {
        tables.ask_identification(&asked.key()).await.unwrap();
    }
    ImportTables::damage_scan_candidate_for_test(tmp.path(), "damaged").await;

    let run = IdentifyRunId::for_test(1);
    let next = tables.take_next_identification(run, Vec::new()).await.unwrap();

    assert!(
        matches!(&next, Some(NextIdentification::Damaged { key, .. }) if *key == damaged.key()),
        "{next:?}"
    );
    let failed = stage(&tables, &damaged).await;
    assert!(
        matches!(
            &failed,
            Some(IdentificationStage::Failed { failure: SaveFailure::NotWritten { error } })
                if error.contains("damaged") || error.contains("content type")
        ),
        "{failed:?}"
    );
    assert_eq!(take(&tables, 1, &[]).await, Some(good.key()));
}

/// A run that ends with no answer for the releases that waited for it, as when
/// its own release is set aside, leaves them at the front of the queue in the
/// order they had.
#[tokio::test]
async fn the_copies_of_an_ended_run_go_to_the_front() {
    let (first, second, third) = (copy("first"), copy("second"), copy("third"));
    let asked = release("asked");
    let releases = [first.clone(), second.clone(), third.clone(), asked.clone()];
    let (tables, _, _tmp) = scanned(&releases).await;
    for found in [&first, &second, &third] {
        admit(&tables, found).await;
    }
    assert_eq!(take(&tables, 1, &[]).await, Some(first.key()));
    tables.ask_identification(&asked.key()).await.unwrap();

    change(&tables, &first.key(), IdentificationChange::Ended).await;

    assert_eq!(queue(&tables).await, [&second, &third, &asked].map(FolderCandidate::key));
    assert_eq!(take(&tables, 2, &[]).await, Some(second.key()));
}

/// The end of a run's answer takes the releases that waited for it off the
/// queue, and a run that could not start fails them with its own.
#[tokio::test]
async fn an_answer_and_a_failed_start_end_the_copies_wait() {
    let (first, second) = (copy("first"), copy("second"));
    let (tables, _, _tmp) = scanned(&[first.clone(), second.clone()]).await;
    admit(&tables, &first).await;
    admit(&tables, &second).await;
    let run = IdentifyRunId::for_test(1);
    assert_eq!(take(&tables, 1, &[]).await, Some(first.key()));
    change(&tables, &first.key(), IdentificationChange::RunStarted { run }).await;
    change(&tables, &first.key(), IdentificationChange::RunAnswered { run, reads_pick: false })
        .await;
    change(&tables, &first.key(), IdentificationChange::AnswerEnded { run }).await;
    assert_eq!((stage(&tables, &first).await, stage(&tables, &second).await), (None, None));

    admit(&tables, &first).await;
    admit(&tables, &second).await;
    assert_eq!(take(&tables, 2, &[]).await, Some(first.key()));
    let failure = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    let run = IdentifyRunId::for_test(2);
    let failed = IdentificationChange::StartFailed { run, failure: failure.clone() };
    change(&tables, &first.key(), failed).await;
    let failed = Some(IdentificationStage::Failed { failure });
    assert_eq!(stage(&tables, &first).await, failed);
    assert_eq!(stage(&tables, &second).await, failed);
}

/// A release whose files change while it waits stays queued, for its new
/// files, behind the others of its admission. One whose run has started ends.
#[tokio::test]
async fn a_waiting_release_read_with_other_files_waits_for_those() {
    let (changed, other) = (with_size("changed", 10), release("other"));
    let (tables, generation, _tmp) = scanned(&[changed.clone(), other.clone()]).await;
    tables.ask_identification(&changed.key()).await.unwrap();
    tables.ask_identification(&other.key()).await.unwrap();

    let changed = with_size("changed", 11);
    rescan(&tables, generation, &changed).await;

    assert_eq!(
        tables.queue_for_test().await.unwrap(),
        vec![(other.key(), Admission::Requested), (changed.key(), Admission::Requested)]
    );
    assert_eq!(take(&tables, 1, &[]).await, Some(other.key()));
    let taken = tables
        .take_next_identification(IdentifyRunId::for_test(2), Vec::new())
        .await
        .unwrap()
        .expect("the changed release waits")
        .taken();
    assert_eq!(taken.files, CandidateFiles::of(&changed));
    assert_eq!(taken.candidate, changed);

    let run = IdentifyRunId::for_test(2);
    change(&tables, &changed.key(), IdentificationChange::RunStarted { run }).await;
    rescan(&tables, generation, &with_size("changed", 12)).await;
    assert_eq!(stage(&tables, &changed).await, None, "its run read files it no longer has");
}

/// A cancel ends every release with the same files, whatever each was doing,
/// names the run it ended, and leaves the rest of the queue.
#[tokio::test]
async fn a_cancel_ends_each_copy_and_names_the_run() {
    let (first, second, other) = (copy("first"), copy("second"), release("other"));
    let (tables, _, _tmp) = scanned(&[first.clone(), second.clone(), other.clone()]).await;
    for found in [&first, &second, &other] {
        admit(&tables, found).await;
    }
    let run = IdentifyRunId::for_test(1);
    assert_eq!(take(&tables, 1, &[]).await, Some(first.key()));
    let files = CandidateFiles::of(&first);
    report(&tables, &first.key(), &files, run, barcode_half_answered()).await;

    let cancelled = tables.cancel_identifications(vec![second.key()]).await.unwrap();

    let mut cancelled: Vec<_> = cancelled.into_iter().map(|ended| (ended.key, ended.run)).collect();
    cancelled.sort();
    let mut expected = vec![(first.key(), Some(run)), (second.key(), None)];
    expected.sort();
    assert_eq!(cancelled, expected);
    assert_eq!(queue(&tables).await, vec![other.key()]);
    let keys = [&first, &second, &other].map(FolderCandidate::key);
    assert_eq!(
        tables.identifications_in_flight(&keys).await.unwrap(),
        vec![CandidateBeingIdentified {
            key: other.key(),
            files: CandidateFiles::of(&other),
            run: None
        }]
    );

    assert_eq!(tables.cancel_every_identification().await.unwrap().len(), 1);
    assert_eq!(queue(&tables).await, Vec::new());
}

/// What a run asks changed since it started: the release it runs for waits
/// again as a request, and one that waits stays as it is.
#[tokio::test]
async fn only_a_release_with_an_unanswered_run_is_asked_again() {
    let (running, waiting) = (release("running"), release("waiting"));
    let (tables, _, _tmp) = scanned(&[running.clone(), waiting.clone()]).await;
    admit(&tables, &running).await;
    admit(&tables, &waiting).await;
    assert_eq!(take(&tables, 1, &[]).await, Some(running.key()));

    let asked = tables.ask_running_identifications_again().await.unwrap();

    assert_eq!(asked, vec![running.key()]);
    assert_eq!(
        tables.queue_for_test().await.unwrap(),
        vec![(running.key(), Admission::Requested), (waiting.key(), Admission::Automatic)]
    );
    assert_eq!(take(&tables, 2, &[]).await, Some(running.key()));
}
