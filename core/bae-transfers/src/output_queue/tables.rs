//! The export and save queue's tables: `output_queue`, each entry a release
//! in the order queued with its phase, and whether the queue is paused
//! (`output_queue_pause`), as functions over coven's write context. The
//! queue's owner ([`crate::Outputs`]) is the only writer; the panes and the
//! sync activity read the same tables through live queries, whose statements
//! are in `output_rows` and in the apps' reads.
//!
//! Its tables are `tables.sql`.

use crate::output_snapshot::{OutputEntry, OutputKind, OutputRequest};
use bae_diagnostics::{category_column, UiError};
use bae_store::{DbError, WriteContext, WriteStatements};

coven::write!(
    InsertOutput(
        release: &'p str,
        created_at: i64,
        target_dir: Vec<u8>,
        kind: &'static str,
        preset: Option<String>,
        filename_pattern: Option<String>,
        folder_pattern: Option<String>,
        extras: Option<String>,
    ),
    r#"
    INSERT INTO output_queue
        (release_id, created_at, target_dir, kind, preset, filename_pattern, folder_pattern,
         extras, file_count, total_size, state)
    SELECT :release, :created_at, :target_dir, :kind, :preset, :filename_pattern, :folder_pattern,
           :extras, storage.file_count, storage.total_size, 'queued'
    FROM @bae_records::release_storage::ReleaseStorage AS storage
    WHERE storage.release_id = :release
    ON CONFLICT (release_id) DO NOTHING
"#
);

coven::write!(
    ActivateOutput(release: &'p str),
    r#"
    UPDATE output_queue SET state = 'active'
    WHERE release_id = :release AND state IN ('queued', 'active')
      AND NOT (SELECT pause.paused FROM output_queue_pause AS pause)
"#
);

coven::write!(
    FinishOutput(release: &'p str),
    r#"DELETE FROM output_queue WHERE release_id = :release AND state = 'active'"#
);

coven::write!(
    FailOutput(release: &'p str, category: String, error: &'p str),
    r#"
    UPDATE output_queue SET state = 'failed', category = :category, error = :error
    WHERE release_id = :release AND state = 'active'
"#
);

coven::write!(
    RequeueActiveOutput,
    r#"UPDATE output_queue SET state = 'queued' WHERE state = 'active'"#
);

coven::write!(
    DeleteOutput(release: &'p str),
    r#"DELETE FROM output_queue WHERE release_id = :release"#
);

coven::write!(SetOutputsPaused(paused: bool), r#"UPDATE output_queue_pause SET paused = :paused"#);

coven::write!(ClearOutputQueue, r#"DELETE FROM output_queue"#);

// Whether the queue is paused.
coven::read!(
    OutputsPaused { paused: bool },
    r#"SELECT pause.paused FROM output_queue_pause AS pause"#
);

// Whether the library has the release.
coven::read!(
    LibraryHasRelease(release: String) { held: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM @bae_records::records::fragments::ReleaseAlbum AS release
                   WHERE release.release_id = :release) AS held
"#
);

/// What the write that queues an entry did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryQueued {
    /// The entry went in.
    Added,
    /// The release is in the queue already, and its entry stays as it was.
    AlreadyQueued,
    /// The library no longer has the release, so nothing went in.
    NoRelease,
}

/// What a failed entry's `category` and `error` columns store of `failure`.
fn failure_columns(failure: &UiError) -> (String, &str) {
    let UiError::Diagnostic { category, detail, .. } = failure;
    (category_column(category.clone()), detail)
}

/// Queue `entry`, unless its release is in the queue already or the library no
/// longer has it. The statement copies the file count and total size from the
/// release's storage row, so the entry keeps both after the library deletes the
/// release.
pub(crate) fn enqueue_on(
    sql: &WriteContext<'_>,
    entry: &OutputEntry,
) -> Result<EntryQueued, DbError> {
    let OutputRequest { target_dir, kind } = &entry.request;
    let (kind, preset, filename_pattern, folder_pattern, extras) =
        match kind {
            OutputKind::Export => ("export", None, None, None, None),
            OutputKind::Save { preset, filename_pattern, folder_pattern, extras } => (
                "save",
                Some(serde_json::to_string(preset).map_err(|error| {
                    DbError::encode(format!("save preset {}", preset.id), error)
                })?),
                Some(serde_json::to_string(filename_pattern).map_err(|error| {
                    DbError::encode(format!("save filename pattern of {}", preset.id), error)
                })?),
                Some(serde_json::to_string(folder_pattern).map_err(|error| {
                    DbError::encode(format!("save folder pattern of {}", preset.id), error)
                })?),
                Some(serde_json::to_string(extras).map_err(|error| {
                    DbError::encode(format!("save extras of {}", preset.id), error)
                })?),
            ),
        };
    let inserted = sql.run(&InsertOutputParams {
        release: &entry.release_id,
        created_at: entry.created_at,
        target_dir: coven::path_bytes(target_dir),
        kind,
        preset,
        filename_pattern,
        folder_pattern,
        extras,
    })?;
    if inserted > 0 {
        return Ok(EntryQueued::Added);
    }
    let release = LibraryHasReleaseParams { release: entry.release_id.clone() };
    Ok(if bae_store::statement_row(sql, &release)?.held {
        EntryQueued::AlreadyQueued
    } else {
        EntryQueued::NoRelease
    })
}

/// Start `release_id`'s entry, or start it again when the process that
/// started it ended; `false` when the queue does not hold it, having been
/// cancelled or never queued, or when the queue is paused, a pause having
/// landed after the worker picked the entry.
pub(crate) fn activate_on(sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
    Ok(sql.run(&ActivateOutputParams { release: release_id })? > 0)
}

/// The active entry for `release_id` finished: it leaves the queue.
/// `false` when it had already left, cancelled while it ran.
pub(crate) fn finish_on(sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
    Ok(sql.run(&FinishOutputParams { release: release_id })? > 0)
}

/// The running work of `release_id`'s entry failed: it stays listed with
/// `failure` until the person cancels it. `false` when the entry is no longer active, having
/// left the queue or gone back to queued when a pause stopped its work.
pub(crate) fn fail_on(
    sql: &WriteContext<'_>,
    release_id: &str,
    failure: &UiError,
) -> Result<bool, DbError> {
    let (category, error) = failure_columns(failure);
    Ok(sql.run(&FailOutputParams { release: release_id, category, error })? > 0)
}

/// Pause or resume the queue, saying whether it was paused. Pausing puts the
/// active entry back in its place, to be taken again, since its work is
/// stopped with the pause: resuming starts it again.
pub(crate) fn set_paused_on(sql: &WriteContext<'_>, paused: bool) -> Result<bool, DbError> {
    let was = bae_store::statement_row(sql, &OutputsPausedParams {})?.paused;
    sql.run(&SetOutputsPausedParams { paused })?;
    if paused {
        sql.run(&RequeueActiveOutputParams {})?;
    }
    Ok(was)
}

/// Take `release_id`'s entry out, in any phase; `false` when the queue does
/// not hold it.
pub(crate) fn cancel_on(sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
    Ok(sql.run(&DeleteOutputParams { release: release_id })? > 0)
}

/// Empty the queue and let it run: what the library opens with, since it does
/// not outlive the process that ran it.
pub fn clear_outputs_on(sql: &WriteContext<'_>) -> Result<(), DbError> {
    sql.run(&ClearOutputQueueParams {})?;
    sql.run(&SetOutputsPausedParams { paused: false })?;
    Ok(())
}

/// The worker's moves of the queue's entries, for a test that moves entries in
/// the table without a worker running them.
#[cfg(any(test, feature = "test-utils"))]
pub mod worker_moves {
    use super::*;

    /// Start `release_id`'s entry, as the worker does once its task runs. An
    /// entry starts only on a running queue, so the queue is resumed in the
    /// same write, and no worker is woken: one parked on the paused queue
    /// stays parked, leaving the entry to the test.
    pub fn activate_on(sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
        set_paused_on(sql, false)?;
        super::activate_on(sql, release_id)
    }

    /// Finish `release_id`'s active entry, as the worker does on success.
    pub fn finish_on(sql: &WriteContext<'_>, release_id: &str) -> Result<bool, DbError> {
        super::finish_on(sql, release_id)
    }

    /// Fail `release_id`'s active entry with `failure`, as the worker does
    /// when the work it started fails.
    pub fn fail_on(
        sql: &WriteContext<'_>,
        release_id: &str,
        failure: &UiError,
    ) -> Result<bool, DbError> {
        super::fail_on(sql, release_id, failure)
    }
}

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
