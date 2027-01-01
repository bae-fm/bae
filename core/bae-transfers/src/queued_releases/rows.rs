//! The queues' read fragments and the reads they compose: each entry's row
//! beside its release's album title, how many entries a queue holds in each
//! phase, and whether it is paused.

use super::tables::{download_request, QueuedPayload};
use crate::download_snapshot::DownloadRequest;
#[cfg(any(desktop, test, feature = "test-utils"))]
use crate::release_queue::{
    QueueWait, ReleaseQueueCounts, ReleaseQueueOp, ReleaseQueueProgress, ReleaseQueueRow,
};
use crate::release_queue::{QueuedRelease, ReleaseQueueEntry, ReleaseQueueState};
use bae_diagnostics::{category_of, UiError};
use bae_records::records::fragments::{AlbumTitle, ReleaseAlbum};
use bae_store::ReadContext;
use bae_store::{statement_row, DbError};

// Each entry of the download queue, with its place in the order queued.
// `storage_location` is where the library is, for an entry that waits for an
// original of the computer there.
coven::fragment!(
    DownloadQueueRow complete {
        file_count: u64,
        total_size: u64,
        kind: crate::DownloadKind,
        storage_location: Option<coven::StorageConfig>,
    },
    r#"
    SELECT kept.position, kept.release_id, kept.created_at, kept.file_count, kept.total_size,
           kept.state, kept.category, kept.error, kept.original_problem, kept.original_file,
           CASE WHEN kept.state = 'waiting'
                THEN (SELECT status.location FROM coven_sync_status AS status)
           END AS storage_location,
           kept.kind, kept.target_dir
    FROM download_queue AS kept
"#
);

// The download queue's order: each entry's place, in the order queued.
coven::fragment!(
    DownloadQueuePlace complete,
    r#"
    SELECT kept.position
    FROM download_queue AS kept
"#
);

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
coven::fragment!(
    OutputQueueTally { queued: sql, active: sql, failed: sql },
    r#"
    SELECT COUNT(*) FILTER (WHERE kept.state = 'queued') AS queued,
           COUNT(*) FILTER (WHERE kept.state = 'active') AS active,
           COUNT(*) FILTER (WHERE kept.state = 'failed') AS failed
    FROM output_queue AS kept
"#
);

// What the download worker looks at before each entry: the way to storage, and
// the entry it takes next, unless the queue is paused, coven says the device
// has no network, or the computer that keeps the library does not answer. It
// takes the active entry if there is one, else the first that is queued or that
// waits for an original and may be tried again. A network coven cannot tell
// about does not hold the queue. `waiting` says whether any entry waits for an
// original.
coven::read!(
    NextDownload { network_usable: Option<bool>, computer_away: bool, waiting: bool },
    r#"
    SELECT way.network_usable, way.computer_away,
           EXISTS (SELECT 1 FROM download_queue AS held WHERE held.state = 'waiting') AS waiting,
           entry.*
    FROM @bae_store::network::DownloadWay AS way
    LEFT JOIN @crate::queued_releases::rows::DownloadQueueRow AS entry
           ON entry.release_id = (
               SELECT next.release_id FROM download_queue AS next
               WHERE (next.state IN ('active', 'queued') OR next.try_again)
                 AND NOT (SELECT pause.paused FROM release_queues AS pause
                          WHERE pause.queue = 'download')
                 AND way.network_usable IS NOT 0
                 AND NOT way.computer_away
               ORDER BY next.state = 'active' DESC, next.position LIMIT 1)
"#
);

// The entry the export and save worker takes next, unless the queue is paused:
// the active entry if there is one, else the first queued.
coven::read!(
    NextOutput,
    r#"
    SELECT entry.*
    FROM @crate::queued_releases::rows::OutputQueueRow AS entry
    WHERE entry.release_id = (
        SELECT waiting.release_id FROM output_queue AS waiting
        WHERE waiting.state IN ('active', 'queued')
          AND NOT (SELECT pause.paused FROM release_queues AS pause
                   WHERE pause.queue = 'output')
        ORDER BY waiting.state = 'active' DESC, waiting.position LIMIT 1)
"#
);

// The download queue's counts and what holds it back.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    DownloadQueueTotals { queued: u32, active: u32, failed: u32 },
    r#"
    SELECT tally.queued, tally.active, tally.failed, hold.*
    FROM @crate::queue_counts::DownloadQueueTally AS tally
    JOIN @crate::queue_counts::DownloadQueueHold AS hold ON 1
"#
);

// The export and save queue's counts and its pause.
#[cfg(any(desktop, test, feature = "test-utils"))]
coven::read!(
    OutputQueueTotals { queued: u32, active: u32, failed: u32, paused: bool },
    r#"
    SELECT tally.queued, tally.active, tally.failed, pause.paused
    FROM @crate::queued_releases::rows::OutputQueueTally AS tally
    JOIN @crate::queue_counts::QueuePause AS pause ON pause.queue = 'output'
"#
);

// Every entry of the download queue in the order queued, each beside its
// album's title.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    DownloadQueueEntries,
    r#"
    SELECT entry.*, release.*, album.*
    FROM @crate::queued_releases::rows::DownloadQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON release.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = release.album_id
    ORDER BY entry.position
"#
);

// Every entry of the export and save queue in the order queued, each beside
// its album's title.
#[cfg(any(desktop, test, feature = "test-utils"))]
coven::read!(
    OutputQueueEntries,
    r#"
    SELECT entry.*, release.*, album.*
    FROM @crate::queued_releases::rows::OutputQueueRow AS entry
    LEFT JOIN @bae_records::records::fragments::ReleaseAlbum AS release
           ON release.release_id = entry.release_id
    LEFT JOIN @bae_records::records::fragments::AlbumTitle AS album
           ON album.album_id = release.album_id
    ORDER BY entry.position
"#
);

/// The phase of the entry of `release_id` from its stored `state`, `category`
/// and `error`.
pub fn entry_phase(
    release_id: &str,
    state: &str,
    category: Option<String>,
    error: Option<String>,
) -> Result<ReleaseQueueState<()>, DbError> {
    phase(state, category, error).map_err(|problem| unreadable_entry(release_id, problem))
}

/// An entry's phase from its stored `state`, `category` and `error`, or what
/// of them no writer here stores together. A pin that waits for an original
/// has none: [`crate::DownloadStep`] says where each download stands.
fn phase(
    state: &str,
    category: Option<String>,
    error: Option<String>,
) -> Result<ReleaseQueueState<()>, String> {
    match (state, category, error) {
        ("queued", None, None) => Ok(ReleaseQueueState::Queued),
        ("active", None, None) => Ok(ReleaseQueueState::Active { progress: () }),
        ("failed", Some(category), Some(error)) => Ok(ReleaseQueueState::Failed {
            error: UiError::diagnostic(category_of(&category)?, error),
        }),
        (state, category, error) => {
            Err(format!("queue state {state:?} with category {category:?} and error {error:?}"))
        }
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

/// What the worker finds as it looks for its next entry.
pub struct NextUp<P: QueuedPayload> {
    /// The entry to take, if the queue has one it may take now.
    pub(crate) entry: Option<ReleaseQueueEntry<P>>,
    /// Whether `entry` waits for an original, and is to be tried again.
    pub(crate) tried_again: bool,
    /// Whether any entry waits for an original.
    pub(crate) waiting: bool,
    /// What the look saw of the way to storage.
    pub(crate) way: P::Way,
}

/// Why the stored entry of `release_id` can't be read.
fn unreadable_entry(release_id: &str, problem: String) -> DbError {
    DbError::unreadable(format!("the queue entry of release {release_id}"), problem)
}

pub(super) fn next_download_on(sql: &ReadContext<'_>) -> Result<NextUp<DownloadRequest>, DbError> {
    let row = statement_row(sql, &NextDownloadParams {})?;
    Ok(NextUp {
        tried_again: row.entry.as_ref().is_some_and(|entry| entry.original_problem.is_some()),
        entry: row.entry.map(DownloadQueueRow::into_entry).transpose()?,
        waiting: row.waiting,
        way: bae_store::network::StorageInReach {
            network_usable: row.network_usable,
            computer_away: row.computer_away,
        },
    })
}

pub(super) fn next_output_on(
    sql: &ReadContext<'_>,
) -> Result<NextUp<crate::OutputRequest>, DbError> {
    let entry = bae_store::statement_optional(sql, &NextOutputParams {})?
        .map(|row| row.entry.into_entry())
        .transpose()?;
    Ok(NextUp { entry, tried_again: false, waiting: false, way: () })
}

/// What every queue's row stores of an entry, whatever the entry carries.
#[cfg(any(desktop, test, feature = "test-utils"))]
struct StoredEntry {
    release_id: String,
    created_at: i64,
    file_count: u64,
    total_size: u64,
    state: String,
    category: Option<String>,
    error: Option<String>,
}

#[cfg(any(desktop, test, feature = "test-utils"))]
impl StoredEntry {
    /// The entry as a reader of its queue shows it, with `payload` what its
    /// queue's own columns say, beside its release.
    fn into_row<P>(
        self,
        payload: Result<P, String>,
        release: Option<ReleaseAlbum>,
        album: Option<AlbumTitle>,
    ) -> Result<ReleaseQueueRow<P, ()>, DbError> {
        let unreadable = |problem| unreadable_entry(&self.release_id, problem);
        let payload = payload.map_err(unreadable)?;
        let state = phase(&self.state, self.category, self.error).map_err(unreadable)?;
        let release = queued_release(&self.release_id, release, album)?;
        Ok(ReleaseQueueRow {
            op: ReleaseQueueOp {
                release_id: self.release_id,
                created_at: self.created_at,
                file_count: self.file_count,
                total_size: self.total_size,
                payload,
                state,
            },
            release,
        })
    }
}

impl DownloadQueueRow {
    /// The entry as the worker takes it.
    fn into_entry(self) -> Result<ReleaseQueueEntry<DownloadRequest>, DbError> {
        let target_dir = self.target_dir.map(bae_store::path_column::decode).transpose()?;
        let payload = download_request(self.kind, target_dir)
            .map_err(|problem| unreadable_entry(&self.release_id, problem))?;
        Ok(ReleaseQueueEntry { release_id: self.release_id, created_at: self.created_at, payload })
    }

    /// The entry as a reader of the queue shows it, beside its release.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn into_row(
        self,
        release: Option<ReleaseAlbum>,
        album: Option<AlbumTitle>,
    ) -> Result<ReleaseQueueRow<DownloadRequest, ()>, DbError> {
        let target_dir = self.target_dir.map(bae_store::path_column::decode).transpose()?;
        let payload = download_request(self.kind, target_dir);
        StoredEntry {
            release_id: self.release_id,
            created_at: self.created_at,
            file_count: self.file_count,
            total_size: self.total_size,
            state: self.state,
            category: self.category,
            error: self.error,
        }
        .into_row(payload, release, album)
    }
}

impl OutputQueueRow {
    /// The entry as the worker takes it.
    fn into_entry(self) -> Result<ReleaseQueueEntry<crate::OutputRequest>, DbError> {
        let payload = super::tables::output_request(
            bae_store::path_column::decode(self.target_dir)?,
            &self.kind,
            [self.preset, self.filename_pattern, self.folder_pattern, self.extras],
        )
        .map_err(|problem| unreadable_entry(&self.release_id, problem))?;
        Ok(ReleaseQueueEntry { release_id: self.release_id, created_at: self.created_at, payload })
    }

    /// The entry as a reader of the queue shows it, beside its release.
    #[cfg(any(desktop, test, feature = "test-utils"))]
    fn into_row(
        self,
        release: Option<ReleaseAlbum>,
        album: Option<AlbumTitle>,
    ) -> Result<ReleaseQueueRow<crate::OutputRequest, ()>, DbError> {
        let payload = super::tables::output_request(
            bae_store::path_column::decode(self.target_dir)?,
            &self.kind,
            [self.preset, self.filename_pattern, self.folder_pattern, self.extras],
        );
        StoredEntry {
            release_id: self.release_id,
            created_at: self.created_at,
            file_count: self.file_count,
            total_size: self.total_size,
            state: self.state,
            category: self.category,
            error: self.error,
        }
        .into_row(payload, release, album)
    }
}

/// How many entries the download queue holds in each phase, and what holds it
/// back.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn download_counts_on(sql: &ReadContext<'_>) -> Result<ReleaseQueueCounts, DbError> {
    download_counts_of(statement_row(sql, &DownloadQueueTotalsParams {})?)
}

/// The download queue's counts as their row holds them.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn download_counts_of(
    row: DownloadQueueTotalsRow,
) -> Result<ReleaseQueueCounts, DbError> {
    let DownloadQueueTotalsRow { queued, active, failed, hold } = row;
    Ok(ReleaseQueueCounts {
        total: ReleaseQueueProgress { queued, active, failed },
        wait: hold.wait()?,
    })
}

/// How many entries the export and save queue holds in each phase, and
/// whether it is paused: it needs no network.
#[cfg(any(desktop, test, feature = "test-utils"))]
pub(super) fn output_counts_on(sql: &ReadContext<'_>) -> Result<ReleaseQueueCounts, DbError> {
    Ok(output_counts_of(statement_row(sql, &OutputQueueTotalsParams {})?))
}

/// The export and save queue's counts as their row holds them.
#[cfg(any(desktop, test, feature = "test-utils"))]
pub(super) fn output_counts_of(row: OutputQueueTotalsRow) -> ReleaseQueueCounts {
    let OutputQueueTotalsRow { queued, active, failed, paused } = row;
    ReleaseQueueCounts {
        total: ReleaseQueueProgress { queued, active, failed },
        wait: QueueWait::of(paused, None),
    }
}

/// Every entry of the export and save queue, in the order queued.
#[cfg(any(desktop, test, feature = "test-utils"))]
pub(super) fn output_rows_on(
    sql: &ReadContext<'_>,
) -> Result<Vec<ReleaseQueueRow<crate::OutputRequest, ()>>, DbError> {
    output_rows_of(bae_store::statement_rows(sql, &OutputQueueEntriesParams {})?)
}

/// The export and save queue's entries as their read returned them.
#[cfg(any(desktop, test, feature = "test-utils"))]
pub(super) fn output_rows_of(
    rows: Vec<OutputQueueEntriesRow>,
) -> Result<Vec<ReleaseQueueRow<crate::OutputRequest, ()>>, DbError> {
    rows.into_iter().map(|row| row.entry.into_row(row.release, row.album)).collect()
}

/// Every entry of the download queue, in the order queued.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn download_rows_on(
    sql: &ReadContext<'_>,
) -> Result<Vec<ReleaseQueueRow<DownloadRequest, ()>>, DbError> {
    download_rows_of(bae_store::statement_rows(sql, &DownloadQueueEntriesParams {})?)
}

/// The download queue's entries as their read returned them.
#[cfg(any(test, feature = "test-utils"))]
pub(super) fn download_rows_of(
    rows: Vec<DownloadQueueEntriesRow>,
) -> Result<Vec<ReleaseQueueRow<DownloadRequest, ()>>, DbError> {
    rows.into_iter().map(|row| row.entry.into_row(row.release, row.album)).collect()
}
