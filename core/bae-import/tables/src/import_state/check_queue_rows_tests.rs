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
    let (key, files) = (library.key(name), library.files(name));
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

/// The folder a person has open goes first. Then the folders with one match go
/// before the rest while bae imports on its own, and after them while it does
/// not, each in the order their checks were first owed.
#[tokio::test]
async fn the_order_of_the_checks() {
    let library = library().await;
    for (name, picked) in [("None 1", false), ("One 1", true), ("None 2", false), ("One 2", true)] {
        owe(&library, name, picked).await;
    }
    for (picked_first, order) in [
        (true, ["One 1", "One 2", "None 1", "None 2"]),
        (false, ["None 1", "None 2", "One 1", "One 2"]),
    ] {
        let mut started: Vec<StartedCheck> = Vec::new();
        for name in order {
            let running: Vec<&StartedCheck> = started.iter().collect();
            assert_eq!(
                next(&library, &[], &running, Some(picked_first)).await.as_deref(),
                Some(name)
            );
            let files = library.files(name);
            let owed = library.tables().load_picture_check(&files.content_hash).await.unwrap();
            let check_id = owed.expect("a check is owed").check_id;
            started.push(StartedCheck { check_id, key: library.key(name), files });
        }
    }
    assert_eq!(next(&library, &["One 2"], &[], Some(false)).await.as_deref(), Some("One 2"));
    assert_eq!(next(&library, &["One 2"], &[], None).await.as_deref(), Some("One 2"));
    assert_eq!(next(&library, &[], &[], None).await, None);
}

/// A check that could not reach its folder waits for the end of a scan, or for
/// the library to open.
#[tokio::test]
async fn an_unreached_check_waits_for_a_scan_or_for_the_library_to_open() {
    let library = library().await;
    let check = owe(&library, "Album", true).await;
    let tables = library.tables();
    for opens in [false, true] {
        tables
            .leave_check_for_a_scan(&check.files.content_hash, &check.check_id, None)
            .await
            .unwrap();
        assert_eq!(next(&library, &["Album"], &[], Some(true)).await, None);

        if opens {
            tables.clear_candidate_standings().await.unwrap();
        } else {
            library.write(library.rescan()).await;
        }
        assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
    }
}

/// A check that could not reach its folder goes on waiting to start when a scan
/// of the folder ended while it ran: no later scan is to come.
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

    assert_eq!(tables.ask_identification(&check.key).await.unwrap(), [check.key.clone()]);
    assert_eq!(next(&library, &[], &[], Some(true)).await, None, "the identification decides");
    assert_eq!(
        tables.started_picture_checks(vec![check.clone()]).await.unwrap(),
        [StartedCheckNow::Displaced]
    );

    tables.cancel_identifications(vec![check.key.clone()]).await.unwrap();
    assert_eq!(next(&library, &[], &[], Some(true)).await.as_deref(), Some("Album"));
    assert_eq!(tables.started_picture_checks(vec![check]).await.unwrap(), [StartedCheckNow::Owed]);
}
