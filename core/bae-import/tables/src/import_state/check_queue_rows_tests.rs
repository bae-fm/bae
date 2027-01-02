//! The queue of the checks against the pictures as its rows keep it: which of
//! them wait, the order they go in, and what stops one.

use super::*;
use crate::import_state::tests::{
    candidate_draft, fetched, release_link, release_pick, sample_verdict, settled_signals,
};
use crate::test_library::Library;
use crate::{AnswerPictures, NewImportCandidateVerdict};

/// Scan the folder `name` and store an answer of it that owes a check, which
/// picked a release or did not.
async fn owe(library: &Library, name: &str, picked: bool) -> StartedCheck {
    library.write(library.scan(name)).await;
    owe_stored(library, library.key(name), picked).await
}

/// Store an answer of the release stored at `key` that owes a check, which
/// picked a release or did not.
async fn owe_stored(library: &Library, key: CandidateKey, picked: bool) -> StartedCheck {
    let entry = library.tables().load_candidate_entry(&key).await.unwrap();
    let files = CandidateFiles::of(&entry.expect("a release is stored").candidate);
    let pick = picked.then(|| crate::VerdictPick {
        link: release_link("rel-1"),
        metadata: bae_import_base::CandidateMetadataDraft {
            draft: candidate_draft("Picked Album", "Artist"),
            provenance: Some(release_pick("rel-1")),
            cover: None,
        },
        covers: Vec::new(),
    });
    let answer = NewImportCandidateVerdict {
        content_hash: files.content_hash.clone(),
        file_edit_revision: files.file_edit_revision,
        candidate_key: key.clone(),
        verdict: sample_verdict(),
        signals: settled_signals(),
        pick,
        releases: Vec::new(),
        pictures: AnswerPictures::Unread(Box::default()),
    };
    assert!(library.tables().store_verdict(&answer, &coven::UuidIds).await.unwrap());
    let owed = library.tables().load_picture_check(&files.content_hash).await.unwrap();
    StartedCheck { check_id: owed.expect("a check is owed").check_id, key, files }
}

async fn library() -> Library {
    let library = Library::new().await;
    fetched(&library.db, "rel-1").await;
    library
}

/// The folder whose check goes next, with `started` running.
async fn next(
    library: &Library,
    shown: &[&str],
    started: &[&StartedCheck],
    picked_first: Option<bool>,
) -> Option<String> {
    let shown = shown.iter().map(|name| library.key(name)).collect();
    let started = started.iter().map(|check| check.check_id.clone()).collect();
    match library.tables().next_picture_check(shown, started, picked_first).await.unwrap()? {
        NextCheck::Waiting(waiting) => Some(waiting.candidate.name),
        NextCheck::Damaged { error, .. } => panic!("no row is damaged: {error}"),
    }
}

/// A library whose folders owe checks: two with one match and two without,
/// owed in turn.
async fn four_owed() -> Library {
    let library = library().await;
    for (name, picked) in [("None 1", false), ("One 1", true), ("None 2", false), ("One 2", true)] {
        owe(&library, name, picked).await;
    }
    library
}

/// The checks of [`four_owed`] start in `order`.
async fn assert_order(picked_first: bool, order: [&str; 4]) {
    let library = four_owed().await;
    let mut started: Vec<StartedCheck> = Vec::new();
    for name in order {
        let running: Vec<&StartedCheck> = started.iter().collect();
        assert_eq!(next(&library, &[], &running, Some(picked_first)).await.as_deref(), Some(name));
        let files = library.files(name);
        let owed = library.tables().load_picture_check(&files.content_hash).await.unwrap();
        let check_id = owed.expect("a check is owed").check_id;
        started.push(StartedCheck { check_id, key: library.key(name), files });
    }
}

#[tokio::test]
async fn the_folders_with_one_match_go_first_while_bae_imports_on_its_own() {
    assert_order(true, ["One 1", "One 2", "None 1", "None 2"]).await;
}

#[tokio::test]
async fn the_folders_with_one_match_go_last_while_bae_does_not_import_on_its_own() {
    assert_order(false, ["None 1", "None 2", "One 1", "One 2"]).await;
}

/// The folder a person has open goes first, also while another check is being
/// handed to the reader.
#[tokio::test]
async fn the_check_of_the_open_folder_goes_first() {
    let library = four_owed().await;
    assert_eq!(next(&library, &["One 2"], &[], Some(false)).await.as_deref(), Some("One 2"));
    assert_eq!(next(&library, &["One 2"], &[], None).await.as_deref(), Some("One 2"));
    assert_eq!(next(&library, &[], &[], None).await, None);
}

/// A library whose one owed check could not reach its folder, and so waits.
async fn unreached() -> Library {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let (hash, check_id) = (&check.files.content_hash, &check.check_id);
    library.tables().leave_check_for_a_scan(hash, check_id, None).await.unwrap();
    assert_eq!(next(&library, &["Album"], &[], Some(true)).await, None);
    library
}

#[tokio::test]
async fn an_unreached_check_goes_on_once_a_scan_ends() {
    let library = unreached().await;
    library.write(library.rescan()).await;
    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
}

#[tokio::test]
async fn an_unreached_check_goes_on_once_the_library_opens() {
    let library = unreached().await;
    library.tables().clear_candidate_standings().await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
}

/// A check that could not reach its folder goes on waiting to start when a scan
/// ended while it ran: no later scan is to come.
#[tokio::test]
async fn a_scan_that_ends_while_a_check_runs_has_it_wait_again() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let tables = library.tables();
    let started = || async {
        match tables.next_picture_check(Vec::new(), Vec::new(), Some(true)).await.unwrap() {
            Some(NextCheck::Waiting(waiting)) => Some(waiting.scanned),
            other => panic!("the check waits: {other:?}"),
        }
    };
    let (hash, check_id) = (&check.files.content_hash, &check.check_id);

    let scanned = started().await;
    library.write(library.rescan()).await;
    tables.leave_check_for_a_scan(hash, check_id, scanned).await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));

    let scanned = started().await;
    tables.leave_check_for_a_scan(hash, check_id, scanned).await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await, None);
}

/// Two watched folders are scanned at once, and the scan that started first ends
/// last: a check that runs as it ends waits again all the same.
#[tokio::test]
async fn a_scan_that_started_first_and_ends_last_has_a_running_check_wait_again() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let tables = library.tables();
    let (local, other) =
        (bae_import_base::VolumeKind::Local, bae_import_base::watched_path::host_root("/other"));
    tables.add_watched_import_folder(&other).await.unwrap();
    let first = tables.begin_folder_scan(&other, local).await.unwrap();
    library.write(library.rescan()).await;

    let Some(NextCheck::Waiting(waiting)) =
        tables.next_picture_check(Vec::new(), Vec::new(), Some(true)).await.unwrap()
    else {
        panic!("the check waits");
    };
    tables.finish_folder_scan(&other, first, None).await.unwrap();
    let (hash, check_id) = (&check.files.content_hash, &check.check_id);
    tables.leave_check_for_a_scan(hash, check_id, Some(waiting.scanned)).await.unwrap();

    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
}

/// A check that bae failed waits while its candidate shows the failure. Once the
/// person's Retry of it ended with no answer, the check goes on.
#[tokio::test]
async fn a_failed_check_waits_for_the_person_s_retry() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let tables = library.tables();
    let failure = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    tables.fail_picture_check(&check.key, &check.files, &check.check_id, failure).await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await, None);

    assert_eq!(
        tables.ask_identification(&check.key).await.unwrap(),
        std::slice::from_ref(&check.key)
    );
    assert_eq!(next(&library, &[], &[], Some(true)).await, None, "the identification decides");
    assert_eq!(
        tables.started_picture_checks(vec![check.clone()]).await.unwrap(),
        [StartedCheckNow::Displaced]
    );

    tables.cancel_identifications(vec![check.key.clone()]).await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
    assert_eq!(tables.started_picture_checks(vec![check]).await.unwrap(), [StartedCheckNow::Owed]);
}

/// The release of `check`, of the folder Album, as a scan reads it once the folder
/// is renamed.
fn renamed(library: &Library, check: &StartedCheck) -> FolderCandidate {
    use bae_import_base::folder_scanner::ScannedFile;
    let mut renamed = library.candidate("Renamed");
    let name = library.candidate("Album").files.files[0].file.relative_path.clone();
    renamed.files.files[0].file =
        ScannedFile::new(renamed.path.join(&name), name, 1_000, 1).with_test_flac_audio();
    assert_eq!(renamed.files.content_hash(), check.files.content_hash);
    renamed
}

/// A check that bae failed goes on once a scan finds its folder renamed: the
/// failure was of the candidate at the old place, and nothing shows it at the new
/// one.
#[tokio::test]
async fn a_failed_check_goes_on_once_its_folder_is_renamed() {
    use bae_import_base::folder_scanner::ScanItem;
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let failure = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    library
        .tables()
        .fail_picture_check(&check.key, &check.files, &check.check_id, failure)
        .await
        .unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await, None);

    let renamed = renamed(&library, &check);
    library.write(library.store(ScanItem::Valid(renamed), None)).await;
    library.write(library.pass_without(Some(check.key))).await;

    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Renamed"));
}

/// The check `check` is still owed, and it waits to start, and a run of it goes
/// on, if and only if its release may be identified, which `identifiable` says.
async fn assert_waits_if(library: &Library, check: &StartedCheck, identifiable: bool) {
    let tables = library.tables();
    let entry = tables.load_candidate_entry(&check.key).await.unwrap().expect("a stored release");
    assert_eq!(entry.identifiable(), identifiable, "{entry:?}");
    let owed = tables.load_picture_check(&check.files.content_hash).await.unwrap();
    assert!(owed.is_some(), "the check is owed");

    let next = tables.next_picture_check(Vec::new(), Vec::new(), Some(true)).await.unwrap();
    assert_eq!(next.is_some(), identifiable, "{next:?}");
    let now = match identifiable {
        true => StartedCheckNow::Owed,
        false => StartedCheckNow::Displaced,
    };
    assert_eq!(tables.started_picture_checks(vec![check.clone()]).await.unwrap(), [now]);
}

/// A check waits while an import holds its release, and goes on once the import
/// ended.
#[tokio::test]
async fn a_check_waits_while_an_import_holds_its_release() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    assert_waits_if(&library, &check, true).await;
    library.write(library.importing("Album", "queued")).await;
    assert_waits_if(&library, &check, false).await;
    library.write(library.import_ended("Album")).await;
    assert_waits_if(&library, &check, true).await;
}

/// The check of a renamed folder waits until the scan settles on the release that
/// it found in the folder.
#[tokio::test]
async fn a_check_waits_until_the_scan_settles_on_its_renamed_folder() {
    use bae_import_base::folder_scanner::ScanItem;
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let renamed = renamed(&library, &check);
    library.write(library.store(ScanItem::Discovered(renamed.clone()), None)).await;
    library.write(library.pass_without(Some(check.key.clone()))).await;
    let check = StartedCheck { key: library.key("Renamed"), ..check };
    assert_waits_if(&library, &check, false).await;

    library.write(library.store(ScanItem::Valid(renamed), None)).await;
    assert_waits_if(&library, &check, true).await;
}

/// The check of a combined release waits while the release is blocked.
#[tokio::test]
async fn a_check_waits_while_its_combined_release_is_blocked() {
    use crate::release_groupings::tests::{sidecar_in, sidecar_of};
    let library = library().await;
    let discs = ["Box/CD1", "Box/CD2", "Box/CD3", "Box/CD4"];
    library.write(discs.iter().map(|disc| library.scan(disc)).sum()).await;
    library.write(library.combine(&discs[..2], "first")).await;
    let check = owe_stored(&library, CandidateKey::grouping("first"), true).await;
    assert_waits_if(&library, &check, true).await;

    library.write(library.combine(&discs[2..], "second")).await;
    sidecar_in(&library.db, sidecar_of("Box", &["cover.jpg"])).await;
    assert_waits_if(&library, &check, false).await;
}

/// The checks a run goes on for are told in the order they were asked in.
#[tokio::test]
async fn the_started_checks_are_told_in_their_order() {
    let library = library().await;
    let owed = owe(&library, "Owed", true).await;
    let importing = owe(&library, "Importing", true).await;
    library.write(library.importing("Importing", "queued")).await;
    let gone = StartedCheck { check_id: "another check".to_string(), ..owed.clone() };
    let changed = CandidateFiles { file_edit_revision: 7, ..owed.files.clone() };
    let changed = StartedCheck { files: changed, ..owed.clone() };

    let started = vec![importing, gone, owed, changed];
    let now = library.tables().started_picture_checks(started).await.unwrap();

    use StartedCheckNow::{Displaced, Gone, Owed};
    assert_eq!(now, [Displaced, Gone, Owed, Displaced]);
}

/// The damaged check that goes next, as its folder and its files.
async fn next_damaged(library: &Library) -> (CandidateKey, Option<CandidateFiles>) {
    match library.tables().next_picture_check(Vec::new(), Vec::new(), Some(true)).await.unwrap() {
        Some(NextCheck::Damaged { check, .. }) => (check.key, check.files),
        other => panic!("the next check is damaged: {other:?}"),
    }
}

/// A check whose release can't be read is told as damaged, with no files, and
/// the next check goes on once that one started.
#[tokio::test]
async fn a_check_of_a_damaged_release_is_told_without_its_files() {
    let library = library().await;
    let damaged = owe(&library, "Damaged", true).await;
    owe(&library, "Good", true).await;
    let folder = library._tmp.as_ref().expect("the library's own folder").path();
    ImportTables::damage_scan_candidate_for_test(folder, "Damaged").await;

    assert_eq!(next_damaged(&library).await, (damaged.key.clone(), None));
    let after = next(&library, &[], &[&damaged], Some(true)).await;
    assert_eq!(after.as_deref(), Some("Good"));
}

/// A check whose own row can't be read is told as damaged, with the files that
/// it is of.
#[tokio::test]
async fn a_damaged_check_is_told_with_its_files() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let folder = library._tmp.as_ref().expect("the library's own folder").path();
    ImportTables::damage_picture_checks_for_test(folder).await;

    assert_eq!(next_damaged(&library).await, (check.key, Some(check.files)));
}

/// A run stops once its release can't be read: the next look for a check tells
/// the damage, and the check then waits for a scan to store the release again.
#[tokio::test]
async fn a_started_check_of_a_damaged_release_is_displaced() {
    let library = library().await;
    let damaged = owe(&library, "Damaged", true).await;
    let good = owe(&library, "Good", true).await;
    let folder = library._tmp.as_ref().expect("the library's own folder").path();
    ImportTables::damage_scan_candidate_for_test(folder, "Damaged").await;

    let now = library.tables().started_picture_checks(vec![damaged, good]).await.unwrap();
    assert_eq!(now, [StartedCheckNow::Displaced, StartedCheckNow::Owed]);
}

/// A key that two watched folders store a release under is damaged for its own
/// check alone: a run of it stops, the next look tells it as damaged, and the
/// other checks go on.
#[tokio::test]
async fn a_key_stored_twice_damages_its_own_check_alone() {
    let library = library().await;
    let twice = owe(&library, "Twice", true).await;
    let good = owe(&library, "Good", true).await;
    let folder = library._tmp.as_ref().expect("the library's own folder").path();
    ImportTables::store_scan_candidate_twice_for_test(folder, "Twice").await;

    let started = vec![twice.clone(), good];
    let now = library.tables().started_picture_checks(started).await.unwrap();
    assert_eq!(now, [StartedCheckNow::Displaced, StartedCheckNow::Owed]);

    assert_eq!(next_damaged(&library).await, (twice.key.clone(), None));
    let after = next(&library, &[], &[&twice], Some(true)).await;
    assert_eq!(after.as_deref(), Some("Good"));
}

/// Without the generation counter's row no check can start, and the look for
/// one fails instead of finding that none waits.
#[tokio::test]
async fn the_look_for_a_check_fails_in_a_library_without_the_generation_counter_row() {
    let library = library().await;
    owe(&library, "Album", true).await;
    library.tables().delete_generation_counter_for_test().await.unwrap();

    let next = library.tables().next_picture_check(Vec::new(), Vec::new(), Some(true)).await;
    assert!(matches!(next, Err(DbError::Unreadable { .. })), "{next:?}");
}
