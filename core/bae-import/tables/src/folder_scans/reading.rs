//! Reading one folder of a watched root again, stored in the one write that
//! also stores the decision that changed how it reads, so no reader sees the
//! folder with neither reading.

use super::*;
use bae_import_base::folder_scan_status::FolderRereadRefusal;
use bae_import_base::folder_scanner::{FolderReading, FolderReleaseDecisionKey};
use bae_util::timestamp::StoredTimestamp as _;
use std::path::Component;

// The scanned entries at or below a folder that a reread of it did not stamp
// with its generation.
coven::read!(
    FolderOtherGenerationEntries(
        root: Vec<u8>,
        generation: i64,
        folder: Vec<u8>,
        below_first: Vec<u8>,
        below_past: Vec<u8>
    ) { path: CandidateKey },
    r#"
    SELECT candidate.path
    FROM scan_candidate AS candidate
    WHERE candidate.watched_folder_path = :root AND candidate.generation != :generation
      AND candidate.source_kind = 'folder'
      AND candidate.folder >= :folder AND candidate.folder < :below_past
          AND (candidate.folder = :folder OR candidate.folder >= :below_first)
    ORDER BY candidate.path
"#
);

/// Where the root stood when one folder's reading was taken, and the
/// generation that reading is stored under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderReadingStamp {
    /// The root's generation when the reading began; the commit refuses a
    /// root that has moved past it.
    pub(crate) read_under: u64,
    /// The generation this reading's entries, and then the root, stand at.
    pub generation: u64,
}

/// One folder's new reading, ready to store.
pub struct FolderReadingCommit {
    pub watched_folder_path: PathBuf,
    /// The folder that was read again, relative to the root.
    pub folder: PathBuf,
    pub stamp: FolderReadingStamp,
    pub because: FolderReadAgain,
    /// How the walk read folders nothing was stored for.
    pub scanned_decisions: Vec<(FolderReleaseDecisionKey, FolderReading)>,
    /// Every entry the folder yields, in the order the walk yielded them.
    pub items: Vec<FolderEntryToWrite>,
    /// What becomes of the releases it finds.
    pub found: FoundReleases,
}

/// Why a folder was read again, which says what was read.
#[derive(Clone)]
pub enum FolderReadAgain {
    /// The person decided how a folder reads: what the last scan stored was
    /// read, and the directories it recorded stand.
    Decided(FolderReleaseDecisionKey, FolderReading),
    /// Its contents changed on disk, and the disk was read: every directory in
    /// it with its mtime, or `None` when one could not be read, which clears
    /// the root's record.
    Changed { directories: Option<Vec<(PathBuf, i64)>> },
}

impl FolderReadAgain {
    /// The person's answer, when that is why.
    pub fn decision(&self) -> Option<(&FolderReleaseDecisionKey, &FolderReading)> {
        match self {
            Self::Decided(key, reading) => Some((key, reading)),
            Self::Changed { .. } => None,
        }
    }
}

/// What storing one folder's reading did.
pub struct FolderReadingWrite {
    /// Each entry, with what its write did, in the order they were written.
    pub writes: Vec<(bae_import_base::folder_scanner::FolderEntry, ScanItemWrite)>,
    /// Entries under the folder the new reading no longer yields.
    pub pruned: Vec<CandidateKey>,
    /// Releases groupings rebuilt without the pruned entries.
    pub regrouped: crate::release_groupings::GroupingChanges,
}

impl ImportTables {
    /// Begin reading one folder of `watched_folder_path` again: the root's
    /// generation now, and a fresh one to store the reading under. A root never
    /// read has no reading to change.
    pub async fn begin_folder_reading(
        &self,
        watched_folder_path: &Path,
    ) -> Result<FolderReadingStamp, bae_import_base::ImportError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let Some(read_under) = root_generation_on(sql, &watched_folder_path)? else {
                    return Err(FolderRereadRefusal::NeverRead(watched_folder_path).into());
                };
                let generation = roots::next_folder_scan_generation(sql)?;
                Ok(FolderReadingStamp {
                    read_under: to_u64(read_under, "folder_scan_roots.generation")?,
                    generation: to_u64(generation, "a folder scan generation")?,
                })
            })
            .await
    }

    /// Store one folder's new reading in one transaction: the decision, every
    /// entry the folder now yields, and the removal of the ones it no longer
    /// yields. Writes nothing when the root's entries were written since the
    /// reading began.
    pub async fn commit_folder_reading(
        &self,
        commit: FolderReadingCommit,
    ) -> Result<FolderReadingWrite, bae_import_base::ImportError> {
        let FolderReadingCommit {
            watched_folder_path,
            folder,
            stamp,
            because,
            scanned_decisions,
            items,
            found,
        } = commit;
        let below = !folder.as_os_str().is_empty()
            && folder.components().all(|part| matches!(part, Component::Normal(_)));
        if !below {
            return Err(FolderRereadRefusal::NotBelow { folder, root: watched_folder_path }.into());
        }
        let folder_path = watched_folder_path.join(&folder);
        let scanned = || scanned_decisions.iter().map(|(key, reading)| (key, reading));
        for (key, _) in because.decision().into_iter().chain(scanned()) {
            validate_decision_key_ownership(&watched_folder_path, key)?;
            if !bae_import_base::watched_path::folder_below(
                &key.watched_folder_path,
                &key.relative_folder,
            )
            .starts_with(&folder_path)
            {
                return Err(FolderRereadRefusal::DecisionOutside {
                    decision: key.relative_folder.text().to_string(),
                    folder: folder_path,
                }
                .into());
            }
        }
        for item in &items {
            let coverage = match item {
                FolderEntryToWrite::Release(to_write) => to_write.item.coverage(),
                FolderEntryToWrite::Sidecar(sidecar) => sidecar.coverage(),
            };
            if !coverage.folder.starts_with(&folder_path) {
                return Err(FolderRereadRefusal::EntryOutside {
                    entry: coverage.folder,
                    folder: folder_path,
                }
                .into());
            }
        }
        let read_under = generation_column(stamp.read_under)?;
        let generation = generation_column(stamp.generation)?;
        let observed_at = self.store.now_utc().unix_timestamp_millis();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let root = coven::path_bytes(&watched_folder_path);
                if root_generation_on(sql, &watched_folder_path)? != Some(read_under) {
                    return Err(FolderRereadRefusal::RootMoved(folder_path).into());
                }
                let scanned = scanned_decisions.iter().map(|(key, reading)| (key, reading));
                for (key, reading) in because.decision().into_iter().chain(scanned) {
                    store_folder_reading(
                        sql,
                        key,
                        reading.decision,
                        reading.author,
                        &reading.grouping,
                    )?;
                }
                sql.run(&roots::SetRootGenerationParams {
                    watched_folder_path: &root,
                    generation,
                })?;
                // Combining or separating is the person's decision about each
                // release of the folder, those the reading takes away
                // included, so it ends their checks before they are written.
                if let FolderReadAgain::Decided(key, _) = &because {
                    let decided = bae_import_base::watched_path::folder_below(
                        &key.watched_folder_path,
                        &key.relative_folder,
                    );
                    crate::release_groupings::require_no_import_at_or_below(
                        sql,
                        &watched_folder_path,
                        &decided,
                    )?;
                    crate::release_groupings::end_picture_checks_at_or_below(
                        sql,
                        &watched_folder_path,
                        &decided,
                    )?;
                }
                let finding = match &because {
                    FolderReadAgain::Decided(..) => Finding::Decision,
                    FolderReadAgain::Changed { .. } => Finding::FirstRead,
                };
                let mut writes = Vec::with_capacity(items.len());
                for item in items {
                    let write = write_scan_item(
                        sql,
                        &watched_folder_path,
                        generation,
                        &item,
                        observed_at,
                        finding,
                    )?;
                    writes.push((item.into_entry(), write));
                }
                let folder_bytes = coven::path_bytes(&folder_path);
                let (below_first, below_past) =
                    bae_import_base::watched_path::paths_below(&folder_path);
                let pruned: Vec<CandidateKey> = bae_store::statement_rows(
                    sql,
                    &FolderOtherGenerationEntriesParams {
                        root: root.clone(),
                        generation,
                        folder: folder_bytes.clone(),
                        below_first: below_first.clone(),
                        below_past: below_past.clone(),
                    },
                )?
                .into_iter()
                .map(|entry| entry.path)
                .collect();
                for key in &pruned {
                    delete_entry(sql, &watched_folder_path, key)?;
                }
                let pruned_sidecars = super::sidecar::prune_sidecars(
                    sql,
                    &watched_folder_path,
                    generation,
                    Some(&folder_path),
                )?;
                match &because {
                    FolderReadAgain::Changed { directories: Some(directories) } => {
                        sql.run(&roots::DeleteDirectoriesAtOrBelowParams {
                            watched_folder_path: &root,
                            folder: &folder_bytes,
                            below_first: &below_first,
                            below_past: &below_past,
                        })?;
                        for (path, modified_at) in directories {
                            // The walk of the folder records only the
                            // directories below it.
                            assert!(
                                path.starts_with(&folder_path),
                                "recorded directory {} is outside {}",
                                coven::path_text(path),
                                coven::path_text(&folder_path)
                            );
                            sql.run(&roots::InsertScanDirectoryParams {
                                watched_folder_path: &root,
                                path: coven::path_bytes(path),
                                modified_at: *modified_at,
                            })?;
                        }
                    }
                    FolderReadAgain::Changed { directories: None } => {
                        sql.run(&roots::DeleteRootDirectoriesParams {
                            watched_folder_path: &root,
                        })?;
                    }
                    FolderReadAgain::Decided(..) => {}
                }
                let regrouped =
                    crate::release_groupings::rebuild_groupings(sql, &pruned, &pruned_sidecars)?;
                // The person's decision takes the releases that this reading
                // replaces or no longer yields, so no answer of a run of one
                // is stored.
                if let FolderReadAgain::Decided(..) = &because {
                    let replaced = writes.iter().flat_map(|(_, write)| {
                        let rebuilt = write.regrouped().into_iter();
                        write
                            .superseded_keys()
                            .iter()
                            .chain(rebuilt.flat_map(|changes| &changes.removed))
                    });
                    for key in replaced.chain(&pruned).chain(&regrouped.removed) {
                        crate::import_state::change_identification_on(
                            sql,
                            key,
                            &bae_import_base::candidate_standing::IdentificationChange::Ended,
                        )?;
                    }
                }
                let found_keys = super::found_keys(&writes);
                crate::import_state::admit_found_on(sql, found, found_keys.iter())?;
                Ok(FolderReadingWrite { writes, pruned, regrouped })
            })
            .await
    }
}

#[cfg(test)]
#[path = "reading_tests.rs"]
pub mod tests;
