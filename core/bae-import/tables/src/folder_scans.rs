//! The folder-scan tables: `folder_scan_roots`, `folder_scan_directory`, the
//! `scan_candidate` family and the `scan_sidecar` pair. A scan generation is
//! durable before traversal begins, each item deletes what it supersedes as it
//! is written, and successful completion prunes rows of other generations in
//! the transaction that marks the root complete.
//!
//! [`write`] stores candidate rows, `roots` each watched folder's scan row
//! and recorded directories, `read` loads them back, `sidecar`
//! stores a folder's sidecar files, `file_reads` reads what they say was
//! read of each file, `tag_snapshot` stores and reads back what a
//! candidate's files' tags read, `cover_choice` checks a cover against what
//! the scan stored and reads the one a stored selection names, and
//! `file_decisions` settles
//! the rows a file decision reshapes. `progress` reads each watched
//! folder's scan status, and stores the running or failed state the folder
//! scan coordinator keeps for each folder. Their tables are `folder_scans.sql` and `folder_scans/progress.sql`,
//! which every device's library holds.

use bae_import_base::folder_scan_status::ScanEntryMoved;

pub mod columns;
pub mod cover_choice;
pub mod dates;
pub mod file_decisions;
pub mod file_reads;
pub mod fragments;
pub mod invalid;
pub mod listed_fragments;
pub mod progress;
pub use progress::stored_scan_status;
pub mod read;
pub mod reading;
pub mod roots;
pub mod row_fragments;
pub mod sidecar;
pub mod supported_cover;
pub mod tag_snapshot;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_reads;
#[cfg(any(test, feature = "test-utils"))]
mod test_support;
pub mod units;
pub mod write;

use super::import_state::FoundReleases;
use super::release_groupings::{store_folder_reading, validate_decision_key_ownership};
use super::*;
use bae_diagnostics::{category_column, UiError};
use bae_import_base::folder_scanner::ScanItem;
use bae_import_base::CandidateKey;
use bae_util::timestamp::StoredTimestamp as _;
use std::path::{Path, PathBuf};

// `use super::*` also brings in the client's own `read` and `write`, hence `self::`.
pub use self::cover_choice::cover_choice_of;
pub use self::cover_choice::{cover_refusal, CoverVersionColumns};
pub use self::invalid::skipped_file_role;
pub use self::invalid::{InvalidColumns, StoredImage, StoredReason};
pub use self::read::CandidateRow;
pub(super) use self::read::{load_item_by_key, RowSources};
pub use self::reading::{
    FolderReadAgain, FolderReadingCommit, FolderReadingStamp, FolderReadingWrite,
};
pub(super) use self::tag_snapshot::load_candidate_file_tag_snapshot;
pub use self::tag_snapshot::DbCandidateFileTagSnapshot;

pub(super) use self::dates::forget_discovery_at_or_below;
pub(super) use self::file_decisions::settle_candidate_files;
pub use self::file_reads::{ScanItemReadings, StoredFolder, StoredReadings};
pub(super) use self::sidecar::load_sidecar;
pub(super) use self::write::{delete_entry, insert_candidate_files};

/// What finishing a scan generation removed: the entries it did not see, and
/// the releases groupings rebuilt without them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FinishedScan {
    pub pruned: Vec<CandidateKey>,
    pub regrouped: super::release_groupings::GroupingChanges,
}

/// What one scan item's write did. A re-read of an unchanged folder is all
/// `Unchanged`, so it announces nothing.
#[derive(Debug, Clone, PartialEq)]
pub enum ScanItemWrite {
    /// The stored row already said this; it only took this generation's
    /// stamp, so the completion prune keeps it.
    Unchanged,
    /// The row was written, replacing the entries at `superseded_keys`;
    /// `regrouped` is the grouping releases rebuilt from what changed.
    Stored {
        superseded_keys: Vec<CandidateKey>,
        regrouped: super::release_groupings::GroupingChanges,
        /// See `EntryWrite::Stored`.
        found: bool,
    },
}

impl ScanItemWrite {
    /// Whether the row now says something it did not say before.
    pub fn changed(&self) -> bool {
        matches!(self, Self::Stored { .. })
    }

    /// The stored entries this write replaced. Empty when it wrote nothing.
    pub fn superseded_keys(&self) -> &[CandidateKey] {
        match self {
            Self::Unchanged => &[],
            Self::Stored { superseded_keys, .. } => superseded_keys,
        }
    }

    /// The releases groupings rebuilt because of this write.
    pub fn regrouped(&self) -> Option<&super::release_groupings::GroupingChanges> {
        match self {
            Self::Unchanged => None,
            Self::Stored { regrouped, .. } => Some(regrouped),
        }
    }

    /// Whether this write stored a release that is found: new to the library,
    /// or listed anew by a person's decision about how its folder reads.
    pub fn found(&self) -> bool {
        matches!(self, Self::Stored { found: true, .. })
    }
}

coven::read!(
    RootGeneration(watched_folder_path: Vec<u8>),
    r#"
    SELECT root.generation
    FROM folder_scan_roots AS root
    WHERE root.watched_folder_path = :watched_folder_path
"#
);

/// The generation `watched_folder_path` was last scanned under, `None` for a
/// root never scanned.
pub(super) fn root_generation_on(
    sql: &impl bae_store::ReadStatements,
    watched_folder_path: &Path,
) -> Result<Option<i64>, DbError> {
    let root = RootGenerationParams { watched_folder_path: coven::path_bytes(watched_folder_path) };
    Ok(bae_store::statement_optional(sql, &root)?.map(|root| root.generation))
}

coven::read!(
    RootVolume(watched_folder_path: Vec<u8>),
    r#"
    SELECT root.volume
    FROM folder_scan_roots AS root
    WHERE root.watched_folder_path = :watched_folder_path
"#
);

/// The end of a generation whose tree was read in full: remove the entries
/// and sidecars it did not see, rebuild the groupings they fed, and mark the
/// root complete, or not watched, for `unwatched`, when its directories could
/// not all be watched. Each check that could not reach its folder waits again.
fn finish_read_tree(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    unwatched: Option<&bae_import_base::WatchRefusal>,
) -> Result<FinishedScan, DbError> {
    let pruned = write::prune_other_generations(sql, watched_folder_path, generation)?;
    let pruned_sidecars = sidecar::prune_sidecars(sql, watched_folder_path, generation, None)?;
    match unwatched {
        None => sql.run(&roots::CompleteRootScanParams {
            watched_folder_path: coven::path_bytes(watched_folder_path),
            generation,
        })?,
        Some(reason) => store_unwatched(sql, watched_folder_path, generation, reason)?,
    };
    let regrouped = super::release_groupings::rebuild_groupings(sql, &pruned, &pruned_sidecars)?;
    roots::count_whole_scan(sql)?;
    crate::import_state::check_queue_rows::retry_unreached_checks_on(sql)?;
    Ok(FinishedScan { pruned, regrouped })
}

/// Store `reason` as the status of `watched_folder_path`'s `generation`: not
/// watched.
fn store_unwatched(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    reason: &bae_import_base::WatchRefusal,
) -> Result<usize, DbError> {
    reason.relative_to(watched_folder_path).map_err(|error| {
        DbError::bug_with_local_detail(
            "store a watched folder's scan status",
            "the watcher returned a directory that does not belong to the watched folder",
            error,
        )
    })?;
    Ok(sql.run(&roots::LeaveRootUnwatchedParams {
        watched_folder_path: coven::path_bytes(watched_folder_path),
        generation,
        detail: &reason.message,
        unwatched_directory: coven::path_bytes(&reason.directory),
        unwatched_cause: columns::unwatched_cause_text(reason.cause),
    })?)
}

/// Whether `generation` is still the root's. Read inside the write
/// transaction, where a newer scan taking the root is decided, so a scan that
/// lost the root writes nothing over its successor.
fn holds_generation(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
) -> Result<bool, DbError> {
    Ok(root_generation_on(sql, watched_folder_path)? == Some(generation))
}

/// Whether `snapshot` was taken from the audio `item` holds. Only a
/// tentative or valid candidate holds audio.
fn item_was_read_for(
    item: &ScanItem,
    snapshot: &bae_import_base::file_tag_snapshot::FileTagSnapshot,
) -> bool {
    match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => {
            snapshot.was_read_from(candidate.files.audio())
        }
        ScanItem::Invalid(_) => false,
    }
}

fn generation_column(generation: u64) -> Result<i64, DbError> {
    to_i64(generation, "folder scan generation")
}

coven::read!(
    ScanDirectories(watched_folder_path: Vec<u8>),
    r#"
    SELECT recorded.path, recorded.modified_at
    FROM folder_scan_directory AS recorded
    WHERE recorded.watched_folder_path = :watched_folder_path
"#
);

impl ImportTables {
    /// The root's generation, for a caller that records a failure against
    /// whichever generation stands now.
    pub async fn current_folder_scan_generation(
        &self,
        watched_folder_path: &Path,
    ) -> Result<Option<u64>, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        self.store
            .read(move |sql| root_generation_on(&sql, &watched_folder_path))
            .await?
            .map(|generation| to_u64(generation, "folder_scan_roots.generation"))
            .transpose()
    }

    /// The volume that the scan of `watched_folder_path` found it on, `None`
    /// for a folder with no scan root.
    pub async fn folder_scan_volume(
        &self,
        watched_folder_path: &Path,
    ) -> Result<Option<bae_import_base::VolumeKind>, DbError> {
        let root = RootVolumeParams { watched_folder_path: coven::path_bytes(watched_folder_path) };
        self.store
            .read(move |sql| bae_store::statement_optional(&sql, &root))
            .await?
            .map(|root| columns::volume_of(&root.volume))
            .transpose()
    }

    /// Open a new scan generation for `watched_folder_path`, recording the
    /// volume the folder is on. The generation has no outcome until
    /// [`Self::finish_folder_scan`] stores one.
    pub async fn begin_folder_scan(
        &self,
        watched_folder_path: &Path,
        volume: bae_import_base::VolumeKind,
    ) -> Result<u64, DbError> {
        let watched_folder_path = coven::path_bytes(watched_folder_path);
        let volume = columns::volume_text(volume);
        self.store
            .call(move |sql| {
                let generation = roots::next_folder_scan_generation(sql)?;
                sql.run(&roots::BeginRootScanParams { watched_folder_path, generation, volume })?;
                to_u64(generation, "a folder scan generation")
            })
            .await
    }

    /// Store scan results in one transaction, in the order given, each
    /// deleting the entries it supersedes: a crash loses all of them or none.
    /// Each write sees the ones before it. `None`, with nothing written, when
    /// `generation` is no longer the root's; refused, with nothing written,
    /// when an entry an item was seeded as unchanged has changed. The releases
    /// it finds go on the identification queue as `found` says.
    pub async fn save_folder_scan_items(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        items: Vec<FolderEntryToWrite>,
        found: FoundReleases,
    ) -> Result<
        Option<Vec<(bae_import_base::folder_scanner::FolderEntry, ScanItemWrite)>>,
        ScanWriteError,
    > {
        let watched_folder_path = watched_folder_path.to_path_buf();
        let generation = generation_column(generation)?;
        let observed_at = self.store.now_utc().unix_timestamp_millis();
        self.store
            .write(move |sql| {
                let sql = &sql;
                if !holds_generation(sql, &watched_folder_path, generation)? {
                    return Ok(None);
                }
                let mut writes = Vec::with_capacity(items.len());
                for to_write in items {
                    let write = write_scan_item(
                        sql,
                        &watched_folder_path,
                        generation,
                        &to_write,
                        observed_at,
                        Finding::FirstRead,
                    )?;
                    writes.push((to_write.into_entry(), write));
                }
                crate::import_state::admit_found_on(sql, found, found_keys(&writes).iter())?;
                Ok(Some(writes))
            })
            .await
    }

    /// Store one release entry with no draft and no folder date, as the scan's
    /// batched write stores it, with its tracks' tags read as stating nothing.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub async fn save_folder_scan_item(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        item: &ScanItem,
    ) -> Result<Option<ScanItemWrite>, DbError> {
        self.save_one_folder_entry(
            watched_folder_path,
            generation,
            FolderEntryToWrite::Release(ScanItemToWrite {
                item: item.clone(),
                seed: ScanItemSeed::Untagged,
                folder_date: None,
            }),
        )
        .await
    }

    /// Store one folder's sidecar files, as the scan's batched write stores
    /// them.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn save_folder_sidecar(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        sidecar: &bae_import_base::folder_scanner::FolderSidecar,
    ) -> Result<Option<ScanItemWrite>, DbError> {
        self.save_one_folder_entry(
            watched_folder_path,
            generation,
            FolderEntryToWrite::Sidecar(sidecar.clone()),
        )
        .await
    }

    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    async fn save_one_folder_entry(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        entry: FolderEntryToWrite,
    ) -> Result<Option<ScanItemWrite>, DbError> {
        let writes = self
            .save_folder_scan_items(
                watched_folder_path,
                generation,
                vec![entry],
                FoundReleases::Leave,
            )
            .await
            .map_err(|error| match error {
                bae_store::WriteError::Database(error) => error,
                // Only an item seeded as unchanged is refused.
                refused => panic!("an entry stored with no seed taken was refused: {refused}"),
            })?;
        Ok(writes.map(|mut writes| writes.pop().expect("one entry stores one write").1))
    }

    /// Replace the directories recorded for `watched_folder_path` with those a
    /// completed walk read, and their mtimes. A walk that missed any mtime
    /// records none, and a root with nothing recorded is never taken to be
    /// unchanged.
    pub async fn record_folder_scan_directories(
        &self,
        watched_folder_path: &Path,
        directories: &[(PathBuf, i64)],
    ) -> Result<(), DbError> {
        let watched_folder_path = coven::path_bytes(watched_folder_path);
        let directories = directories.to_vec();
        self.store
            .call(move |sql| {
                sql.run(&roots::DeleteRootDirectoriesParams {
                    watched_folder_path: &watched_folder_path,
                })?;
                for (path, modified_at) in &directories {
                    sql.run(&roots::InsertScanDirectoryParams {
                        watched_folder_path: &watched_folder_path,
                        path: coven::path_bytes(path),
                        modified_at: *modified_at,
                    })?;
                }
                Ok(())
            })
            .await
    }

    /// The directories and mtimes recorded for this root; empty when none are.
    pub async fn load_folder_scan_directories(
        &self,
        watched_folder_path: &Path,
    ) -> Result<Vec<(PathBuf, i64)>, DbError> {
        let request =
            ScanDirectoriesParams { watched_folder_path: coven::path_bytes(watched_folder_path) };
        self.store
            .read_rows(request)
            .await?
            .into_iter()
            .map(|row| Ok((path_column::decode(row.path)?, row.modified_at)))
            .collect()
    }

    /// Finish one scan generation. On success, remove the entries and sidecars
    /// it did not see and rebuild the groupings they fed; on failure, record
    /// the error and keep everything. `None` when `generation` is no longer
    /// the root's.
    pub async fn finish_folder_scan(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        error: Option<&UiError>,
    ) -> Result<Option<FinishedScan>, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        let generation = generation_column(generation)?;
        let error = error.cloned();
        self.store
            .call(move |sql| {
                if !holds_generation(sql, &watched_folder_path, generation)? {
                    return Ok(None);
                }
                if let Some(UiError::Diagnostic { category, detail, fields: _ }) = error {
                    sql.run(&roots::FailRootScanParams {
                        watched_folder_path: coven::path_bytes(&watched_folder_path),
                        generation,
                        detail: &detail,
                        category: category_column(category),
                    })?;
                    return Ok(Some(FinishedScan::default()));
                }
                finish_read_tree(sql, &watched_folder_path, generation, None).map(Some)
            })
            .await
    }

    /// Finish one scan generation whose tree was read in full but could not
    /// be watched in full: as a finished scan does, remove what it did not
    /// see and rebuild the groupings they fed, and store `unwatched`, the
    /// reason a directory could not be watched, as the root's status. `None` when
    /// `generation` is no longer the root's.
    pub async fn finish_folder_scan_unwatched(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        unwatched: &bae_import_base::WatchRefusal,
    ) -> Result<Option<FinishedScan>, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        let generation = generation_column(generation)?;
        let unwatched = unwatched.clone();
        self.store
            .call(move |sql| {
                if !holds_generation(sql, &watched_folder_path, generation)? {
                    return Ok(None);
                }
                finish_read_tree(sql, &watched_folder_path, generation, Some(&unwatched)).map(Some)
            })
            .await
    }

    /// Mark `generation`, whose tree was read, as not watched, for `reason`,
    /// removing nothing. `false` when `generation` is no longer the root's.
    pub async fn mark_folder_unwatched(
        &self,
        watched_folder_path: &Path,
        generation: u64,
        reason: &bae_import_base::WatchRefusal,
    ) -> Result<bool, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        let generation = generation_column(generation)?;
        let reason = reason.clone();
        self.store
            .call(move |sql| {
                if !holds_generation(sql, &watched_folder_path, generation)? {
                    return Ok(false);
                }
                store_unwatched(sql, &watched_folder_path, generation, &reason)?;
                Ok(true)
            })
            .await
    }

    /// Every stored entry under one watched root.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_folder_scan_items(
        &self,
        watched_folder_path: &Path,
    ) -> Result<Vec<ScanItem>, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        self.store
            .read(move |sql| {
                load_folder_scan_items_on(&sql, &watched_folder_path, RowSources::Scanned)
            })
            .process(|process| process())
            .await
    }

    /// The stored entry at `entry_key`, whichever root it is under.
    pub async fn load_folder_scan_item(
        &self,
        entry_key: &CandidateKey,
    ) -> Result<Option<ScanItem>, DbError> {
        let entry_key = entry_key.clone();
        self.store
            .read(move |sql| read::load_item_by_key_rows(&sql, &entry_key, RowSources::Any))
            .process(|process| {
                process
                    .map(|process| {
                        let (root, stored) = process()?;
                        stored_entry_belongs(&root, &stored.key, &stored.item)?;
                        Ok(stored.item)
                    })
                    .transpose()
            })
            .await
    }

    /// The folder that failed validation stored at `key`, as its row shows
    /// it; `None` when no such folder is stored there.
    pub async fn load_invalid_row(
        &self,
        key: &CandidateKey,
    ) -> Result<Option<bae_import_base::triage::InvalidRow>, DbError> {
        let key = key.clone();
        self.store.read(move |sql| invalid::load_invalid_row(&sql, &key)).await
    }
}

/// The stored entries `item` replaces: every other entry reading any of its
/// files, since two readings of one folder cannot both stand. A tentative
/// candidate replaces nothing; it is seen before the folders around it are
/// read, and the reading that settles them does the replacing.
fn superseded_keys(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    entry_key: &CandidateKey,
    item: &ScanItem,
) -> Result<Vec<CandidateKey>, DbError> {
    let (ScanItem::Valid(_) | ScanItem::Invalid(_)) = item else {
        return Ok(Vec::new());
    };
    read::entries_reading(
        sql,
        watched_folder_path,
        &item.coverage(),
        read::Readers::Besides(entry_key),
    )
}

/// What a pass hands the store for one folder, in the order the walk
/// yielded it.
pub enum FolderEntryToWrite {
    Release(ScanItemToWrite),
    Sidecar(bae_import_base::folder_scanner::FolderSidecar),
}

impl FolderEntryToWrite {
    /// The entry this writes.
    pub(crate) fn into_entry(self) -> bae_import_base::folder_scanner::FolderEntry {
        match self {
            Self::Release(to_write) => {
                bae_import_base::folder_scanner::FolderEntry::Release(to_write.item)
            }
            Self::Sidecar(sidecar) => {
                bae_import_base::folder_scanner::FolderEntry::Sidecar(sidecar)
            }
        }
    }
}

/// One release entry as a pass hands it to the store.
pub struct ScanItemToWrite {
    pub item: ScanItem,
    pub seed: ScanItemSeed,
    pub folder_date: Option<bae_import_base::folder_scanner::FolderDate>,
}

/// What one scan item is stored with, taken before the write.
pub enum ScanItemSeed {
    /// The reading of the folder's own tags, which its scan row keeps, and
    /// the draft and cover they project, which seed only a candidate with no
    /// draft yet: `None` for an item with no tracks, or whose tags could not
    /// be read.
    Tags(Option<bae_import_base::file_metadata_seed::FileMetadataSeed>),
    /// Nothing: a tentative candidate whose files a settled entry read when
    /// the seed was taken, which stores only when its folder was seen (see
    /// [`write_entry`]).
    AlreadySettled,
    /// Nothing: the entry stored at the item's key was exactly the item when
    /// the seed was taken. Its write keeps that entry, and is refused when
    /// the entry says something else by then: a seed is taken for it again.
    Unchanged,
    /// The reading of tracks whose tags state nothing, and no draft: of a
    /// release that a test stores without reading its files.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    Untagged,
}

/// The keys of the releases that `writes` found.
fn found_keys(
    writes: &[(bae_import_base::folder_scanner::FolderEntry, ScanItemWrite)],
) -> Vec<CandidateKey> {
    writes
        .iter()
        .filter(|(_, write)| write.found())
        .filter_map(|(entry, _)| match entry {
            bae_import_base::folder_scanner::FolderEntry::Release(item) => Some(item.key()),
            bae_import_base::folder_scanner::FolderEntry::Sidecar(_) => None,
        })
        .collect()
}

/// How a scan's write ended when it did not store.
pub(crate) type ScanWriteError = bae_store::WriteError<ScanEntryMoved>;

/// Write one scan item under `generation`, inside the caller's transaction,
/// deleting the entries it supersedes. The caller has checked `generation`.
fn write_scan_item(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    to_write: &FolderEntryToWrite,
    observed_at: i64,
    finding: Finding,
) -> Result<ScanItemWrite, ScanWriteError> {
    let to_write = match to_write {
        FolderEntryToWrite::Release(to_write) => to_write,
        FolderEntryToWrite::Sidecar(folder_sidecar) => {
            return Ok(sidecar::write_sidecar(
                sql,
                watched_folder_path,
                generation,
                folder_sidecar,
            )?)
        }
    };
    let entry_key = to_write.item.key();
    // The walk keys each item by its folder and reads only below the watched
    // folder it walks.
    if let Some(misplaced) = misplaced(watched_folder_path, &entry_key, &to_write.item) {
        panic!(
            "a scan of {} writes {entry_key} as {misplaced}",
            coven::path_text(watched_folder_path)
        );
    }
    let (superseded_keys, found) = match write_entry(
        sql,
        watched_folder_path,
        generation,
        to_write,
        EntrySource::Scanned { finding, observed_at },
    )? {
        EntryWrite::Stored { replaced, found } => (replaced, found),
        EntryWrite::Unchanged => return Ok(ScanItemWrite::Unchanged),
        EntryWrite::Moved => return Err(bae_store::WriteError::Refused(ScanEntryMoved(entry_key))),
    };
    // A valid release takes its files from any sidecar holding them.
    let uncovered = sidecar::delete_sidecars_holding(sql, &to_write.item)?;
    let touched: Vec<CandidateKey> =
        std::iter::once(entry_key).chain(superseded_keys.iter().cloned()).collect();
    let regrouped = super::release_groupings::rebuild_groupings(sql, &touched, &uncovered)?;
    Ok(ScanItemWrite::Stored { superseded_keys, regrouped, found })
}

/// Who writes an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EntrySource {
    /// A scan, which replaces every other reading of its files and records
    /// the folder as seen at `observed_at`.
    Scanned { finding: Finding, observed_at: i64 },
    /// A grouping, which replaces only its own row. Its release is found when
    /// it is combined, and records no folder as seen: it is dated by the
    /// folders it takes in when the list reads it.
    Grouping,
}

/// What makes a valid release a scan stores found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    /// Its folder had not been read as a release or as broken while a watched
    /// folder covered it.
    FirstRead,
    /// A person decided how its folder reads, and it was not listed before:
    /// the parts of a folder read apart again are found.
    Decision,
}

/// What writing one entry did.
pub(super) enum EntryWrite {
    /// The stored row already said exactly this.
    Unchanged,
    /// Nothing: the item was seeded as the entry stored at its key, which
    /// says something else now (see [`ScanItemSeed::Unchanged`]).
    Moved,
    Stored {
        /// The keys of the entries it replaced.
        replaced: Vec<CandidateKey>,
        /// Whether it stored a valid release that is found, by the rule its
        /// [`EntrySource`] names.
        found: bool,
    },
}

/// The reading of `item`'s tracks as tracks whose tags state nothing, for a
/// release.
#[cfg(any(test, feature = "test-utils", debug_assertions))]
fn untagged_reading(
    item: &ScanItem,
) -> Option<bae_import_base::file_tag_snapshot::FileTagSnapshot> {
    use bae_import_base::file_tag_snapshot::{
        FileObservation, FileTagFact, FileTagSnapshot, FileTags, TagReading,
    };
    let (ScanItem::Discovered(candidate) | ScanItem::Valid(candidate)) = item else {
        return None;
    };
    let files = candidate
        .files
        .audio()
        .map(|file| FileTagFact {
            observation: FileObservation::scanned(file),
            tags: TagReading::Stated(FileTags::untagged()),
            pictures: Vec::new(),
        })
        .collect();
    Some(FileTagSnapshot { files, pictures: Vec::new() })
}

/// Write one entry under `generation`, inside the caller's transaction.
pub(super) fn write_entry(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    generation: i64,
    to_write: &ScanItemToWrite,
    source: EntrySource,
) -> Result<EntryWrite, DbError> {
    let ScanItemToWrite { item, seed, folder_date } = to_write;
    let entry_key = item.key();
    let sources = match source {
        EntrySource::Scanned { .. } => RowSources::Scanned,
        EntrySource::Grouping => RowSources::Any,
    };
    let folder = match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => candidate.path.as_path(),
        ScanItem::Invalid(candidate) => candidate.path.as_path(),
    };
    // Only a scan sees a folder. A grouping's release is dated by the folders
    // it takes in, so writing it must not record its folder as found now.
    let discovery = match source {
        EntrySource::Scanned { finding, observed_at } => Some((
            finding,
            dates::FolderDiscovery::observe(sql, folder, *folder_date, observed_at)?,
        )),
        EntrySource::Grouping => None,
    };
    let settles = !matches!(item, ScanItem::Discovered(_));
    let record_discovery = || match &discovery {
        Some((_, discovery)) => discovery.store(sql, settles),
        None => Ok(()),
    };
    let listed_before = read::settled_entry_is_stored(sql, watched_folder_path, &entry_key)?;
    // A rescan reports every candidate tentative before it reports it
    // settled, and a tentative candidate is for a folder seen for the first
    // time. One whose files a settled entry already reads — its own folder's
    // release, or the album its disc folders are read into — stores nothing
    // but when its folder was seen. Those entries keep standing, taking only
    // this generation's stamp, so they do not swing out of the list; the
    // settled reading that follows replaces them or keeps them.
    //
    // One seeded while a settled entry read its files stands down too when a
    // write before it in the same folder reading replaced that entry: every
    // tentative candidate a walk reports is followed by the settled reading
    // of its files, and nothing seeded it to be stored.
    if let ScanItem::Discovered(_) = item {
        let coverage = item.coverage();
        let settled =
            read::entries_reading(sql, watched_folder_path, &coverage, read::Readers::Settled)?;
        if !settled.is_empty() || matches!(seed, ScanItemSeed::AlreadySettled) {
            for key in &settled {
                write::touch_candidate(sql, watched_folder_path, key, generation)?;
            }
            record_discovery()?;
            return Ok(EntryWrite::Unchanged);
        }
    }
    let file_metadata = match seed {
        ScanItemSeed::Tags(file_metadata) => Some(file_metadata),
        ScanItemSeed::Unchanged => None,
        #[cfg(any(test, feature = "test-utils", debug_assertions))]
        ScanItemSeed::Untagged => Some(&None),
        // The pass seeds an entry as already settled only when it is
        // tentative, and a tentative one returned above.
        ScanItemSeed::AlreadySettled => panic!(
            "{entry_key} is seeded as a tentative candidate a settled entry stands for, \
             and it is not tentative"
        ),
    };
    // An unchanged row only takes the stamp, so an untouched folder
    // announces nothing.
    let stored_item =
        read::load_item_by_key(sql, &entry_key, sources)?.map(|(_, stored)| stored.item);
    if stored_item.as_ref() == Some(item) {
        write::touch_candidate(sql, watched_folder_path, &entry_key, generation)?;
        record_discovery()?;
        return Ok(EntryWrite::Unchanged);
    }
    let Some(file_metadata) = file_metadata else {
        return Ok(EntryWrite::Moved);
    };
    // Rewriting the row deletes its file-tag reading; a write with no
    // reading of its own keeps the stored one if the new row holds the
    // audio it was read from.
    let carried = match file_metadata.is_some() {
        true => None,
        false => tag_snapshot::load_file_tag_snapshot(sql, &entry_key)?
            .filter(|snapshot| item_was_read_for(item, snapshot)),
    };
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    let carried = match seed {
        ScanItemSeed::Untagged => carried.or_else(|| untagged_reading(item)),
        _ => carried,
    };
    let removed_keys = match source {
        EntrySource::Scanned { .. } => superseded_keys(sql, watched_folder_path, &entry_key, item)?,
        EntrySource::Grouping => Vec::new(),
    };
    // An item is written over its own stored row, everything below that row
    // written anew; the entries it supersedes leave the scan.
    write::clear_entry_rows(sql, watched_folder_path, &entry_key)?;
    for key in &removed_keys {
        delete_entry(sql, watched_folder_path, key)?;
    }
    write::insert_item(sql, watched_folder_path, generation, item, file_metadata.as_ref(), source)?;
    // The candidate read with other files, or found invalid, is not what its
    // identification was of.
    match item {
        ScanItem::Valid(candidate) | ScanItem::Discovered(candidate) => {
            let held = bae_import_base::CandidateFiles::of(candidate);
            super::import_state::follow_scan_on(sql, &entry_key, &held)?;
        }
        ScanItem::Invalid(_) => {
            super::import_state::end_file_work_unless_of_on(sql, &entry_key, None)?
        }
    }
    if let Some(snapshot) = carried {
        tag_snapshot::replace_candidate_file_tag_snapshot(
            sql,
            watched_folder_path,
            &entry_key,
            &snapshot,
        )?;
    }
    record_discovery()?;
    Ok(EntryWrite::Stored {
        replaced: removed_keys,
        found: matches!(item, ScanItem::Valid(_))
            && match &discovery {
                Some((Finding::FirstRead, discovery)) => !discovery.settled(),
                Some((Finding::Decision, _)) => !listed_before,
                None => false,
            },
    })
}

#[cfg(any(test, feature = "test-utils"))]
pub(super) fn load_folder_scan_items_on(
    sql: &ReadContext<'_>,
    watched_folder_path: &Path,
    sources: RowSources,
) -> Result<impl FnOnce() -> Result<Vec<ScanItem>, DbError> + Send + 'static, DbError> {
    let items = read::load_items(sql, watched_folder_path, sources)?;
    let watched_folder_path = watched_folder_path.to_path_buf();
    Ok(move || {
        items()?
            .into_iter()
            .map(|stored| {
                stored_entry_belongs(&watched_folder_path, &stored.key, &stored.item)?;
                Ok(stored.item)
            })
            .collect()
    })
}

/// How an entry stands where it should not: the item names another key than
/// the one it is stored at, another watched folder or a folder outside its
/// own, or reads files outside its watched folder.
enum Misplaced {
    Key(CandidateKey),
    Root { root: PathBuf, folder: PathBuf },
    FilesOutside,
}

impl std::fmt::Display for Misplaced {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Key(key) => write!(f, "the item of {key}"),
            Self::Root { root, folder } => {
                write!(f, "{} under {}", coven::path_text(folder), coven::path_text(root))
            }
            Self::FilesOutside => f.write_str("files outside its watched folder"),
        }
    }
}

fn misplaced(
    watched_folder_path: &Path,
    entry_key: &CandidateKey,
    item: &ScanItem,
) -> Option<Misplaced> {
    if &item.key() != entry_key {
        return Some(Misplaced::Key(item.key()));
    }
    let root = watched_folder_path;
    // A grouping's release is listed under its first member's watched folder
    // and may read folders under others; each release it takes in was checked
    // when stored.
    let grouped = match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => {
            candidate.grouping.is_some()
        }
        ScanItem::Invalid(candidate) => candidate.grouping.is_some(),
    };
    let (item_root, item_path) = match item {
        ScanItem::Discovered(candidate) | ScanItem::Valid(candidate) => {
            (candidate.watched_folder_path.as_path(), candidate.path.as_path())
        }
        ScanItem::Invalid(candidate) => {
            (candidate.watched_folder_path.as_path(), candidate.path.as_path())
        }
    };
    if item_root.as_os_str() != watched_folder_path.as_os_str()
        || (!grouped && !item_path.starts_with(root))
    {
        return Some(Misplaced::Root {
            root: item_root.to_path_buf(),
            folder: item_path.to_path_buf(),
        });
    }
    if let (ScanItem::Discovered(candidate) | ScanItem::Valid(candidate), false) = (item, grouped) {
        if !candidate.file_root.starts_with(root)
            || candidate.files.parts.iter().any(|part| !part.folder.starts_with(root))
        {
            return Some(Misplaced::FilesOutside);
        }
    }
    None
}

/// The entry stored at `entry_key` under `watched_folder_path` belongs
/// there. A scan's write stores no other, so one that does not is a row no
/// writer produces.
pub(super) fn stored_entry_belongs(
    watched_folder_path: &Path,
    entry_key: &CandidateKey,
    item: &ScanItem,
) -> Result<(), DbError> {
    match misplaced(watched_folder_path, entry_key, item) {
        None => Ok(()),
        Some(misplaced) => Err(DbError::Unreadable {
            what: format!(
                "folder scan entry {entry_key} under {}",
                coven::path_text(watched_folder_path)
            ),
            stored: misplaced.to_string(),
        }),
    }
}

#[cfg(test)]
#[path = "folder_scans_tests.rs"]
pub mod tests;
