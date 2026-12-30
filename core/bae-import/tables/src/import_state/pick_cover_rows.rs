//! The cover of the pressing identification picked, while the candidate's
//! draft does not have it: still to fetch, or failed
//! (`import_candidate_pick_cover`). Its table is `pick_cover_rows.sql`, which
//! every device's library holds.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::CoverEntry;
use bae_catalogs::search::SourceFailure;
use bae_diagnostics::{category_column, UiError, UiErrorCategory};
use bae_import_base::cover_art::PreparedCover;
use bae_store::{statement_optional, statement_rows, WriteStatements as _};

/// The cover of a candidate's picked pressing that its draft does not have.
#[derive(Debug, Clone, PartialEq)]
pub struct PickCover {
    /// Names one fetch: a write of a fetch that ended finds another, or none.
    pub fetch_id: String,
    /// The copy of the candidate's files that an import after the fetch is of.
    pub candidate_key: bae_import_base::CandidateKey,
    /// The covers to try, in their order, until one gives a picture; never
    /// empty (`bae_catalogs::source_release::pick_covers`).
    pub covers: Vec<CoverEntry>,
    pub state: PickCoverState,
    /// The answer that picked the pressing is still to be checked against the
    /// folder's pictures, or a decision ended that check: the fetch starts no
    /// automatic import.
    pub unchecked: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PickCoverState {
    ToFetch {
        /// A person asked for the candidate to be imported once the fetch
        /// ends.
        import_asked: bool,
        /// The person retried a fetch that failed, which "Import
        /// automatically when identified" starts no import after.
        retried: bool,
    },
    Failed {
        error: UiError,
        /// The catalog whose cover the fetch failed at; `None` where it
        /// failed at no entry's picture.
        catalog: Option<Catalog>,
    },
}

impl PickCover {
    /// What a pane says of a failed fetch; `None` while it is to fetch.
    pub fn failure(&self) -> Option<bae_identify::CoverFailure> {
        let PickCoverState::Failed { error, catalog } = &self.state else {
            return None;
        };
        let UiError::Diagnostic { category, .. } = error;
        Some(match (category, catalog) {
            (UiErrorCategory::CatalogLookupFailed { catalog: _, failure }, Some(source)) => {
                bae_identify::CoverFailure::Lookup(SourceFailure {
                    source: *source,
                    failure: failure.clone(),
                })
            }
            _ => bae_identify::CoverFailure::Other(error.clone()),
        })
    }
}

/// How a fetch of a pick's cover ended.
#[derive(Debug, Clone)]
pub enum PickCoverFetched {
    Image(PreparedCover),
    /// No entry gave a picture.
    Nothing,
    Failed {
        error: UiError,
        /// The catalog whose cover it failed at.
        catalog: Option<Catalog>,
    },
}

/// What an ended fetch leaves to decide: whether the candidate is imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndedPickCover {
    pub candidate_key: bae_import_base::CandidateKey,
    pub import_asked: bool,
    pub retried: bool,
    pub unchecked: bool,
}

impl EndedPickCover {
    /// What ending `pick` leaves to decide; `None` for one that was not to
    /// fetch, whose import was decided when it failed.
    pub fn of(pick: &PickCover) -> Option<Self> {
        match pick.state {
            PickCoverState::ToFetch { import_asked, retried } => Some(Self {
                candidate_key: pick.candidate_key.clone(),
                import_asked,
                retried,
                unchecked: pick.unchecked,
            }),
            PickCoverState::Failed { .. } => None,
        }
    }
}

/// A cover to fetch, with the content it is of.
#[derive(Debug, Clone, PartialEq)]
pub struct PickCoverFetch {
    pub content_hash: String,
    pub pick: PickCover,
}

// Each pick's cover as one JSON value, by the content hash it is of.
coven::fragment!(
    PickCoverRow { pick_cover: String, pick_cover_hash: sql, pick_cover_to_fetch: sql },
    r#"
    SELECT pick.content_hash AS pick_cover_hash, pick.error IS NULL AS pick_cover_to_fetch,
        json_object('fetch_id', pick.fetch_id, 'candidate_key', hex(pick.candidate_key),
            'covers', json(pick.covers), 'import_asked', pick.import_asked,
            'retried', pick.retried, 'unchecked', pick.unchecked, 'error', pick.error,
            'category', pick.category, 'failed_catalog', pick.failed_catalog)
            AS pick_cover
    FROM import_candidate_pick_cover AS pick
"#
);

// The content hashes whose pick's cover an Import waits for.
coven::fragment!(
    PickCoverImportAsked { asked_hash: sql },
    r#"
    SELECT pick.content_hash AS asked_hash
    FROM import_candidate_pick_cover AS pick
    WHERE pick.import_asked = 1
"#
);

coven::read!(
    PickCoverOf(content_hash: String),
    r#"
    SELECT pick.*
    FROM @crate::import_state::pick_cover_rows::PickCoverRow AS pick
    WHERE pick.pick_cover_hash = :content_hash
"#
);

coven::read!(
    PickCoversToFetch { content_hash: String, pick_cover: String },
    r#"
    SELECT pick.pick_cover_hash AS content_hash, pick.pick_cover
    FROM @crate::import_state::pick_cover_rows::PickCoverRow AS pick
    WHERE pick.pick_cover_to_fetch
    ORDER BY pick.pick_cover_hash
"#
);

coven::write!(
    UpsertPickCover(
        content_hash: &'p str,
        fetch_id: &'p str,
        candidate_key: &'p bae_import_base::CandidateKey,
        covers: String,
        import_asked: Option<bool>,
        retried: Option<bool>,
        unchecked: bool,
        error: Option<&'p str>,
        category: Option<String>,
        failed_catalog: Option<&'static str>,
    ),
    r#"
    INSERT INTO import_candidate_pick_cover
        (content_hash, fetch_id, candidate_key, covers, import_asked, retried, unchecked, error,
         category, failed_catalog)
    VALUES (:content_hash, :fetch_id, :candidate_key, :covers, :import_asked, :retried, :unchecked,
        :error, :category, :failed_catalog)
    ON CONFLICT (content_hash) DO UPDATE SET
        fetch_id = excluded.fetch_id, candidate_key = excluded.candidate_key,
        covers = excluded.covers, import_asked = excluded.import_asked,
        retried = excluded.retried, unchecked = excluded.unchecked, error = excluded.error,
        category = excluded.category, failed_catalog = excluded.failed_catalog
"#
);

coven::write!(
    MarkPickCoverChecked(content_hash: &'p str),
    r#"
    UPDATE import_candidate_pick_cover
    SET unchecked = 0, retried = CASE WHEN error IS NULL THEN 0 END
    WHERE content_hash = :content_hash
"#
);

coven::write!(
    DeletePickCover(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_pick_cover WHERE content_hash = :content_hash
"#
);

coven::write!(
    DeletePickCoverOfCandidate(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    DELETE FROM import_candidate_pick_cover
    WHERE content_hash IN (
        SELECT scan.content_hash
        FROM @crate::folder_scans::row_fragments::ScanContent AS scan
        WHERE scan.candidate_key = :candidate_key)
"#
);

// An import takes the draft's cover as it is: a fetch still recorded for the
// candidate's files, which nothing runs, is over.
coven::write!(
    DeletePickCoverToFetchOfCandidate(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    DELETE FROM import_candidate_pick_cover
    WHERE error IS NULL
      AND content_hash IN (
        SELECT scan.content_hash
        FROM @crate::folder_scans::row_fragments::ScanContent AS scan
        WHERE scan.candidate_key = :candidate_key)
"#
);

coven::write!(
    ForgetImportsAskedAfterPickCovers(content_hash: Option<&'p str>),
    r#"
    UPDATE import_candidate_pick_cover
    SET import_asked = 0
    WHERE error IS NULL AND (:content_hash IS NULL OR content_hash = :content_hash)
"#
);

coven::write!(
    AskImportAfterPickCover(
        content_hash: &'p str,
        candidate_key: &'p bae_import_base::CandidateKey,
    ),
    r#"
    UPDATE import_candidate_pick_cover
    SET import_asked = 1, candidate_key = :candidate_key
    WHERE content_hash = :content_hash AND error IS NULL
"#
);

#[derive(serde::Deserialize)]
struct StoredPickCover {
    fetch_id: String,
    candidate_key: String,
    covers: Vec<CoverEntry>,
    import_asked: Option<i64>,
    retried: Option<i64>,
    unchecked: i64,
    error: Option<String>,
    category: Option<String>,
    failed_catalog: Option<String>,
}

/// The pick's cover that the JSON value `json` of a row holds.
pub(super) fn pick_cover_of(json: &str) -> Result<PickCover, DbError> {
    let stored: StoredPickCover = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("a pick's cover", json, error))?;
    let candidate_key = hex::decode(&stored.candidate_key)
        .map_err(|error| DbError::unreadable("a pick cover's candidate key", error.to_string()))?;
    let failed_catalog = stored
        .failed_catalog
        .map(|catalog| {
            Catalog::from_str(&catalog).map_err(|_unknown| {
                DbError::unreadable("import_candidate_pick_cover.failed_catalog", &catalog)
            })
        })
        .transpose()?;
    let state = match (stored.import_asked, stored.retried, stored.error, stored.category) {
        (Some(import_asked), Some(retried), None, None) => {
            PickCoverState::ToFetch { import_asked: import_asked != 0, retried: retried != 0 }
        }
        (None, None, Some(error), Some(category)) => PickCoverState::Failed {
            error: super::error_of(error, &category, "import_candidate_pick_cover.category")?,
            catalog: failed_catalog,
        },
        _ => return Err(DbError::unreadable("a pick cover's state", json)),
    };
    Ok(PickCover {
        fetch_id: stored.fetch_id,
        candidate_key: candidate_key.into(),
        covers: stored.covers,
        state,
        unchecked: stored.unchecked != 0,
    })
}

/// The pick's cover of the content `content_hash`, on the connection the
/// caller holds.
pub(super) fn load_pick_cover_on(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
) -> Result<Option<PickCover>, DbError> {
    statement_optional(sql, &PickCoverOfParams { content_hash: content_hash.to_string() })?
        .map(|row| pick_cover_of(&row.pick.pick_cover))
        .transpose()
}

/// Store `pick` as the cover of the content `content_hash`'s pick.
pub(super) fn store_pick_cover(
    sql: &WriteContext<'_>,
    content_hash: &str,
    pick: &PickCover,
) -> Result<(), DbError> {
    let PickCover { fetch_id, candidate_key, covers, state, unchecked } = pick;
    let covers =
        serde_json::to_string(covers).map_err(|error| DbError::encode("a pick's covers", error))?;
    let (import_asked, retried, error, category, failed_catalog) = match state {
        PickCoverState::ToFetch { import_asked, retried } => {
            (Some(*import_asked), Some(*retried), None, None, None)
        }
        PickCoverState::Failed {
            error: UiError::Diagnostic { category, detail, fields: _ },
            catalog,
        } => (
            None,
            None,
            Some(detail.as_str()),
            Some(category_column(category.clone())),
            catalog.map(|catalog| catalog.as_str()),
        ),
    };
    sql.run(&UpsertPickCoverParams {
        content_hash,
        fetch_id,
        candidate_key,
        covers,
        import_asked,
        retried,
        unchecked: *unchecked,
        error,
        category,
        failed_catalog,
    })?;
    Ok(())
}

/// Record that the check of the answer that picked the pressing is over, so
/// that the fetch decides an automatic import as any pick's does. A person's
/// retry of the cover before then held back no import, since none was decided.
pub(super) fn mark_pick_cover_checked(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&MarkPickCoverCheckedParams { content_hash })?;
    Ok(())
}

/// Forget the cover of the content `content_hash`'s pick.
pub(super) fn delete_pick_cover(sql: &WriteContext<'_>, content_hash: &str) -> Result<(), DbError> {
    sql.run(&DeletePickCoverParams { content_hash })?;
    Ok(())
}

/// Forget the cover of the content `content_hash`'s pick, and return what its
/// fetch leaves to decide; `None` when none was to fetch.
pub(super) fn end_pick_cover_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<Option<EndedPickCover>, DbError> {
    let ended = load_pick_cover_on(sql, content_hash)?.as_ref().and_then(EndedPickCover::of);
    delete_pick_cover(sql, content_hash)?;
    Ok(ended)
}

/// Ask for the candidate at `candidate_key` to be imported once the fetch of
/// the content `content_hash`'s cover ends; `false`, asking nothing, when
/// none is to fetch. A person's Import ends an owed check.
pub(super) fn ask_import_after_pick_cover_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    candidate_key: &bae_import_base::CandidateKey,
) -> Result<bool, DbError> {
    let asked = sql.run(&AskImportAfterPickCoverParams { content_hash, candidate_key })? == 1;
    if asked {
        super::picture_check_rows::delete_picture_check_on(sql, content_hash)?;
    }
    Ok(asked)
}

/// Forget the cover still to fetch of the files the scan holds at
/// `candidate_key`, inside the write of the import that claims them.
pub(super) fn delete_pick_cover_to_fetch_of_candidate(
    sql: &WriteContext<'_>,
    candidate_key: &bae_import_base::CandidateKey,
) -> Result<(), DbError> {
    sql.run(&DeletePickCoverToFetchOfCandidateParams { candidate_key })?;
    Ok(())
}

/// Forget the cover of the pick of the files the scan holds at
/// `candidate_key`.
pub(crate) fn delete_pick_cover_of_candidate(
    sql: &WriteContext<'_>,
    candidate_key: &bae_import_base::CandidateKey,
) -> Result<(), DbError> {
    sql.run(&DeletePickCoverOfCandidateParams { candidate_key })?;
    Ok(())
}

impl ImportTables {
    /// Every cover still to fetch, which a library that opens fetches.
    pub async fn pick_covers_to_fetch(&self) -> Result<Vec<PickCoverFetch>, DbError> {
        self.store
            .read(move |sql| {
                statement_rows(&sql, &PickCoversToFetchParams {})?
                    .into_iter()
                    .map(|row| {
                        Ok(PickCoverFetch {
                            content_hash: row.content_hash,
                            pick: pick_cover_of(&row.pick_cover)?,
                        })
                    })
                    .collect()
            })
            .await
    }

    /// The pick's cover of the content `content_hash`.
    pub async fn load_pick_cover(&self, content_hash: &str) -> Result<Option<PickCover>, DbError> {
        let content_hash = content_hash.to_string();
        self.store.read(move |sql| load_pick_cover_on(&sql, &content_hash)).await
    }

    /// Forget that Import was asked of the cover to fetch of `content_hash`,
    /// or of each one for `None`.
    pub async fn forget_imports_asked_after_pick_covers(
        &self,
        content_hash: Option<&str>,
    ) -> Result<(), DbError> {
        let content_hash = content_hash.map(str::to_string);
        self.store
            .write(move |sql| {
                sql.run(&ForgetImportsAskedAfterPickCoversParams {
                    content_hash: content_hash.as_deref(),
                })?;
                Ok::<_, DbError>(())
            })
            .await
    }

    /// Ask for the candidate at `candidate_key` to be imported once its
    /// pick's cover is fetched; `false`, asking nothing, when no cover of the
    /// content `content_hash` is to fetch.
    pub async fn ask_import_after_pick_cover(
        &self,
        content_hash: &str,
        candidate_key: &bae_import_base::CandidateKey,
    ) -> Result<bool, DbError> {
        let content_hash = content_hash.to_string();
        let candidate_key = candidate_key.clone();
        self.store
            .write(move |sql| ask_import_after_pick_cover_on(&sql, &content_hash, &candidate_key))
            .await
    }

    /// End the fetch `fetch_id` of the cover of the content `content_hash`
    /// with `fetched`, in one write: the picture goes into the draft, and a
    /// failure into the row. `None`, writing nothing, when that fetch is not
    /// to fetch any more: a decision ended it. The draft's other edits since
    /// the pick do not.
    pub async fn end_pick_cover_fetch(
        &self,
        content_hash: &str,
        fetch_id: &str,
        fetched: PickCoverFetched,
    ) -> Result<Option<EndedPickCover>, DbError> {
        let content_hash = content_hash.to_string();
        let fetch_id = fetch_id.to_string();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let Some(mut pick) = load_pick_cover_on(sql, &content_hash)? else {
                    return Ok::<_, DbError>(None);
                };
                if pick.fetch_id != fetch_id {
                    return Ok(None);
                }
                let Some(ended) = EndedPickCover::of(&pick) else {
                    return Ok(None);
                };
                match &fetched {
                    PickCoverFetched::Image(cover) => {
                        super::cover_rows::save_cover(sql, &content_hash, cover)?;
                        delete_pick_cover(sql, &content_hash)?;
                        super::picture_check_rows::mark_cover_fetch_ended_on(sql, &content_hash)?;
                    }
                    PickCoverFetched::Nothing => {
                        delete_pick_cover(sql, &content_hash)?;
                        super::picture_check_rows::mark_cover_fetch_ended_on(sql, &content_hash)?;
                    }
                    PickCoverFetched::Failed { error, catalog } => {
                        pick.state =
                            PickCoverState::Failed { error: error.clone(), catalog: *catalog };
                        store_pick_cover(sql, &content_hash, &pick)?;
                    }
                }
                Ok(Some(ended))
            })
            .await
    }

    /// Fetch again a cover whose fetch failed, as the fetch `fetch_id`, for
    /// an import after it of the candidate at `candidate_key`; `None` when no
    /// failed cover of the content `content_hash` is stored.
    pub async fn retry_pick_cover(
        &self,
        content_hash: &str,
        candidate_key: &bae_import_base::CandidateKey,
        fetch_id: String,
    ) -> Result<Option<PickCoverFetch>, DbError> {
        let content_hash = content_hash.to_string();
        let candidate_key = candidate_key.clone();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let Some(mut pick) = load_pick_cover_on(sql, &content_hash)? else {
                    return Ok::<_, DbError>(None);
                };
                if !matches!(pick.state, PickCoverState::Failed { .. }) {
                    return Ok(None);
                }
                pick.fetch_id = fetch_id.clone();
                pick.candidate_key = candidate_key.clone();
                pick.state = PickCoverState::ToFetch { import_asked: false, retried: true };
                store_pick_cover(sql, &content_hash, &pick)?;
                Ok(Some(PickCoverFetch { content_hash: content_hash.clone(), pick }))
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// Refuse every change of a stored cover of a pick, in the library file in
    /// `directory`, as a full disk would.
    pub async fn refuse_pick_cover_changes_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_pick_cover",
                "CREATE TRIGGER refuse_pick_cover_changes BEFORE UPDATE ON \
                 import_candidate_pick_cover \
                 BEGIN SELECT RAISE(ABORT, 'planted: the disk is full'); END;",
            )
        })
        .await;
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// Damage each stored cover of a pick, in the library file in
    /// `directory`, so that none can be read.
    pub async fn damage_pick_covers_for_test(directory: &std::path::Path) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_pick_cover",
                "UPDATE import_candidate_pick_cover SET covers = '[{}]';",
            )
        })
        .await;
    }
}
