//! The transfer queues' tables: `download_queue` and `output_queue`, each
//! entry a release in the order queued with its phase, and whether each queue
//! is paused (`release_queues`), as functions over coven's SQL contexts. The
//! queue owners ([`crate::QueuedReleases`]) are the only writers; the panes,
//! the detail views and the sync activity read the same tables through live
//! queries, whose statements are in `rows` and in the apps' reads.
//!
//! Its tables are `tables.sql`, and the statements that write them are in
//! `writes`.

use super::originals::UnreadOriginal;
use super::rows;
use super::writes::{self, QueueWrites};
use crate::download_entry::DownloadKind;
use crate::download_snapshot::DownloadRequest;
use crate::output_snapshot::{OutputKind, OutputRequest};
#[cfg(any(desktop, test, feature = "test-utils"))]
use crate::release_queue::ReleaseQueueCounts;
#[cfg(desktop)]
use crate::release_queue::ReleaseQueueEntry;
#[cfg(any(desktop, test, feature = "test-utils"))]
use crate::release_queue::ReleaseQueueRow;
#[cfg(any(desktop, test, feature = "test-utils"))]
use crate::release_queue::ReleaseQueueSnapshot;
use bae_diagnostics::UiError;
use bae_store::{DbError, Store, WriteStatements};
use bae_store::{ReadContext, WriteContext};

/// What a queue's entries carry beyond their release, and how the queue reads
/// and writes its table.
pub trait QueuedPayload: QueueWrites + Clone + PartialEq + Send + Sync + 'static {
    /// The queue's row in `release_queues`.
    const QUEUE: &'static str;
    /// Whether an entry keeps its place in the queue, to go on by itself, when
    /// the computer that keeps the library stops answering as its work runs.
    /// The work of a queue that doesn't fails, and the person tries it again.
    const WAITS_FOR_COMPUTER: bool;
    /// What a look at the queue sees of the way to the library's storage:
    /// coven's word on it for a queue whose entries need it, nothing for the
    /// others.
    type Way: Send + 'static;
    /// The entry the worker takes next, unless the queue is paused or, for a
    /// queue that needs storage, coven says the device has no network or the
    /// computer that keeps the library does not answer: the active entry if
    /// there is one, else the first queued. An active entry is one the worker
    /// took and has not ended, so after a restart it is taken first. Beside
    /// it, what the look saw of the way to storage.
    #[doc(hidden)]
    fn next_up_on(sql: &ReadContext<'_>) -> Result<rows::NextUp<Self>, DbError>;
    /// Resolves once the way to storage may let an entry go that it held back
    /// from the look that saw `seen`; never for a queue that needs no storage.
    #[doc(hidden)]
    fn way_changed_from(
        store: &Store,
        seen: Self::Way,
    ) -> impl std::future::Future<Output = ()> + Send;
    /// How many entries the queue holds in each phase, and what holds it
    /// back.
    #[cfg(any(test, feature = "test-utils"))]
    fn counts_on(sql: &ReadContext<'_>) -> Result<ReleaseQueueCounts, DbError>;
    /// Every entry of the queue, in the order queued, each beside its
    /// release.
    #[cfg(any(test, feature = "test-utils"))]
    fn rows_on(sql: &ReadContext<'_>) -> Result<Vec<ReleaseQueueRow<Self, ()>>, DbError>;
    /// Follow every entry of the queue and its counts, read on one snapshot.
    #[cfg(any(test, feature = "test-utils"))]
    fn subscribe_queue(store: &Store) -> coven::LiveQuery<ReleaseQueueSnapshot<Self, ()>, DbError>;
    /// What cancelling `release_id`'s entry does in the write that takes it
    /// out of the queue, before it goes.
    fn cancelling_in(_sql: &WriteContext<'_>, _release_id: &str) -> Result<(), DbError> {
        Ok(())
    }
    /// Have the active entry, whose work couldn't read `original`, wait for it
    /// in its place; `false` when it can't, and its failure fails it. An entry
    /// of a queue that lets none wait fails.
    #[doc(hidden)]
    fn wait_for_original_on(
        _sql: &WriteContext<'_>,
        _release_id: &str,
        _original: &UnreadOriginal,
    ) -> Result<bool, DbError> {
        Ok(false)
    }
    /// Let the worker take each entry that waits for an original, to try it
    /// again; `true` when any did that it could not take before.
    #[doc(hidden)]
    fn try_waiting_on(_sql: &WriteContext<'_>) -> Result<bool, DbError> {
        Ok(false)
    }
    /// Whether the queue's entry for `release_id` still does what `self` says,
    /// asked in the write that starts it. An entry of this queue that keeps
    /// what it does as long as it is queued needs no look.
    #[doc(hidden)]
    fn still_queued_on(&self, _sql: &WriteContext<'_>, _release_id: &str) -> Result<bool, DbError> {
        Ok(true)
    }
}

/// A download carries what it does: a pin nothing more, a move-to-this-device its
/// folder.
impl QueuedPayload for DownloadRequest {
    const QUEUE: &'static str = "download";
    const WAITS_FOR_COMPUTER: bool = true;
    type Way = bae_store::network::StorageInReach;

    fn next_up_on(sql: &ReadContext<'_>) -> Result<rows::NextUp<Self>, DbError> {
        rows::next_download_on(sql)
    }

    fn way_changed_from(
        store: &Store,
        seen: bae_store::network::StorageInReach,
    ) -> impl std::future::Future<Output = ()> + Send {
        super::way_changed_from(store, seen)
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn counts_on(sql: &ReadContext<'_>) -> Result<ReleaseQueueCounts, DbError> {
        rows::download_counts_on(sql)
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn rows_on(sql: &ReadContext<'_>) -> Result<Vec<ReleaseQueueRow<Self, ()>>, DbError> {
        rows::download_rows_on(sql)
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn subscribe_queue(store: &Store) -> coven::LiveQuery<ReleaseQueueSnapshot<Self, ()>, DbError> {
        let reads =
            coven::Both(rows::DownloadQueueEntriesParams {}, rows::DownloadQueueTotalsParams {});
        store.subscribe(reads).process(|(entries, counts)| {
            let counts = bae_store::exactly_one::<rows::DownloadQueueTotalsParams, _>(counts)?;
            let counts = rows::download_counts_of(counts)?;
            Ok(queue_snapshot(rows::download_rows_of(entries)?, counts))
        })
    }

    /// Cancelling a pin removes what it downloaded: the release's files
    /// leave this device in the write that takes the entry out, the partial
    /// download a stopped pin keeps among them. A move-to-this-device's cancel leaves
    /// the files as they are.
    fn cancelling_in(sql: &WriteContext<'_>, release_id: &str) -> Result<(), DbError> {
        let statement = QueuedDownloadKindParams { release: release_id.to_string() };
        let kind = bae_store::statement_optional(sql, &statement)?.map(|row| row.kind);
        if kind.as_deref() == Some("pin") {
            crate::storage_moves::unpin_files_on(sql, release_id)?;
        }
        Ok(())
    }

    fn wait_for_original_on(
        sql: &WriteContext<'_>,
        release_id: &str,
        original: &UnreadOriginal,
    ) -> Result<bool, DbError> {
        let waits = writes::WaitForOriginalParams {
            release: release_id,
            file: &original.file,
            problem: bae_store::original_problem::name(original.problem),
        };
        Ok(sql.run(&waits)? > 0)
    }

    fn try_waiting_on(sql: &WriteContext<'_>) -> Result<bool, DbError> {
        Ok(sql.run(&writes::TryWaitingDownloadsParams {})? > 0)
    }

    /// A move-to-this-device takes a waiting pin's place, so a pin the worker
    /// picked before that write must not start.
    fn still_queued_on(&self, sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
        let statement = QueuedDownloadKindParams { release: release_id.to_string() };
        let kind = bae_store::statement_optional(sql, &statement)?.map(|row| row.kind);
        let picked = match self {
            Self::Pin => "pin",
            #[cfg(desktop)]
            Self::MoveToThisDevice { .. } => "move_to_this_device",
        };
        Ok(kind.as_deref() == Some(picked))
    }
}

/// An output carries its target folder and what it writes there, a save its
/// preset and filename and folder name patterns whole.
impl QueuedPayload for OutputRequest {
    const QUEUE: &'static str = "output";
    const WAITS_FOR_COMPUTER: bool = false;
    type Way = ();

    fn next_up_on(sql: &ReadContext<'_>) -> Result<rows::NextUp<Self>, DbError> {
        rows::next_output_on(sql)
    }

    fn way_changed_from(_store: &Store, _seen: ()) -> impl std::future::Future<Output = ()> + Send {
        std::future::pending()
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn counts_on(sql: &ReadContext<'_>) -> Result<ReleaseQueueCounts, DbError> {
        rows::output_counts_on(sql)
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn rows_on(sql: &ReadContext<'_>) -> Result<Vec<ReleaseQueueRow<Self, ()>>, DbError> {
        rows::output_rows_on(sql)
    }

    #[cfg(any(test, feature = "test-utils"))]
    fn subscribe_queue(store: &Store) -> coven::LiveQuery<ReleaseQueueSnapshot<Self, ()>, DbError> {
        let reads =
            coven::Both(rows::OutputQueueEntriesParams {}, rows::OutputQueueTotalsParams {});
        store.subscribe(reads).process(|(entries, counts)| {
            let counts = bae_store::exactly_one::<rows::OutputQueueTotalsParams, _>(counts)?;
            Ok(queue_snapshot(rows::output_rows_of(entries)?, rows::output_counts_of(counts)))
        })
    }
}

/// What a download does, from its stored `kind` and folder, or what of them
/// no writer here stores together.
pub(super) fn download_request(
    kind: DownloadKind,
    target_dir: Option<std::path::PathBuf>,
) -> Result<DownloadRequest, String> {
    match (kind, target_dir) {
        (DownloadKind::Pin, None) => Ok(DownloadRequest::Pin),
        #[cfg(desktop)]
        (DownloadKind::MoveToThisDevice, Some(target_dir)) => {
            Ok(DownloadRequest::MoveToThisDevice { target_dir })
        }
        (kind, target_dir) => Err(format!("download kind {kind:?} with folder {target_dir:?}")),
    }
}

/// What an output writes and where, from its stored folder, `kind`, and the
/// preset, filename pattern, folder pattern and extras a save stores, in that
/// order.
pub(super) fn output_request(
    target_dir: std::path::PathBuf,
    kind: &str,
    save: [Option<String>; 4],
) -> Result<OutputRequest, String> {
    let refused =
        |what: &str, json: &str, error: serde_json::Error| format!("save {what} {json}: {error}");
    let kind = match (kind, save) {
        ("export", [None, None, None, None]) => OutputKind::Export,
        ("save", [Some(preset), Some(filename_pattern), Some(folder_pattern), Some(extras)]) => {
            OutputKind::Save {
                preset: serde_json::from_str(&preset)
                    .map_err(|error| refused("preset", &preset, error))?,
                filename_pattern: serde_json::from_str(&filename_pattern)
                    .map_err(|error| refused("filename pattern", &filename_pattern, error))?,
                folder_pattern: serde_json::from_str(&folder_pattern)
                    .map_err(|error| refused("folder pattern", &folder_pattern, error))?,
                extras: serde_json::from_str(&extras)
                    .map_err(|error| refused("extras", &extras, error))?,
            }
        }
        (kind, [preset, filename_pattern, folder_pattern, extras]) => {
            return Err(format!(
                "output kind {kind:?} with preset {preset:?}, filename pattern \
                 {filename_pattern:?}, folder pattern {folder_pattern:?} and extras {extras:?}"
            ))
        }
    };
    Ok(OutputRequest { target_dir, kind })
}

#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn release_queue_on<P: QueuedPayload>(
    sql: &ReadContext<'_>,
) -> Result<ReleaseQueueSnapshot<P, ()>, DbError> {
    Ok(queue_snapshot(P::rows_on(sql)?, P::counts_on(sql)?))
}

/// Every entry of the export and save queue beside its counts.
#[cfg(desktop)]
pub(crate) fn output_queue_on(
    sql: &ReadContext<'_>,
) -> Result<ReleaseQueueSnapshot<OutputRequest, ()>, DbError> {
    Ok(queue_snapshot(rows::output_rows_on(sql)?, rows::output_counts_on(sql)?))
}

/// The queue that holds `rows` and whose counts are `counts`.
#[cfg(any(desktop, test, feature = "test-utils"))]
fn queue_snapshot<P>(
    rows: Vec<ReleaseQueueRow<P, ()>>,
    counts: ReleaseQueueCounts,
) -> ReleaseQueueSnapshot<P, ()> {
    let paused = counts.paused();
    ReleaseQueueSnapshot { rows, total: counts.total, paused }
}

/// Queue `entries` in order, passing over a release already in the queue or
/// one the library doesn't hold; `true` when any went in.
#[cfg(desktop)]
pub(crate) fn enqueue_releases_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    entries: &[ReleaseQueueEntry<P>],
) -> Result<bool, DbError> {
    let mut added = false;
    for entry in entries {
        added |= P::insert_on(sql, entry)? > 0;
    }
    Ok(added)
}

/// Queue each of `entries` whose release the library holds, in order, in one
/// write that decides which: it passes over a release already in the queue,
/// and names each one the library no longer holds.
#[cfg(desktop)]
pub(crate) fn enqueue_held_releases_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    entries: Vec<ReleaseQueueEntry<P>>,
) -> Result<ReleasesQueued, DbError> {
    let release_ids =
        serde_json::Value::from_iter(entries.iter().map(|entry| entry.release_id.as_str()))
            .to_string();
    let missing = missing_releases_on(sql, &release_ids)?;
    let held: Vec<_> =
        entries.into_iter().filter(|entry| !missing.contains(&entry.release_id)).collect();
    Ok(ReleasesQueued { added: enqueue_releases_on(sql, &held)?, missing })
}

/// What one write queueing releases did.
#[derive(Debug, PartialEq, Eq)]
pub struct ReleasesQueued {
    /// Whether the write added any release or queued one again.
    pub added: bool,
    /// Each release asked for that the library no longer holds, in the order
    /// asked. Queueing it changed nothing.
    pub missing: Vec<String>,
}

// The kind of the download queue's entry for `release`.
coven::read!(
    QueuedDownloadKind(release: String),
    r#"
    SELECT queued.kind
    FROM download_queue AS queued
    WHERE queued.release_id = :release
"#
);

// The releases of the JSON array `releases` the library no longer holds, in
// the array's order.
coven::read!(
    MissingReleases(releases: String) { release_id: String },
    r#"
    SELECT requested.value AS release_id
    FROM json_each(:releases) AS requested
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
        ON release.release_id = requested.value
    WHERE requested.value IS NOT NULL AND release.release_id IS NULL
    ORDER BY requested.key
"#
);

// Whether the queue `queue` is paused.
coven::read!(
    QueuePaused(queue: String) { paused: bool },
    r#"
    SELECT queues.paused
    FROM release_queues AS queues
    WHERE queues.queue = :queue
"#
);

/// The releases of `release_ids` (a JSON array) the library no longer holds,
/// in the selection's order.
fn missing_releases_on(sql: &WriteContext<'_>, release_ids: &str) -> Result<Vec<String>, DbError> {
    let statement = MissingReleasesParams { releases: release_ids.to_string() };
    Ok(bae_store::statement_rows(sql, &statement)?.into_iter().map(|row| row.release_id).collect())
}

/// Queue to pin, in the order given, each of `release_ids` not wholly pinned
/// on this device, as its storage row says, in one write that decides which.
/// The write skips one queued or downloading, or already pinned, and queues
/// one whose download failed or waits for an original again in its place, as a
/// retry does. The write
/// names each one the library no longer holds. Whether coven pins a release's
/// files is coven's to say when the pin runs: it refuses a file not in the
/// cloud, and the entry fails with its reason.
pub(crate) fn enqueue_pins_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
    created_at: i64,
) -> Result<ReleasesQueued, DbError> {
    let release_ids = serde_json::Value::from(release_ids.to_vec()).to_string();
    let added = sql.run(&writes::QueuePinsParams { created_at, releases: &release_ids })? > 0;
    Ok(ReleasesQueued { added, missing: missing_releases_on(sql, &release_ids)? })
}

/// Start `release_id`'s entry, or start it again when the process that
/// started it ended; `false` when the queue does not hold it, having been
/// cancelled or never queued, or when the queue is paused, a pause having
/// landed after the worker picked the entry.
pub(crate) fn activate_queued_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<bool, DbError> {
    Ok(P::activate_on(sql, release_id)? > 0)
}

/// [`activate_queued_release_on`] for the work the worker picked: `false` also
/// when the release's entry no longer does what `picked` says.
pub(crate) fn activate_picked_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
    picked: &P,
) -> Result<bool, DbError> {
    Ok(picked.still_queued_on(sql, release_id)?
        && activate_queued_release_on::<P>(sql, release_id)?)
}

/// The active entry for `release_id` finished: it leaves the queue.
/// `false` when it had already left, cancelled while it ran.
pub(crate) fn finish_queued_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<bool, DbError> {
    Ok(P::finish_on(sql, release_id)? > 0)
}

/// `release_id`'s entry failed, starting or running: it stays listed
/// with `failure` until retried. `false` when it had already left.
pub(crate) fn fail_queued_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
    failure: &UiError,
) -> Result<bool, DbError> {
    Ok(P::fail_on(sql, release_id, failure)? > 0)
}

/// The running work of `release_id`'s entry failed: it stays listed with
/// `failure` until retried. `false` when the entry is no longer active, having
/// left the queue or gone back to queued when a pause stopped its work.
pub(crate) fn fail_active_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
    failure: &UiError,
) -> Result<bool, DbError> {
    Ok(P::fail_active_on(sql, release_id, failure)? > 0)
}

/// Put the active entry back in its place, to be taken again: the computer
/// that keeps the library stopped answering as its work ran. `false` when no entry is
/// active, this one having left the queue or gone back when a pause stopped
/// its work.
pub(crate) fn requeue_active_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
) -> Result<bool, DbError> {
    Ok(P::requeue_active_on(sql)? > 0)
}

/// Queue again, in its place, every entry that failed or waits for an original;
/// `true` when any did.
pub(crate) fn retry_failed_releases_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
) -> Result<bool, DbError> {
    Ok(P::retry_all_on(sql)? > 0)
}

/// Queue `release_id`'s entry again, in its place, when it failed or waits for
/// an original; `true` when it did.
pub(crate) fn retry_failed_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<bool, DbError> {
    Ok(P::retry_on(sql, release_id)? > 0)
}

/// Pause or resume the queue, saying whether it was paused. Pausing puts the
/// active entry back in its place, to be taken again, since its work is stopped with
/// the pause: resuming starts it again.
pub(crate) fn set_release_queue_paused_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    paused: bool,
) -> Result<bool, DbError> {
    let was =
        bae_store::statement_row(sql, &QueuePausedParams { queue: P::QUEUE.to_string() })?.paused;
    sql.run(&writes::SetQueuePausedParams { queue: P::QUEUE, paused })?;
    if paused {
        P::requeue_active_on(sql)?;
    }
    Ok(was)
}

/// Take `release_id`'s entry out, in any phase, doing what cancelling
/// that kind of entry does in the same write; `false` when the queue does not
/// hold it.
pub(crate) fn cancel_queued_release_on<P: QueuedPayload>(
    sql: &WriteContext<'_>,
    release_id: &str,
) -> Result<bool, DbError> {
    P::cancelling_in(sql, release_id)?;
    Ok(P::delete_on(sql, release_id)? > 0)
}

/// Queue to move to this device into `target_dir`, in the order given, each of
/// `release_ids` that still offers Move to This Device, in one write that
/// decides which, and return them. The move takes the place of the release's
/// waiting or failed entry, ending a pin as cancelling it does. Whether coven
/// moves a release's files is coven's to say when the move runs: it refuses a
/// file not in the cloud, and the entry fails with its reason.
#[cfg(desktop)]
pub(crate) fn enqueue_moves_to_this_device_on(
    sql: &WriteContext<'_>,
    release_ids: &[String],
    target_dir: &std::path::Path,
    created_at: i64,
) -> Result<Vec<String>, DbError> {
    let offered = crate::storage_actions::offering_on(
        sql,
        release_ids,
        bae_types::release_storage::ReleaseStorageAction::MoveToThisDevice,
    )?;
    for release_id in &offered {
        queue_move_to_this_device_on(sql, release_id, target_dir, created_at)?;
    }
    Ok(offered)
}

/// Queue `release_id`, which offers it, to move to this device into
/// `target_dir`, in place of its waiting or failed entry.
#[cfg(desktop)]
fn queue_move_to_this_device_on(
    sql: &WriteContext<'_>,
    release_id: &str,
    target_dir: &std::path::Path,
    created_at: i64,
) -> Result<(), DbError> {
    DownloadRequest::cancelling_in(sql, release_id)?;
    sql.run(&writes::QueueMoveToThisDeviceParams {
        created_at,
        release: release_id,
        target_dir: coven::path_bytes(target_dir),
    })?;
    Ok(())
}

/// Empty the export and save queue and let it run: what the library opens
/// with, since it does not outlive the process that ran it. The download
/// queue and its pause are kept, as coven's upload pause is: the entry that
/// was downloading runs again, and so does each that waits for an original.
pub fn clear_transfers_on(sql: &WriteContext<'_>) -> Result<(), DbError> {
    sql.run(&writes::ClearOutputQueueParams {})?;
    sql.run(&writes::SetQueuePausedParams { queue: OutputRequest::QUEUE, paused: false })?;
    DownloadRequest::try_waiting_on(sql)?;
    Ok(())
}

/// The worker's moves of a queue's entries, for a test that moves entries in
/// the table without a worker running them.
#[cfg(any(test, feature = "test-utils"))]
pub mod worker_moves {
    use super::*;

    /// Start `release_id`'s entry, as the worker does once its task runs. An
    /// entry starts only on a running queue, so the queue is resumed in the
    /// same write, and no worker is woken: one parked on the paused queue
    /// stays parked, leaving the entry to the test, until the network
    /// changes. A test that changes the network has the worker run the entry
    /// instead.
    pub fn activate_on<P: QueuedPayload>(
        sql: &WriteContext<'_>,
        release_id: &str,
    ) -> Result<bool, DbError> {
        set_release_queue_paused_on::<P>(sql, false)?;
        activate_queued_release_on::<P>(sql, release_id)
    }

    /// The handle a worker gives the operation running `release_id`'s entry,
    /// for a test that runs the operation without a worker.
    pub fn active_entry<P: QueuedPayload>(release_id: &str) -> crate::ActiveEntry<P> {
        crate::queued_releases::ActiveEntry::new(release_id)
    }

    /// Queue `release_id` to move to this device into `target_dir`, for a test
    /// whose library has no cloud storage, where no release offers the move.
    #[cfg(desktop)]
    pub fn queue_move_to_this_device_on(
        sql: &WriteContext<'_>,
        release_id: &str,
        target_dir: &std::path::Path,
        created_at: i64,
    ) -> Result<(), DbError> {
        super::queue_move_to_this_device_on(sql, release_id, target_dir, created_at)
    }

    /// Finish `release_id`'s active entry, as the worker does on success.
    pub fn finish_on<P: QueuedPayload>(
        sql: &WriteContext<'_>,
        release_id: &str,
    ) -> Result<bool, DbError> {
        finish_queued_release_on::<P>(sql, release_id)
    }

    /// Fail `release_id`'s entry with `failure`, as the worker does on failure.
    pub fn fail_on<P: QueuedPayload>(
        sql: &WriteContext<'_>,
        release_id: &str,
        failure: &UiError,
    ) -> Result<bool, DbError> {
        fail_queued_release_on::<P>(sql, release_id, failure)
    }

    /// Fail `release_id`'s active entry with `failure`, as the worker does
    /// when the work it started fails.
    pub fn fail_active_on<P: QueuedPayload>(
        sql: &WriteContext<'_>,
        release_id: &str,
        failure: &UiError,
    ) -> Result<bool, DbError> {
        fail_active_release_on::<P>(sql, release_id, failure)
    }

    /// Have `release_id`'s active pin wait for the original of the coven file
    /// `file`, as the worker does when the computer that keeps the library
    /// can't read it.
    pub fn wait_for_original_on(
        sql: &WriteContext<'_>,
        release_id: &str,
        file: coven::FileId,
        problem: coven::OriginalProblem,
    ) -> Result<bool, DbError> {
        let original = UnreadOriginal { file: file.to_string(), problem };
        DownloadRequest::wait_for_original_on(sql, release_id, &original)
    }
}

/// The download queue at the sizes the lists' window costs are measured at.
#[cfg(any(test, feature = "test-utils"))]
pub mod bulk {
    use super::*;

    /// Queue `release_ids` to pin, the first at place `start` and each next
    /// one a place later. No one queues a hundred thousand releases within a
    /// run, so they go in by one set-based statement.
    pub fn queue_downloads_on(
        sql: &WriteContext<'_>,
        start: u64,
        release_ids: &[String],
    ) -> Result<(), DbError> {
        let releases = serde_json::Value::from(release_ids.to_vec()).to_string();
        sql.run(&writes::QueueDownloadsAtPlacesParams {
            start: bae_store::query::to_i64(start, "download_queue.position")?,
            releases: &releases,
        })?;
        Ok(())
    }
}

// The download queue's releases, in the order queued.
#[cfg(test)]
coven::read!(
    DownloadQueueOrder,
    r#"
    SELECT queued.release_id
    FROM download_queue AS queued
    ORDER BY queued.position
"#
);

// The download batch's rows, each a release and its kind, in kind order.
#[cfg(test)]
coven::read!(
    DownloadBatchRows,
    r#"
    SELECT batch.kind, batch.release_id
    FROM download_batch AS batch
    ORDER BY batch.kind, batch.release_id
"#
);

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
