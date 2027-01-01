//! The transfer queues' tables: what an entry is, what one move does to it,
//! what opening the library leaves, and how the reads are planned.

use crate::download_snapshot::DownloadRequest;
use crate::output_snapshot::{OutputKind, OutputRequest};
use crate::queued_releases::tables::{
    self, DownloadBatchRowsParams, DownloadQueueOrderParams, QueuedPayload,
};
use crate::release_queue::{ReleaseQueueEntry, ReleaseQueueState};
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::*;
use bae_store::*;

async fn enqueue_releases<P: QueuedPayload>(
    db: &Store,
    entries: Vec<ReleaseQueueEntry<P>>,
) -> Result<bool, DbError> {
    db.call(move |sql| tables::enqueue_releases_on(sql, &entries)).await
}

async fn next_queued_release<P: QueuedPayload>(
    db: &Store,
) -> Result<Option<ReleaseQueueEntry<P>>, DbError> {
    db.read(|sql| Ok(P::next_up_on(&sql)?.entry)).await
}

async fn activate_queued_release<P: QueuedPayload>(
    db: &Store,
    release_id: &str,
) -> Result<bool, DbError> {
    let release_id = release_id.to_string();
    db.call(move |sql| tables::activate_queued_release_on::<P>(sql, &release_id)).await
}

async fn finish_queued_release<P: QueuedPayload>(
    db: &Store,
    release_id: &str,
) -> Result<bool, DbError> {
    let release_id = release_id.to_string();
    db.call(move |sql| tables::finish_queued_release_on::<P>(sql, &release_id)).await
}

async fn fail_queued_release<P: QueuedPayload>(
    db: &Store,
    release_id: &str,
    error: &str,
) -> Result<bool, DbError> {
    let release_id = release_id.to_string();
    let failure = refused(error);
    db.call(move |sql| tables::fail_queued_release_on::<P>(sql, &release_id, &failure)).await
}

/// A failure with `detail` as its causes.
fn refused(detail: &str) -> UiError {
    UiError::diagnostic(UiErrorCategory::Internal, detail)
}

async fn retry_failed_releases<P: QueuedPayload>(db: &Store) -> Result<bool, DbError> {
    db.call(|sql| tables::retry_failed_releases_on::<P>(sql)).await
}

async fn retry_failed_release<P: QueuedPayload>(
    db: &Store,
    release_id: &str,
) -> Result<bool, DbError> {
    let release_id = release_id.to_string();
    db.call(move |sql| tables::retry_failed_release_on::<P>(sql, &release_id)).await
}

async fn set_release_queue_paused<P: QueuedPayload>(
    db: &Store,
    paused: bool,
) -> Result<bool, DbError> {
    db.call(move |sql| tables::set_release_queue_paused_on::<P>(sql, paused)).await
}

async fn cancel_queued_release<P: QueuedPayload>(
    db: &Store,
    release_id: &str,
) -> Result<bool, DbError> {
    let release_id = release_id.to_string();
    db.call(move |sql| tables::cancel_queued_release_on::<P>(sql, &release_id)).await
}

async fn release_queue<P: QueuedPayload>(
    db: &Store,
) -> Result<crate::release_queue::ReleaseQueueSnapshot<P, ()>, DbError> {
    db.read(|sql| tables::release_queue_on::<P>(&sql)).await
}

async fn clear_transfers(db: &Store) -> Result<(), DbError> {
    db.call(tables::clear_transfers_on).await
}

/// A release beside the fixtures' own.
const RELEASE_C: &str = "3c4c2e9a-7f0b-4b8e-8d2a-5d6a1f0e9b21";

/// A store whose library holds the releases the tests queue: the queues take
/// only releases the library holds.
async fn library_of_releases() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    [RELEASE_B, RELEASE_C, RELEASE_Z]
        .into_iter()
        .fold(person_album_release(), |library, release| library.release(ALBUM_A, release))
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

fn download(release_id: &str) -> ReleaseQueueEntry<DownloadRequest> {
    ReleaseQueueEntry {
        release_id: release_id.to_string(),
        created_at: 7,
        payload: DownloadRequest::Pin,
    }
}

/// The download queue's entries as the Downloads pane lists them: each
/// release and its phase, in the order queued.
async fn downloads(db: &Store) -> Vec<(String, ReleaseQueueState<()>)> {
    release_queue::<DownloadRequest>(db)
        .await
        .unwrap()
        .rows
        .into_iter()
        .map(|row| (row.op.release_id, row.op.state))
        .collect()
}

/// An entry is a row of its queue's table, kept in the order queued; a
/// release already queued is not queued again.
#[tokio::test]
async fn a_queued_release_is_a_row_in_the_order_queued() {
    let (db, _tmp) = library_of_releases().await;
    assert!(enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap());
    assert!(!enqueue_releases(&db, vec![download(RELEASE_A)]).await.unwrap());

    let rows: Vec<String> = db
        .read_rows(DownloadQueueOrderParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.release_id)
        .collect();
    assert_eq!(rows, vec![RELEASE_A.to_string(), RELEASE_B.to_string()]);
    assert_eq!(
        next_queued_release::<DownloadRequest>(&db).await.unwrap(),
        Some(download(RELEASE_A))
    );
}

/// Retrying one release queues only its failed entry; the other failed
/// release stays failed, and a release with no failed entry changes nothing.
#[tokio::test]
async fn retrying_one_release_leaves_the_other_failed() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap();
    for release in [RELEASE_A, RELEASE_B] {
        assert!(fail_queued_release::<DownloadRequest>(&db, release, "refused").await.unwrap());
    }

    assert!(retry_failed_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert!(
        !retry_failed_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap(),
        "a queued entry has not failed"
    );
    assert_eq!(
        downloads(&db).await,
        vec![
            (RELEASE_A.to_string(), ReleaseQueueState::Queued),
            (RELEASE_B.to_string(), ReleaseQueueState::Failed { error: refused("refused") }),
        ]
    );
}

/// The worker's moves: the first queued entry starts, and an active one
/// before any queued; a
/// failure stays listed with its error until retried; a finished entry
/// leaves. A move on an entry no longer there says so.
#[tokio::test]
async fn an_entry_starts_fails_retries_and_finishes() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap();

    assert!(activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert!(
        activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap(),
        "an active entry starts again, as it does after a restart"
    );
    assert_eq!(
        next_queued_release::<DownloadRequest>(&db).await.unwrap(),
        Some(download(RELEASE_A)),
        "the active entry is taken before the queued one"
    );
    assert!(fail_queued_release::<DownloadRequest>(&db, RELEASE_A, "the cloud refused")
        .await
        .unwrap());
    assert_eq!(
        downloads(&db).await,
        vec![
            (
                RELEASE_A.to_string(),
                ReleaseQueueState::Failed { error: refused("the cloud refused") }
            ),
            (RELEASE_B.to_string(), ReleaseQueueState::Queued),
        ]
    );

    assert!(retry_failed_releases::<DownloadRequest>(&db).await.unwrap());
    assert!(!retry_failed_releases::<DownloadRequest>(&db).await.unwrap(), "none failed");
    assert!(activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert!(finish_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert!(
        !finish_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap(),
        "a finished entry is gone"
    );
    assert!(
        !activate_queued_release::<DownloadRequest>(&db, RELEASE_Z).await.unwrap(),
        "a release never queued does not start"
    );
    assert_eq!(downloads(&db).await, vec![(RELEASE_B.to_string(), ReleaseQueueState::Queued)]);
}

/// The schema holds one active entry at most.
#[tokio::test]
async fn a_queue_holds_one_active_entry_at_most() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap();
    activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap();
    let second = activate_queued_release::<DownloadRequest>(&db, RELEASE_B).await;
    assert!(second.is_err(), "a second active entry is refused");
}

/// A paused queue offers nothing to start and keeps its entries; resuming
/// offers the first again.
#[tokio::test]
async fn a_paused_queue_offers_nothing_to_start() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A)]).await.unwrap();
    assert!(!set_release_queue_paused::<DownloadRequest>(&db, true).await.unwrap());
    assert_eq!(next_queued_release::<DownloadRequest>(&db).await.unwrap(), None);
    let queue = release_queue::<DownloadRequest>(&db).await.unwrap();
    assert!(queue.paused);
    assert_eq!(queue.total.queued, 1);
    assert!(set_release_queue_paused::<DownloadRequest>(&db, false).await.unwrap());
    assert_eq!(
        next_queued_release::<DownloadRequest>(&db).await.unwrap(),
        Some(download(RELEASE_A))
    );
}

/// The one file of [`RELEASE_A`], which this imports.
async fn file_of_release_a(db: &Store, tmp: &bae_util::test_files::TestFolder) -> coven::FileId {
    let flac = bae_util::content_type::ContentType::Flac;
    storage_listing::import_file(db, tmp, RELEASE_A, "track.flac", flac).await;
    test_records(db).get_files_for_release(RELEASE_A).await.unwrap()[0].file
}

/// The queued pin of [`RELEASE_A`] starts, and waits for the missing `file`.
async fn wait_for_missing(db: &Store, file: coven::FileId) {
    assert!(activate_queued_release::<DownloadRequest>(db, RELEASE_A).await.unwrap());
    let lost = crate::queued_releases::originals::UnreadOriginal {
        file: file.to_string(),
        problem: coven::OriginalProblem::Missing,
    };
    assert!(db
        .call(move |sql| DownloadRequest::wait_for_original_on(sql, RELEASE_A, &lost))
        .await
        .unwrap());
}

/// A pin that waited for an original is tried again and fails for another
/// reason. It reads as failed with that reason, and the pin behind it is next.
#[tokio::test]
async fn a_pin_that_waited_can_fail_for_another_reason() {
    let (db, tmp) = library_of_releases().await;
    let file = file_of_release_a(&db, &tmp).await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap();
    wait_for_missing(&db, file).await;
    assert!(db.call(|sql| DownloadRequest::try_waiting_on(sql)).await.unwrap());
    assert!(activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());

    let full = refused("disk full");
    let failed = db
        .call(move |sql| tables::fail_active_release_on::<DownloadRequest>(sql, RELEASE_A, &full));
    assert!(failed.await.unwrap());
    assert_eq!(
        downloads(&db).await,
        [
            (RELEASE_A.to_string(), ReleaseQueueState::Failed { error: refused("disk full") }),
            (RELEASE_B.to_string(), ReleaseQueueState::Queued),
        ]
    );
    let next = next_queued_release::<DownloadRequest>(&db).await.unwrap().unwrap();
    assert_eq!(next.release_id, RELEASE_B);
}

/// A pin that waits for an original is tried again, and a pause stops it
/// before the computer answers. The pin goes on waiting for that original, and
/// may be taken again.
#[tokio::test]
async fn a_pin_stopped_while_it_is_tried_again_goes_on_waiting() {
    let (db, tmp) = library_of_releases().await;
    let file = file_of_release_a(&db, &tmp).await;
    enqueue_releases(&db, vec![download(RELEASE_A)]).await.unwrap();
    wait_for_missing(&db, file).await;
    let look = || db.read(|sql| DownloadRequest::next_up_on(&sql));
    let waits = look().await.unwrap();
    assert!(waits.waiting && waits.entry.is_none(), "nothing takes the pin yet");

    assert!(db.call(|sql| DownloadRequest::try_waiting_on(sql)).await.unwrap());
    assert!(activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    set_release_queue_paused::<DownloadRequest>(&db, true).await.unwrap();
    set_release_queue_paused::<DownloadRequest>(&db, false).await.unwrap();
    let stopped = look().await.unwrap();
    assert!(stopped.waiting, "the pin keeps what it waits for");
    assert_eq!(stopped.entry.unwrap().release_id, RELEASE_A);
}

/// Cancelling takes an entry out in any phase.
#[tokio::test]
async fn cancelling_takes_entries_out() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B), download(RELEASE_Z)])
        .await
        .unwrap();
    activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap();
    assert!(cancel_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert!(!cancel_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());
    assert_eq!(
        downloads(&db).await,
        vec![
            (RELEASE_B.to_string(), ReleaseQueueState::Queued),
            (RELEASE_Z.to_string(), ReleaseQueueState::Queued),
        ]
    );
}

/// A row shows its release as the library holds it now; one whose release
/// left the library stays listed with none, to be cancelled.
#[tokio::test]
async fn an_entry_shows_its_release_or_none_once_it_is_gone() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B)]).await.unwrap();
    delete_release(&test_records(&db), RELEASE_B).await;

    let queue = release_queue::<DownloadRequest>(&db).await.unwrap();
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
    insert_file(
        &db,
        &tmp,
        ("6d1a0c52-3f2e-4f0b-8f43-0c6f1c0a7a11", RELEASE_EARLY, "front.jpg", 100),
    )
    .await;
    insert_file(&db, &tmp, ("b7c2e9f4-12d8-4a35-9a60-5e1b8d3c2f22", RELEASE_EARLY, "back.jpg", 20))
        .await;
    enqueue_releases(&db, vec![download(RELEASE_EARLY)]).await.unwrap();

    let queued = release_queue::<DownloadRequest>(&db).await.unwrap();
    assert_eq!((queued.rows[0].op.file_count, queued.rows[0].op.total_size), (2, 120));

    delete_release(&records, RELEASE_EARLY).await;

    let gone = release_queue::<DownloadRequest>(&db).await.unwrap();
    assert_eq!(gone.rows[0].release, None);
    assert_eq!((gone.rows[0].op.file_count, gone.rows[0].op.total_size), (2, 120));
}

/// An export and a save keep what they were queued with, the save's preset
/// whole.
#[tokio::test]
async fn an_output_keeps_its_target_and_preset() {
    let (db, _tmp) = library_of_releases().await;
    let preset = bae_preferences::SaveSettings::default().presets.remove(0);
    let save = ReleaseQueueEntry {
        release_id: RELEASE_A.to_string(),
        created_at: 9,
        payload: OutputRequest {
            target_dir: "/Users/ana/Music/Out".into(),
            kind: OutputKind::Save {
                preset: preset.clone(),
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
    let export = ReleaseQueueEntry {
        release_id: RELEASE_B.to_string(),
        created_at: 10,
        payload: OutputRequest {
            target_dir: "/Users/ana/Music/Copies".into(),
            kind: OutputKind::Export,
        },
    };
    enqueue_releases(&db, vec![save.clone(), export.clone()]).await.unwrap();
    assert_eq!(next_queued_release::<OutputRequest>(&db).await.unwrap(), Some(save.clone()));
    let queue = release_queue::<OutputRequest>(&db).await.unwrap();
    let payloads: Vec<OutputRequest> = queue.rows.into_iter().map(|row| row.op.payload).collect();
    assert_eq!(payloads, vec![save.payload, export.payload]);
    assert!(downloads(&db).await.is_empty(), "an output is not a download");
}

/// The library opens with the download queue as the process left it, entries
/// and pause, and the export and save queue empty and running: the download
/// that was running starts again after a restart, an export does not.
#[tokio::test]
async fn opening_keeps_the_download_queue_and_its_pause() {
    let (db, _tmp) = library_of_releases().await;
    let export = ReleaseQueueEntry {
        release_id: RELEASE_B.to_string(),
        created_at: 8,
        payload: OutputRequest { target_dir: "/Users/ana/Music".into(), kind: OutputKind::Export },
    };
    enqueue_releases(&db, vec![download(RELEASE_A)]).await.unwrap();
    enqueue_releases(&db, vec![export]).await.unwrap();
    assert!(activate_queued_release::<DownloadRequest>(&db, RELEASE_A).await.unwrap());

    // A quit while the download ran.
    clear_transfers(&db).await.unwrap();
    assert_eq!(
        downloads(&db).await,
        vec![(RELEASE_A.to_string(), ReleaseQueueState::Active { progress: () })]
    );
    assert_eq!(
        next_queued_release::<DownloadRequest>(&db).await.unwrap(),
        Some(download(RELEASE_A))
    );
    assert!(release_queue::<OutputRequest>(&db).await.unwrap().rows.is_empty());

    // A quit while both queues were paused.
    set_release_queue_paused::<DownloadRequest>(&db, true).await.unwrap();
    set_release_queue_paused::<OutputRequest>(&db, true).await.unwrap();
    clear_transfers(&db).await.unwrap();
    assert!(release_queue::<DownloadRequest>(&db).await.unwrap().paused);
    assert_eq!(downloads(&db).await.len(), 1);
    assert_eq!(next_queued_release::<DownloadRequest>(&db).await.unwrap(), None, "paused");
    assert!(!release_queue::<OutputRequest>(&db).await.unwrap().paused);
    set_release_queue_paused::<DownloadRequest>(&db, false).await.unwrap();
    assert_eq!(
        next_queued_release::<DownloadRequest>(&db).await.unwrap(),
        Some(download(RELEASE_A))
    );
}

/// What a worker looks at before each entry is one statement: the entry it
/// takes next and, for the download queue, the way to storage.
#[tokio::test]
async fn the_worker_s_next_look_is_one_statement() {
    let (db, _tmp) = library_of_releases().await;
    enqueue_releases(&db, vec![download(RELEASE_A)]).await.unwrap();

    let counter = db.track_work_for_test().await.unwrap();
    let next = next_queued_release::<DownloadRequest>(&db).await.unwrap();
    assert_eq!(counter.take().app_read_statements, 1);
    assert_eq!(next, Some(download(RELEASE_A)));

    assert_eq!(next_queued_release::<OutputRequest>(&db).await.unwrap(), None);
    assert_eq!(counter.take().app_read_statements, 1);
}

/// Queueing leaves out a release the library lacks, and names it.
#[cfg(desktop)]
#[tokio::test]
async fn queueing_names_a_release_the_library_lacks() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    person_album_release().write(&test_records(&db)).await;
    let entries = vec![download(RELEASE_B), download(RELEASE_A)];

    let queued = db.call(move |sql| tables::enqueue_held_releases_on(sql, entries)).await.unwrap();

    assert!(queued.added);
    assert_eq!(queued.missing, [RELEASE_B.to_string()]);
    assert_eq!(downloads(&db).await.len(), 1);
}

/// The worker's lookups use the table's keys.
#[tokio::test]
async fn the_queue_lookups_are_planned_on_their_keys() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let plan = bae_store::test_fixtures::query_plan::query_plan(
        &db,
        crate::queued_releases::rows::NextDownloadParams {},
    )
    .await
    .join("\n");
    assert!(
        plan.contains("USING INDEX sqlite_autoindex_download_queue_1 (release_id=?)"),
        "{plan}"
    );
}

/// The download batch's rows, each a release and its kind, in kind order.
async fn download_batch(db: &Store) -> Vec<(String, String)> {
    let rows = db.read_rows(DownloadBatchRowsParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.kind, row.release_id)).collect()
}

fn batched(kind: &str, release_id: &str) -> (String, String) {
    (kind.to_string(), release_id.to_string())
}

/// Each kind's batch holds every release queued as that kind until none of
/// that kind waits or downloads: a finished pin and a cancelled one stay in
/// the pin batch while another pin waits, and it empties once the last one
/// leaves, the move-to-this-device's batch staying as it was. A failure ends the batch
/// only when no entry of its kind waits, and a retry starts it again.
#[tokio::test]
async fn the_download_batch_holds_each_kind_until_it_has_none_waiting() {
    let (db, _tmp) = library_of_releases().await;
    let move_to_this_device = ReleaseQueueEntry {
        release_id: RELEASE_Z.to_string(),
        created_at: 8,
        payload: DownloadRequest::MoveToThisDevice { target_dir: "/Users/ana/Music".into() },
    };
    enqueue_releases(&db, vec![download(RELEASE_A), download(RELEASE_B), download(RELEASE_C)])
        .await
        .unwrap();
    enqueue_releases(&db, vec![move_to_this_device]).await.unwrap();
    let everything = vec![
        batched("move_to_this_device", RELEASE_Z),
        batched("pin", RELEASE_A),
        batched("pin", RELEASE_C),
        batched("pin", RELEASE_B),
    ];
    assert_eq!(download_batch(&db).await, everything);

    db.call(|sql| tables::worker_moves::activate_on::<DownloadRequest>(sql, RELEASE_A))
        .await
        .unwrap();
    assert!(db
        .call(|sql| tables::worker_moves::finish_on::<DownloadRequest>(sql, RELEASE_A))
        .await
        .unwrap());
    assert!(cancel_queued_release::<DownloadRequest>(&db, RELEASE_B).await.unwrap());
    assert_eq!(download_batch(&db).await, everything, "a pin still waits");

    assert!(fail_queued_release::<DownloadRequest>(&db, RELEASE_C, "refused").await.unwrap());
    assert_eq!(
        download_batch(&db).await,
        vec![batched("move_to_this_device", RELEASE_Z)],
        "no pin waits or downloads: the pin batch is over"
    );

    assert!(retry_failed_release::<DownloadRequest>(&db, RELEASE_C).await.unwrap());
    assert_eq!(
        download_batch(&db).await,
        vec![batched("move_to_this_device", RELEASE_Z), batched("pin", RELEASE_C)],
        "the retried pin starts a new batch"
    );
    assert!(cancel_queued_release::<DownloadRequest>(&db, RELEASE_Z).await.unwrap());
    assert_eq!(download_batch(&db).await, vec![batched("pin", RELEASE_C)]);
}
