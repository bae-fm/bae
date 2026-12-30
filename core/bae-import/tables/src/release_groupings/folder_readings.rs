//! How a folder reads: kept as separate releases or combined as one, by the
//! person or by the scan's own reading. A reading is the grouping anchored at
//! the folder, so it lives in `release_grouping` with the groupings it is one
//! kind of; a person's reading is never replaced by the scan's.

use super::fragments::Groupings;
use super::{decision_of, *};
use crate::watched_folders::relative_below;
use bae_import_base::folder_scanner::{FolderReleaseDecisionAuthor, FolderReleaseDecisions};
use bae_import_base::grouping::FolderReadingRefusal;
use bae_store::WriteStatements;

// A folder's reading, under the key `:grouping` when none is stored yet.
coven::write!(
    StoreAnchoredGrouping(
        grouping: &'p CandidateKey,
        anchor: &'p [u8],
        combined: bool,
        author: &'static str,
    ),
    r#"
    INSERT INTO release_grouping (key, anchor_folder, combined, author)
    VALUES (:grouping, :anchor, :combined, :author)
    ON CONFLICT (anchor_folder) DO UPDATE SET
        combined = excluded.combined, author = excluded.author
    WHERE excluded.author = 'user' OR release_grouping.author != 'user'
"#
);

// The grouping anchored at the folder `anchor`.
coven::read!(
    AnchoredGrouping(anchor: Vec<u8>) { key: CandidateKey },
    r#"
    SELECT grouping.key
    FROM release_grouping AS grouping
    WHERE grouping.anchor_folder = :anchor
"#
);

// Whether two releases or more are read from the folder `folder` under the
// watched folder `root`, or from folders below it.
coven::read!(
    FolderReadingCombinable(root: Vec<u8>, folder: Vec<u8>, below_first: Vec<u8>, below_past: Vec<u8>) {
        combinable: bool
    },
    r#"
    SELECT COUNT(*) >= 2 AS combinable
    FROM (SELECT 1
          FROM @crate::folder_scans::row_fragments::HeldFolderReleases AS scan
          WHERE scan.watched_folder_path = :root
            AND scan.folder >= :folder AND scan.folder < :below_past
          AND (scan.folder = :folder OR scan.folder >= :below_first)
          LIMIT 2)
"#
);

// Whether the release read from the folder `folder` under the watched folder
// `root` is a grouping's.
coven::read!(
    FolderReadingSeparable(root: Vec<u8>, folder: Vec<u8>) { separable: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM @crate::folder_scans::row_fragments::HeldFolderReleases AS scan
        WHERE scan.watched_folder_path = :root AND scan.folder = :folder
          AND scan.grouping_key IS NOT NULL
    ) AS separable
"#
);

// The releases read from the folder `folder` under the watched folder `root`,
// or from folders below it.
coven::read!(
    ScannedReleasesAtOrBelow(root: Vec<u8>, folder: Vec<u8>, below_first: Vec<u8>, below_past: Vec<u8>) {
        path: CandidateKey
    },
    r#"
    SELECT scan.path
    FROM @crate::folder_scans::row_fragments::HeldFolderReleases AS scan
    WHERE scan.watched_folder_path = :root
      AND scan.folder >= :folder AND scan.folder < :below_past
          AND (scan.folder = :folder OR scan.folder >= :below_first)
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::write!(
    PlantUnscannedFolderReading(folder: &'p [u8]),
    r#"
    INSERT INTO release_grouping (key, anchor_folder, combined, author)
    VALUES (CAST('grouping:damaged' AS BLOB), :folder, 1, 'user')
"#
);

/// Store the grouping `grouping` anchored at the folder `key` names; a
/// heuristic reading never replaces the person's. A folder's grouping keeps
/// its key while stored, since its release is addressed by it, so a reading
/// naming a different key is stale and refused.
pub(crate) fn store_folder_reading(
    sql: &WriteContext<'_>,
    key: &FolderReleaseDecisionKey,
    decision: bae_import_base::folder_scanner::FolderReleaseDecision,
    author: bae_import_base::folder_scanner::FolderReleaseDecisionAuthor,
    grouping: &CandidateKey,
) -> Result<(), bae_import_base::ImportError> {
    // The walk reads folders below a watched folder, never the watched
    // folder itself.
    assert!(
        !key.relative_folder.is_root(),
        "{} is never a release, so it has no reading to store",
        coven::path_text(&key.watched_folder_path)
    );
    let author = match author {
        bae_import_base::folder_scanner::FolderReleaseDecisionAuthor::User => "user",
        bae_import_base::folder_scanner::FolderReleaseDecisionAuthor::Heuristic => "heuristic",
    };
    let combined = matches!(
        decision,
        bae_import_base::folder_scanner::FolderReleaseDecision::CombineAsOneRelease
    );
    let anchor =
        bae_import_base::watched_path::folder_below(&key.watched_folder_path, &key.relative_folder);
    let covering = crate::watched_folders::require_watched(sql, &anchor)?;
    if covering.as_os_str() != key.watched_folder_path.as_os_str() {
        return Err(FolderReadingRefusal::WatchedElsewhere {
            folder: anchor,
            watched: covering,
            named: key.watched_folder_path.clone(),
        }
        .into());
    }
    let anchor = coven::path_bytes(&anchor);
    sql.run(&StoreAnchoredGroupingParams { grouping, anchor: &anchor, combined, author })?;
    let stored = bae_store::statement_row(sql, &AnchoredGroupingParams { anchor })?.key;
    if &stored != grouping {
        return Err(FolderReadingRefusal::GroupedElsewhere {
            folder: key.relative_folder.text().to_string(),
            stored,
            grouping: grouping.clone(),
        }
        .into());
    }
    Ok(())
}

/// The folder readings `anchored`, the groupings anchored below the watched
/// folder `watched_folder_path`, store, by path below it.
pub fn folder_release_decisions(
    watched_folder_path: &Path,
    anchored: Vec<Groupings>,
) -> Result<FolderReleaseDecisions, DbError> {
    let mut readings = HashMap::new();
    for stored in anchored {
        let Some(anchor) = stored.anchor_folder else {
            return Err(DbError::unreadable(
                "release_grouping.anchor_folder of a grouping read by its anchor",
                stored.stored_key,
            ));
        };
        let folder = crate::path_column::decode(anchor)?;
        bae_import_base::watched_path::validate_stored_folder(&folder)
            .map_err(|_refused| DbError::unreadable("release_grouping.anchor_folder", &folder))?;
        let path = relative_below(watched_folder_path, &folder)?;
        let author = match stored.author.as_str() {
            "user" => FolderReleaseDecisionAuthor::User,
            "heuristic" => FolderReleaseDecisionAuthor::Heuristic,
            other => return Err(DbError::unreadable("release_grouping.author", other)),
        };
        readings.insert(
            path,
            bae_import_base::folder_scanner::FolderReading {
                decision: decision_of(stored.combined),
                author,
                grouping: stored.stored_key,
            },
        );
    }
    Ok(FolderReleaseDecisions::new(readings))
}

pub(crate) fn validate_decision_key_ownership(
    watched_folder_path: &Path,
    key: &FolderReleaseDecisionKey,
) -> Result<(), FolderReadingRefusal> {
    if key.watched_folder_path.as_os_str() != watched_folder_path.as_os_str() {
        return Err(FolderReadingRefusal::OtherRoot {
            decision_root: key.watched_folder_path.clone(),
            root: watched_folder_path.to_path_buf(),
        });
    }
    Ok(())
}

/// Refuse the person's decision about how `folder` under the watched folder
/// `watched_folder_path` reads, inside its write, while an import owns a
/// release read from it or from a folder below it, or a combination that takes
/// one in.
pub(crate) fn require_no_import_at_or_below(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    folder: &Path,
) -> Result<(), bae_import_base::ImportError> {
    let (below_first, below_past) = bae_import_base::watched_path::paths_below(folder);
    let releases = ScannedReleasesAtOrBelowParams {
        root: coven::path_bytes(watched_folder_path),
        folder: coven::path_bytes(folder),
        below_first: below_first.clone(),
        below_past: below_past.clone(),
    };
    let groupings =
        GroupingsAtOrBelowParams { root: coven::path_bytes(folder), below_first, below_past };
    let releases = bae_store::statement_rows(sql, &releases)?.into_iter().map(|row| row.path);
    let groupings = bae_store::statement_rows(sql, &groupings)?.into_iter().map(|row| row.key);
    for key in releases.chain(groupings) {
        require_no_import(&crate::import_state::load_standing_on(sql, &key)?.facts())?;
    }
    Ok(())
}

/// End the checks owed to the releases read from `folder` or a folder below it
/// under the watched folder `watched_folder_path`, inside the write of the
/// person's decision about how that folder reads.
pub(crate) fn end_picture_checks_at_or_below(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    folder: &Path,
) -> Result<(), DbError> {
    let (below_first, below_past) = bae_import_base::watched_path::paths_below(folder);
    let releases = ScannedReleasesAtOrBelowParams {
        root: coven::path_bytes(watched_folder_path),
        folder: coven::path_bytes(folder),
        below_first,
        below_past,
    };
    for release in bae_store::statement_rows(sql, &releases)? {
        crate::import_state::delete_picture_check_of_candidate_on(sql, &release.path)?;
    }
    Ok(())
}

impl ImportTables {
    /// Store the reading a scan settled on for one folder under the grouping
    /// key the scan gave it, without a new scan generation. A user's reading
    /// is kept; the write fails when the folder is stored under another key.
    pub async fn record_scanned_folder_release_decision(
        &self,
        key: &FolderReleaseDecisionKey,
        decision: FolderReleaseDecision,
        grouping: &CandidateKey,
    ) -> Result<(), bae_import_base::ImportError> {
        let key = key.clone();
        let grouping = grouping.clone();
        self.store
            .write(move |sql| {
                store_folder_reading(
                    &sql,
                    &key,
                    decision,
                    FolderReleaseDecisionAuthor::Heuristic,
                    &grouping,
                )
            })
            .await
    }

    /// The grouping the folder `folder` is read as, by the groupings' anchor
    /// index; `None` when no reading of it is stored.
    pub async fn folder_reading_grouping(
        &self,
        folder: &FolderReleaseDecisionKey,
    ) -> Result<Option<CandidateKey>, DbError> {
        let anchor = coven::path_bytes(&bae_import_base::watched_path::folder_below(
            &folder.watched_folder_path,
            &folder.relative_folder,
        ));
        self.store
            .read(move |sql| {
                let grouping =
                    bae_store::statement_optional(&sql, &AnchoredGroupingParams { anchor })?;
                Ok(grouping.map(|grouping| grouping.key))
            })
            .await
    }

    /// Whether reading the folder at `key` as `decision` is something the
    /// stored scan offers: combined when two releases or more are read from
    /// it or below it, separate when the release read from it is its
    /// grouping. Read by the candidates' folder index.
    pub async fn folder_reading_offered(
        &self,
        key: &FolderReleaseDecisionKey,
        decision: bae_import_base::folder_scanner::FolderReleaseDecision,
    ) -> Result<bool, DbError> {
        let folder = bae_import_base::watched_path::folder_below(
            &key.watched_folder_path,
            &key.relative_folder,
        );
        let (below_first, below_past) = bae_import_base::watched_path::paths_below(&folder);
        let folder = coven::path_bytes(&folder);
        let root = coven::path_bytes(&key.watched_folder_path);
        self.store
            .read(move |sql| match decision {
                bae_import_base::folder_scanner::FolderReleaseDecision::CombineAsOneRelease => {
                    let releases =
                        FolderReadingCombinableParams { root, folder, below_first, below_past };
                    Ok(bae_store::statement_row(&sql, &releases)?.combinable)
                }
                bae_import_base::folder_scanner::FolderReleaseDecision::KeepAsSeparateReleases => {
                    let releases = FolderReadingSeparableParams { root, folder };
                    Ok(bae_store::statement_row(&sql, &releases)?.separable)
                }
            })
            .await
    }

    /// The keys of the scanned releases read from `folder` or a folder below
    /// it under the watched folder `watched_folder_path`, by the candidates'
    /// folder index.
    pub async fn scanned_release_keys_at_or_below(
        &self,
        watched_folder_path: &Path,
        folder: &Path,
    ) -> Result<std::collections::BTreeSet<CandidateKey>, DbError> {
        let (below_first, below_past) = bae_import_base::watched_path::paths_below(folder);
        let (root, folder) = (coven::path_bytes(watched_folder_path), coven::path_bytes(folder));
        self.store
            .read(move |sql| {
                let releases =
                    ScannedReleasesAtOrBelowParams { root, folder, below_first, below_past };
                Ok(bae_store::statement_rows(&sql, &releases)?
                    .into_iter()
                    .map(|release| release.path)
                    .collect())
            })
            .await
    }

    /// Plant damage for a test: a folder reading anchored at `folder`, a
    /// path no scan spells (one with a `.` part, say). Every reading is
    /// stored at the folder a scan read, so no write stores one; a damaged
    /// store holds one, and the readings' read checks for it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn plant_unscanned_folder_reading_for_test(
        &self,
        folder: &Path,
    ) -> Result<(), DbError> {
        let folder = coven::path_bytes(folder);
        self.store
            .call(move |sql| {
                sql.run(&PlantUnscannedFolderReadingParams { folder: &folder })?;
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "folder_readings_tests.rs"]
pub mod tests;
