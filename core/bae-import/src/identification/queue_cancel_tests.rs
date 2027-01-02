//! A queued identification that ends with no answer: the person cancels it,
//! or the files it was asked for change.

use super::tests::{assert_not_identifying, flooded_queue};
use super::*;
use crate::identification::tests::*;
use bae_util::test_channels::HANG_GUARD;

/// A waiting candidate that is cancelled never reaches the provider, and the
/// candidates around it are answered as before.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_waiting_candidate_is_never_looked_up() {
    let fixture = Fixture::new("cancel-waiting").await;
    let dirs = flooded_queue(&fixture).await;
    let sweep = fixture.drain_automatic_task();
    fixture.provider.wait_for_request("query=barcode", MAX_IN_FLIGHT).await;
    let waiting =
        fixture.first_queued(&dirs).await.expect("one candidate is over the cap and waiting");
    let waiting_key = crate::CandidateKey::folder(&waiting);

    fixture.identification().cancel(vec![waiting_key.clone()]).await.unwrap();
    assert_not_identifying(&fixture, &waiting_key).await;
    fixture.provider.release();
    tokio::time::timeout(HANG_GUARD, sweep).await.expect("the pass ends").unwrap();

    assert_eq!(
        fixture.provider.count_containing("query=barcode"),
        MAX_IN_FLIGHT,
        "the cancelled candidate took no slot: {:?}",
        fixture.provider.requests()
    );
    assert!(fixture.identified_for(&waiting).await.is_none());
    for dir in dirs.iter().filter(|dir| **dir != waiting) {
        assert!(
            fixture.identified_for(dir).await.is_some(),
            "{} is answered as it would have been",
            dir.display()
        );
    }
}

/// A folder whose files change while it waits is identified from its new
/// files, with the admission it had.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_whose_files_change_while_it_waits_is_identified_from_its_new_files() {
    let fixture = Fixture::new("changed-while-waiting").await;
    let dirs = flooded_queue(&fixture).await;
    let sweep = fixture.drain_automatic_task();
    fixture.provider.wait_for_request("query=barcode", MAX_IN_FLIGHT).await;
    let waiting =
        fixture.first_queued(&dirs).await.expect("one candidate is over the cap and waiting");
    let key = crate::CandidateKey::folder(&waiting);

    // The scan reads other files for the waiting folder.
    let before = fixture.content_hash(&waiting);
    let mut candidate =
        fixture.import.answerable_candidate(&key).await.unwrap().expect("the candidate is stored");
    for entry in &mut candidate.files.files {
        if matches!(entry.role, crate::folder_scanner::FileRole::Document(_)) {
            let path = &entry.file.version.path;
            fixture
                .temp
                .open_with(path, std::fs::OpenOptions::new().write(true))
                .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60))
                .unwrap();
            let metadata = fixture.temp.metadata(path);
            entry.file.version.modified_at_ns =
                crate::folder_scanner::file_modified_at_ns(path, &metadata).unwrap();
        }
    }
    let tables = crate::tables::ImportTables::new(fixture.db.clone());
    let root = candidate.watched_folder_path.clone();
    let generation = tables.begin_folder_scan(&root, crate::VolumeKind::Local).await.unwrap();
    crate::store_scan_item(
        &tables,
        &bae_diagnostics::Diagnostics::noop(),
        &root,
        generation,
        &crate::folder_scanner::ScanItem::Valid(candidate),
    )
    .await
    .unwrap()
    .expect("the scan generation is current");

    assert_eq!(
        fixture.tables().queue_for_test().await.unwrap(),
        vec![(key.clone(), Admission::Automatic)],
        "the folder still waits"
    );
    let changed = fixture.import.answerable_candidate(&key).await.unwrap().expect("it is stored");
    let changed = CandidateFiles::of(&changed);
    assert_ne!(changed.content_hash, before);

    fixture.provider.release();
    tokio::time::timeout(HANG_GUARD, sweep).await.expect("the pass ends").unwrap();

    assert_not_identifying(&fixture, &key).await;
    let stored = fixture.stored().await;
    assert!(stored[&changed.content_hash].identify.is_some(), "the new files are identified");
    assert!(stored.get(&before).is_none_or(|row| row.identify.is_none()));
}

/// A running identification that is cancelled writes nothing — no verdict, no
/// failure, no record of the cancel: the candidate's stored state is what it
/// was before the run — and a person asking identifies it.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_run_leaves_the_candidate_as_it_was_until_asked_again() {
    let fixture = Fixture::new("cancel-running").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.provider.route("/discid/", 200, "{}");
    fixture.provider.hold("/discid/");
    fixture.scan(1).await;
    let before = fixture.stored_for(&dir).await.expect("the scan stores the candidate's state row");
    let sweep = fixture.drain_automatic_task();
    fixture.provider.wait_for_request("/discid/", 1).await;

    fixture.identification().cancel(vec![key.clone()]).await.unwrap();
    tokio::time::timeout(HANG_GUARD, sweep)
        .await
        .expect("cancelling the only candidate drains the pass")
        .unwrap();
    assert_not_identifying(&fixture, &key).await;
    fixture.provider.release();

    assert_eq!(
        fixture.stored_for(&dir).await,
        Some(before),
        "a cancel stores nothing: no verdict, and nothing about the cancel"
    );
    assert!(
        fixture.import.candidate_runtime(&key).await.unwrap().is_none(),
        "nothing is left running or failed for it"
    );
    fixture.drain_automatic().await;
    assert_eq!(
        fixture.provider.count_containing("/discid/"),
        1,
        "nothing queues it again on its own"
    );

    fixture.identification().rerun_identify(key.clone()).await.unwrap();
    tokio::time::timeout(HANG_GUARD, fixture.await_identified_row(&dir))
        .await
        .expect("a person asking identifies it again");
}

/// Cancelling everything empties the queue — what was running and what was
/// waiting — and nothing of it is answered afterwards.
#[tokio::test(flavor = "multi_thread")]
async fn cancelling_everything_empties_the_queue() {
    let fixture = Fixture::new("cancel-all").await;
    let dirs = flooded_queue(&fixture).await;
    let sweep = fixture.drain_automatic_task();
    fixture.provider.wait_for_request("query=barcode", MAX_IN_FLIGHT).await;

    fixture.identification().cancel_all().await.unwrap();
    tokio::time::timeout(HANG_GUARD, sweep)
        .await
        .expect("cancelling everything drains the pass")
        .unwrap();
    for dir in &dirs {
        assert_not_identifying(&fixture, &crate::CandidateKey::folder(dir)).await;
    }
    fixture.provider.release();
    fixture.drain_automatic().await;

    assert_eq!(
        fixture.provider.count_containing("query=barcode"),
        MAX_IN_FLIGHT,
        "nothing cancelled went out again: {:?}",
        fixture.provider.requests()
    );
    for dir in &dirs {
        assert!(fixture.identified_for(dir).await.is_none(), "{} stores nothing", dir.display());
    }
}

/// A run cancelled while its offered release's document is being read, the
/// last thing it waits on before its answer is written, stores nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_answer_is_not_written() {
    let fixture = Fixture::new("cancel-settling").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    let probed = fixture.probed_total_ms(&dir);
    fixture.provider.route("/discid/", 200, discid_json("mb-1", "rg-1", &[probed, 0]));
    // The release is read from the Disc ID answer; its group's page is the
    // document the read asks for.
    fixture.provider.hold("/release-group/rg-1?");
    fixture.scan(1).await;
    let sweep = fixture.drain_automatic_task();
    fixture.provider.wait_for_request("/release-group/rg-1?", 1).await;
    assert_eq!(
        fixture.identification_status(&key).await,
        Some(crate::IdentificationStatus::Running),
        "the run is reading its offered release's document"
    );

    fixture.identification().cancel(vec![key.clone()]).await.unwrap();
    fixture.provider.release();
    tokio::time::timeout(HANG_GUARD, sweep)
        .await
        .expect("cancelling the only candidate drains the pass")
        .unwrap();
    assert_not_identifying(&fixture, &key).await;

    assert!(fixture.identified_for(&dir).await.is_none());
    assert!(fixture.import.candidate_runtime(&key).await.unwrap().is_none());
}

/// A run the queue never started — a re-identify sheet's — ends through the
/// same cancel: one cancel for a candidate's identification, however it began.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_the_queue_did_not_start_ends_through_the_same_cancel() {
    let fixture = Fixture::new("cancel-outside-queue").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.provider.route("/discid/", 200, "{}");
    fixture.provider.hold("/discid/");
    // Nothing found is queued.
    fixture.set_identify_automatically(false).await;
    fixture.scan(1).await;
    let candidate = fixture
        .import
        .answerable_candidate(&key)
        .await
        .unwrap()
        .expect("the scanned candidate is answerable");
    // The test takes the candidate itself, so the queue's loop does not know
    // of the run.
    let run = fixture.import.new_identification_run();
    fixture.import.ask_identification(&key).await.unwrap();
    let taken = fixture.import.take_next_identification(run, Vec::new()).await.unwrap();
    assert_eq!(taken.expect("the candidate waits").taken().candidate.key(), key);
    assert!(fixture
        .import
        .start_identification(
            run,
            key.clone(),
            ExtractionSource::Candidate { candidate },
            CallClass::REQUESTED,
            LookupChoices::default(),
            None,
        )
        .await
        .unwrap());
    fixture.provider.wait_for_request("/discid/", 1).await;
    assert!(fixture.import.is_identifying(&key));

    fixture.identification().cancel(vec![key.clone()]).await.unwrap();
    assert_not_identifying(&fixture, &key).await;
    fixture.provider.release();

    assert!(fixture.identified_for(&dir).await.is_none());
}
