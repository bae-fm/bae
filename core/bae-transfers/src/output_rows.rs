//! The export and save queue's read fragments and the reads they compose:
//! each entry's row beside its release's album title, and how many entries the
//! queue has in each phase.

#[cfg(desktop)]
use crate::output_snapshot::{
    OutputEntry, OutputKind, OutputOp, OutputPhaseRow, OutputPhaseSnapshot, OutputRequest,
    OutputRow,
};
use crate::output_snapshot::{OutputPhase, OutputStep};
use crate::release_queue::QueuedRelease;
#[cfg(desktop)]
use crate::release_queue::ReleaseQueueProgress;
use bae_diagnostics::{category_of, UiError};
use bae_records::records::fragments::{AlbumTitle, ReleaseAlbum};
use bae_store::DbError;
#[cfg(desktop)]
use bae_store::ReadContext;

// Each entry of the export and save queue, with its place in the order queued.
coven::fragment!(
    OutputQueueRow complete { file_count: u64, total_size: u64 },
    r#"
    SELECT kept.position, kept.release_id, kept.created_at, kept.file_count, kept.total_size,
           kept.state, kept.category, kept.error, kept.target_dir, kept.kind, kept.preset,
           kept.filename_pattern, kept.folder_pattern, kept.extras
    FROM output_queue AS kept
"#
);

// How many entries of the export and save queue are in each phase.
#[cfg(desktop)]
coven::fragment!(
    OutputQueueTally { queued: sql, active: sql, failed: sql },
    r#"
    SELECT COUNT(*) FILTER (WHERE kept.state = 'queued') AS queued,
           COUNT(*) FILTER (WHERE kept.state = 'active') AS active,
           COUNT(*) FILTER (WHERE kept.state = 'failed') AS failed
    FROM output_queue AS kept
"#
);

// The entry the export and save worker takes next, unless the queue is paused:
// the active entry if there is one, else the first queued. An active entry is
// one the worker took and has not ended.
#[cfg(desktop)]
coven::read!(
    NextOutput,
    r#"
    SELECT entry.*
    FROM @crate::output_rows::OutputQueueRow AS entry
    WHERE entry.release_id = (
        SELECT waiting.release_id FROM output_queue AS waiting
        WHERE waiting.state IN ('active', 'queued')
          AND NOT (SELECT pause.paused FROM output_queue_pause AS pause)
        ORDER BY waiting.state = 'active' DESC, waiting.position LIMIT 1)
"#
);

// The export and save queue's counts and its pause.
#[cfg(desktop)]
coven::read!(
    OutputQueueTotals { queued: u32, active: u32, failed: u32, paused: bool },
    r#"
    SELECT tally.queued, tally.active, tally.failed, pause.paused
    FROM @crate::output_rows::OutputQueueTally AS tally
    JOIN output_queue_pause AS pause
"#
);

// Every entry of the export and save queue in the order queued, each beside
// its album's title.
#[cfg(desktop)]
coven::read!(
    OutputQueueEntries,
    r#"
    SELECT entry.*, release.*, album.*
    FROM @crate::output_rows::OutputQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON release.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = release.album_id
    ORDER BY entry.position
"#
);

/// The phase of the entry of `release_id` from its stored `state`, `category`
/// and `error`; an error for columns that no writer here stores together.
pub fn entry_phase(
    release_id: &str,
    state: &str,
    category: Option<String>,
    error: Option<String>,
) -> Result<OutputPhase, DbError> {
    match (state, category, error) {
        ("queued", None, None) => Ok(OutputStep::Queued),
        ("active", None, None) => Ok(OutputStep::Active { progress: () }),
        ("failed", Some(category), Some(error)) => {
            let category =
                category_of(&category).map_err(|problem| unreadable_entry(release_id, problem))?;
            Ok(OutputStep::Failed { error: UiError::diagnostic(category, error) })
        }
        (state, category, error) => Err(unreadable_entry(
            release_id,
            format!("queue state {state:?} with category {category:?} and error {error:?}"),
        )),
    }
}

/// What a queue's pane shows of a release: nothing once the library no longer
/// holds it. Every release the library holds is filed under an album it holds.
pub fn queued_release(
    release_id: &str,
    release: Option<ReleaseAlbum>,
    album: Option<AlbumTitle>,
) -> Result<Option<QueuedRelease>, DbError> {
    match (release, album) {
        (None, _) => Ok(None),
        (Some(_), Some(album)) => Ok(Some(QueuedRelease { title: album.into_title() })),
        (Some(_), None) => Err(DbError::unreadable(
            format!("the album of queued release {release_id}"),
            None::<String>,
        )),
    }
}

/// Why the stored entry of `release_id` can't be read.
fn unreadable_entry(release_id: &str, problem: String) -> DbError {
    DbError::unreadable(format!("the queue entry of release {release_id}"), problem)
}

/// The entry the worker takes next, if there is one it may take now.
#[cfg(desktop)]
pub(crate) fn next_output_on(sql: &ReadContext<'_>) -> Result<Option<OutputEntry>, DbError> {
    bae_store::statement_optional(sql, &NextOutputParams {})?
        .map(|row| {
            let entry = row.entry;
            Ok(OutputEntry {
                request: entry.request()?,
                release_id: entry.release_id,
                created_at: entry.created_at,
            })
        })
        .transpose()
}

#[cfg(desktop)]
impl OutputQueueRow {
    /// What the entry writes and where.
    fn request(&self) -> Result<OutputRequest, DbError> {
        let unreadable = |problem| unreadable_entry(&self.release_id, problem);
        let refused = |what: &str, json: &str, error: serde_json::Error| {
            unreadable(format!("save {what} {json}: {error}"))
        };
        let save = [&self.preset, &self.filename_pattern, &self.folder_pattern, &self.extras];
        let kind = match (self.kind.as_str(), save) {
            ("export", [None, None, None, None]) => OutputKind::Export,
            (
                "save",
                [Some(preset), Some(filename_pattern), Some(folder_pattern), Some(extras)],
            ) => OutputKind::Save {
                preset: serde_json::from_str(preset)
                    .map_err(|error| refused("preset", preset, error))?,
                filename_pattern: serde_json::from_str(filename_pattern)
                    .map_err(|error| refused("filename pattern", filename_pattern, error))?,
                folder_pattern: serde_json::from_str(folder_pattern)
                    .map_err(|error| refused("folder pattern", folder_pattern, error))?,
                extras: serde_json::from_str(extras)
                    .map_err(|error| refused("extras", extras, error))?,
            },
            (kind, [preset, filename_pattern, folder_pattern, extras]) => {
                return Err(unreadable(format!(
                    "output kind {kind:?} with preset {preset:?}, filename pattern \
                     {filename_pattern:?}, folder pattern {folder_pattern:?} and extras {extras:?}"
                )))
            }
        };
        let target_dir = bae_store::path_column::decode(self.target_dir.clone())?;
        Ok(OutputRequest { target_dir, kind })
    }

    /// The entry as a reader of the queue shows it, beside its release.
    fn into_row(
        self,
        release: Option<ReleaseAlbum>,
        album: Option<AlbumTitle>,
    ) -> Result<OutputPhaseRow, DbError> {
        let release = queued_release(&self.release_id, release, album)?;
        let request = self.request()?;
        let state = entry_phase(&self.release_id, &self.state, self.category, self.error)?;
        Ok(OutputRow {
            op: OutputOp {
                release_id: self.release_id,
                created_at: self.created_at,
                file_count: self.file_count,
                total_size: self.total_size,
                request,
                state,
            },
            release,
        })
    }
}

/// Every entry of the export and save queue beside its counts.
#[cfg(desktop)]
pub(crate) fn output_queue_on(sql: &ReadContext<'_>) -> Result<OutputPhaseSnapshot, DbError> {
    let entries = bae_store::statement_rows(sql, &OutputQueueEntriesParams {})?;
    output_queue_of(entries, bae_store::statement_row(sql, &OutputQueueTotalsParams {})?)
}

/// The queue as its reads returned it.
#[cfg(desktop)]
fn output_queue_of(
    entries: Vec<OutputQueueEntriesRow>,
    totals: OutputQueueTotalsRow,
) -> Result<OutputPhaseSnapshot, DbError> {
    let OutputQueueTotalsRow { queued, active, failed, paused } = totals;
    Ok(OutputPhaseSnapshot {
        rows: entries
            .into_iter()
            .map(|row| row.entry.into_row(row.release, row.album))
            .collect::<Result<_, _>>()?,
        total: ReleaseQueueProgress { queued, active, failed },
        paused,
    })
}

/// Follow every entry of the queue and its counts, read on one snapshot, for a
/// test that waits on the whole queue.
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub(crate) fn subscribe_output_queue(
    store: &bae_store::Store,
) -> coven::LiveQuery<OutputPhaseSnapshot, DbError> {
    let reads = coven::Both(OutputQueueEntriesParams {}, OutputQueueTotalsParams {});
    store.subscribe(reads).process(|(entries, totals)| {
        output_queue_of(entries, bae_store::exactly_one::<OutputQueueTotalsParams, _>(totals)?)
    })
}
