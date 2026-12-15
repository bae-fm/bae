use super::*;
use bae_import_base::CandidateKey;
use std::path::{Path, PathBuf};

coven::write!(
    UnwatchFolder(path: Vec<u8>),
    r#"DELETE FROM watched_import_folders WHERE path = :path"#
);

// The candidates the scans hold under the watched folder `root`.
coven::read!(
    RootCandidates(root: Vec<u8>) { path: CandidateKey },
    r#"
    SELECT candidate.path
    FROM @crate::folder_scans::row_fragments::HeldCandidates AS candidate
    WHERE candidate.watched_folder_path = :root
"#
);

/// What a removal of watched folders changed, as its write left the store.
#[derive(Debug)]
pub struct WatchedFoldersRemoved {
    /// The releases that left the queue.
    pub removed_keys: Vec<CandidateKey>,
    /// The folders still watched, read in the removal's own write.
    pub watched: Vec<bae_import_base::WatchedFolder>,
}

impl ImportTables {
    /// Stop watching `roots` in one write, watching `parent` in their place
    /// when given. Returns the keys of the releases that left the queue and
    /// the folders the write leaves watched, or `None` when none of `roots`
    /// is watched and `parent`, if given, is.
    ///
    /// Each root's scan rows go with it. What is known about the folders under
    /// the roots — what was decided, and when each was found — stays when
    /// `parent` takes them over, since the same folders are still watched, and
    /// goes otherwise.
    ///
    /// `parent` must hold exactly `roots` among the watched folders, checked
    /// inside the write.
    pub async fn remove_watched_import_folders(
        &self,
        roots: Vec<PathBuf>,
        parent: Option<PathBuf>,
    ) -> Result<Option<WatchedFoldersRemoved>, bae_import_base::ImportError> {
        // Spelled the way the add keyed them.
        let roots = roots
            .iter()
            .map(|root| bae_import_base::watched_path::canonical_absolute_root(root))
            .collect::<Result<Vec<_>, _>>()?;
        let parent = parent
            .map(|parent| bae_import_base::watched_path::canonical_absolute_root(&parent))
            .transpose()?;
        if roots.is_empty() {
            return Err(WatchedFolderRefusal::NoneToRemove.into());
        }
        self.store
            .write(move |sql| {
                let sql = &sql;
                let watched = super::watched_roots_on(sql)?;
                if roots.iter().all(|root| !is_among(&watched, root))
                    && parent.as_ref().is_none_or(|parent| is_among(&watched, parent))
                {
                    return Ok(None);
                }
                if let Some(root) = roots.iter().find(|root| !is_among(&watched, root)) {
                    return Err(WatchedFolderRefusal::NotWatched(root.clone()).into());
                }
                if let Some(parent) = &parent {
                    check_in_place_of(&watched, parent, &roots)?;
                }
                let mut removed: Vec<CandidateKey> = Vec::new();
                for root in &roots {
                    let root_bytes = coven::path_bytes(root);
                    let held = RootCandidatesParams { root: root_bytes.clone() };
                    removed.extend(
                        bae_store::statement_rows(sql, &held)?
                            .into_iter()
                            .map(|candidate| candidate.path),
                    );
                    // Checked as watched in this write above.
                    sql.run(&UnwatchFolderParams { path: root_bytes })?;
                }
                match &parent {
                    // The write watches `parent` after it deletes the roots
                    // inside it.
                    Some(parent) => super::watch_folder_on(sql, parent)?,
                    None => removed.extend(forget_folders_under(sql, &roots)?),
                }
                removed.sort();
                removed.dedup();
                // Every candidate under the folders leaves the scan, and its
                // identification with it.
                for key in &removed {
                    super::import_state::end_file_work_unless_of_on(sql, key, None)?;
                }
                let watched = super::watched_folders_on(sql)?;
                Ok(Some(WatchedFoldersRemoved { removed_keys: removed, watched }))
            })
            .await
    }
}

/// Whether `path` is among the stored `roots`, spelled as they are keyed.
fn is_among(roots: &[PathBuf], path: &Path) -> bool {
    roots.iter().any(|root| root.as_os_str() == path.as_os_str())
}

/// Refuse to watch `parent` in place of `roots` unless they are exactly the
/// watched folders inside it, with nothing watching it or a folder holding
/// it.
fn check_in_place_of(
    watched: &[PathBuf],
    parent: &Path,
    roots: &[PathBuf],
) -> Result<(), bae_import_base::ImportError> {
    if let Some(holder) = watched.iter().find(|root| parent.starts_with(root)) {
        return Err(WatchedFolderRefusal::ParentWatched {
            parent: parent.to_path_buf(),
            holder: holder.clone(),
        }
        .into());
    }
    fn spelled(mut folders: Vec<&PathBuf>) -> Vec<&PathBuf> {
        folders.sort_by_key(|folder| coven::path_bytes(folder));
        folders
    }
    let inside = spelled(watched.iter().filter(|root| root.starts_with(parent)).collect());
    let expected = spelled(roots.iter().collect());
    if !inside
        .iter()
        .map(|folder| folder.as_os_str())
        .eq(expected.iter().map(|folder| folder.as_os_str()))
    {
        let owned = |folders: Vec<&PathBuf>| folders.into_iter().cloned().collect();
        return Err(WatchedFolderRefusal::InsideChanged {
            parent: parent.to_path_buf(),
            inside: owned(inside),
            named: owned(expected),
        }
        .into());
    }
    Ok(())
}

/// Delete what is known about the folders under `roots` and the state of
/// every candidate found only there, each through the owner of its rows.
/// Returns the keys of the grouping releases that went with their groupings.
fn forget_folders_under(
    sql: &WriteContext<'_>,
    roots: &[PathBuf],
) -> Result<Vec<CandidateKey>, DbError> {
    let mut removed = Vec::new();
    for root in roots {
        let folders = super::FoldersAtOrBelow::of(root);
        crate::skipped_candidates::forget_at_or_below(sql, &folders)?;
        crate::folder_scans::forget_discovery_at_or_below(sql, &folders)?;
        removed.extend(crate::release_groupings::forget_at_or_below(sql, &folders)?);
        crate::import_state::forget_at_or_below(sql, &folders)?;
    }
    Ok(removed)
}

#[cfg(test)]
#[path = "removal_tests.rs"]
pub mod tests;
