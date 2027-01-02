//! The export and save queue's table: what an entry is, what one move does to
//! it, what opening the library leaves, and how the worker's read is planned.

use crate::output_queue::tables::{self, EntryQueued};
use crate::output_rows::{next_output_on, output_queue_on, NextOutputParams};
use crate::output_snapshot::{OutputKind, OutputPhaseSnapshot, OutputRequest, OutputStep};
use crate::{OutputEntry, OutputPhase};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::*;
use bae_store::*;

async fn enqueue(db: &Store, entry: OutputEntry) -> EntryQueued {
    db.call(move |sql| tables::enqueue_on(sql, &entry)).await.unwrap()
}

async fn next(db: &Store) -> Option<OutputEntry> {
    db.read(|sql| next_output_on(&sql)).await.unwrap()
}

async fn activate(db: &Store, release_id: &'static str) -> Result<bool, DbError> {
    db.call(move |sql| tables::activate_on(sql, release_id)).await
}

async fn finish(db: &Store, release_id: &'static str) -> bool {
    db.call(move |sql| tables::finish_on(sql, release_id)).await.unwrap()
}

async fn fail(db: &Store, release_id: &'static str, error: &str) -> bool {
    let failure = refused(error);
    db.call(move |sql| tables::fail_on(sql, release_id, &failure)).await.unwrap()
}

/// A failure with `detail` as its causes.
fn refused(detail: &str) -> UiError {
    UiError::diagnostic(UiErrorCategory::Internal, detail)
}

async fn set_paused(db: &Store, paused: bool) -> bool {
    db.call(move |sql| tables::set_paused_on(sql, paused)).await.unwrap()
}

async fn cancel(db: &Store, release_id: &'static str) -> bool {
    db.call(move |sql| tables::cancel_on(sql, release_id)).await.unwrap()
}

async fn queue(db: &Store) -> OutputPhaseSnapshot {
    db.read(|sql| output_queue_on(&sql)).await.unwrap()
}

/// A store whose library holds the releases the tests queue: the queue takes
/// only releases the library holds.
async fn library_of_releases() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    [RELEASE_B, RELEASE_Z]
        .into_iter()
        .fold(person_album_release(), |library, release| library.release(ALBUM_A, release))
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

fn export(release_id: &str) -> OutputEntry {
    OutputEntry {
        release_id: release_id.to_string(),
        created_at: 7,
        request: OutputRequest { target_dir: "/exports".into(), kind: OutputKind::Export },
    }
}

/// The queue's entries as the inspector lists them: each release and its
/// phase, in the order queued.
async fn phases(db: &Store) -> Vec<(String, OutputPhase)> {
    queue(db).await.rows.into_iter().map(|row| (row.op.release_id, row.op.state)).collect()
}

/// An entry is a row of the table, kept in the order queued; a release already
/// queued is not queued again.
#[tokio::test]
async fn a_queued_release_is_a_row_in_the_order_queued() {
    let (db, _tmp) = library_of_releases().await;
    assert_eq!(enqueue(&db, export(RELEASE_B)).await, EntryQueued::Added);
    assert_eq!(enqueue(&db, export(RELEASE_A)).await, EntryQueued::Added);
    assert_eq!(enqueue(&db, export(RELEASE_B)).await, EntryQueued::AlreadyQueued);

    assert_eq!(
        phases(&db).await,
        [(RELEASE_B.to_string(), OutputStep::Queued), (RELEASE_A.to_string(), OutputStep::Queued)]
    );
    assert_eq!(next(&db).await, Some(export(RELEASE_B)));
}

/// The worker's moves: the first queued entry starts, and an active one before
/// any queued; a failure stays listed with its error; a finished entry leaves. A move on an entry no longer there says so.
#[tokio::test]
async fn an_entry_starts_and_fails_or_finishes() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    enqueue(&db, export(RELEASE_B)).await;

    assert!(activate(&db, RELEASE_A).await.unwrap());
    assert_eq!(
        next(&db).await,
        Some(export(RELEASE_A)),
        "the active entry is taken before the queued one"
    );
    assert!(fail(&db, RELEASE_A, "the disk refused").await);
    assert_eq!(
        phases(&db).await,
        [
            (RELEASE_A.to_string(), OutputStep::Failed { error: refused("the disk refused") }),
            (RELEASE_B.to_string(), OutputStep::Queued),
        ]
    );

    assert!(!fail(&db, RELEASE_A, "again").await, "a failed entry runs no work");

    assert!(activate(&db, RELEASE_B).await.unwrap());
    assert!(finish(&db, RELEASE_B).await);
    assert!(!finish(&db, RELEASE_B).await, "a finished entry is gone");
    assert!(!activate(&db, RELEASE_Z).await.unwrap(), "a release never queued does not start");
    assert_eq!(phases(&db).await.len(), 1);
}

/// The schema holds one active entry at most.
#[tokio::test]
async fn a_queue_holds_one_active_entry_at_most() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    enqueue(&db, export(RELEASE_B)).await;
    activate(&db, RELEASE_A).await.unwrap();
    assert!(activate(&db, RELEASE_B).await.is_err(), "a second active entry is refused");
}

/// A paused queue offers nothing to start and keeps its entries; resuming
/// offers the first again.
#[tokio::test]
async fn a_paused_queue_offers_nothing_to_start() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    assert!(!set_paused(&db, true).await);
    assert_eq!(next(&db).await, None);
    let paused = queue(&db).await;
    assert!(paused.paused);
    assert_eq!(paused.total.queued, 1);
    assert!(set_paused(&db, false).await);
    assert_eq!(next(&db).await, Some(export(RELEASE_A)));
}

/// Cancelling takes an entry out in any phase.
#[tokio::test]
async fn cancelling_takes_entries_out() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    enqueue(&db, export(RELEASE_B)).await;
    enqueue(&db, export(RELEASE_Z)).await;
    activate(&db, RELEASE_A).await.unwrap();
    assert!(cancel(&db, RELEASE_A).await);
    assert!(!cancel(&db, RELEASE_A).await);
    assert_eq!(
        phases(&db).await,
        [(RELEASE_B.to_string(), OutputStep::Queued), (RELEASE_Z.to_string(), OutputStep::Queued)]
    );
}

/// A row shows its release as the library holds it now; one whose release left
/// the library stays listed with none, to be cancelled.
#[tokio::test]
async fn an_entry_shows_its_release_or_none_once_it_is_gone() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    enqueue(&db, export(RELEASE_B)).await;
    delete_release(&test_records(&db), RELEASE_B).await;

    let queue = queue(&db).await;
    queue.rows[0].release.as_ref().expect("RELEASE_A is held");
    assert_eq!(queue.rows[1].op.release_id, RELEASE_B);
    assert_eq!(queue.rows[1].release, None);
    assert_eq!(queue.total.queued, 2);
}

/// A row keeps the file count and total size its release had when the person
/// queued it, so the queue still shows them after the library deletes the
/// release.
#[tokio::test]
async fn an_entry_keeps_its_files_and_size_after_its_release_is_gone() {
    use bae_records::test_fixtures::storage_listing::{insert_file, write_library, RELEASE_EARLY};
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    write_library(&records).await;
    for file in [
        ("6d1a0c52-3f2e-4f0b-8f43-0c6f1c0a7a11", RELEASE_EARLY, "front.jpg", 100),
        ("b7c2e9f4-12d8-4a35-9a60-5e1b8d3c2f22", RELEASE_EARLY, "back.jpg", 20),
    ] {
        insert_file(&db, &tmp, file).await;
    }
    enqueue(&db, export(RELEASE_EARLY)).await;
    let queued = queue(&db).await;
    assert_eq!((queued.rows[0].op.file_count, queued.rows[0].op.total_size), (2, 120));

    delete_release(&records, RELEASE_EARLY).await;

    let gone = queue(&db).await;
    assert_eq!(gone.rows[0].release, None);
    assert_eq!((gone.rows[0].op.file_count, gone.rows[0].op.total_size), (2, 120));
}

/// An export and a save keep what they were queued with, the save's preset
/// whole.
#[tokio::test]
async fn an_output_keeps_its_target_and_preset() {
    let (db, _tmp) = library_of_releases().await;
    let save = OutputEntry {
        release_id: RELEASE_A.to_string(),
        created_at: 9,
        request: OutputRequest {
            target_dir: "/Users/ana/Music/Out".into(),
            kind: OutputKind::Save {
                preset: bae_preferences::SaveSettings::default().presets.remove(0),
                filename_pattern: bae_preferences::NamePattern::new(vec![
                    bae_preferences::NamePiece::Value(bae_preferences::SaveFilenameValue::Artist),
                    bae_preferences::NamePiece::Text(" - ".to_string()),
                ]),
                folder_pattern: bae_preferences::NamePattern::new(vec![
                    bae_preferences::NamePiece::Value(bae_preferences::SaveFolderValue::Album),
                ]),
                extras: bae_preferences::SaveExtras {
                    embed_cover: false,
                    cover_file: true,
                    loudness_tags: false,
                },
            },
        },
    };
    enqueue(&db, save.clone()).await;
    enqueue(&db, export(RELEASE_B)).await;
    assert_eq!(next(&db).await, Some(save.clone()));
    let requests: Vec<OutputRequest> =
        queue(&db).await.rows.into_iter().map(|row| row.op.request).collect();
    assert_eq!(requests, [save.request, export(RELEASE_B).request]);
}

/// The library opens with the queue empty and running: an export does not
/// outlive the process that ran it.
#[tokio::test]
async fn opening_empties_the_queue_and_lets_it_run() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;
    set_paused(&db, true).await;

    db.call(tables::clear_outputs_on).await.unwrap();

    let opened = queue(&db).await;
    assert!(opened.rows.is_empty());
    assert!(!opened.paused);
}

/// A release that the library lacks is not queued.
#[tokio::test]
async fn queueing_says_when_the_library_lacks_the_release() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    person_album_release().write(&test_records(&db)).await;

    assert_eq!(enqueue(&db, export(RELEASE_B)).await, EntryQueued::NoRelease);

    assert_eq!(phases(&db).await, []);
}

/// What the worker looks at before each entry is one statement.
#[tokio::test]
async fn the_worker_s_next_look_is_one_statement() {
    let (db, _tmp) = library_of_releases().await;
    enqueue(&db, export(RELEASE_A)).await;

    let counter = db.track_work_for_test().await.unwrap();
    assert_eq!(next(&db).await, Some(export(RELEASE_A)));
    assert_eq!(counter.take().app_read_statements, 1);
}

/// The worker's lookup uses the table's keys.
#[tokio::test]
async fn the_queue_lookup_is_planned_on_its_keys() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let plan =
        bae_store::test_fixtures::query_plan::query_plan(&db, NextOutputParams {}).await.join("\n");
    assert!(plan.contains("USING INDEX sqlite_autoindex_output_queue_1 (release_id=?)"), "{plan}");
}
