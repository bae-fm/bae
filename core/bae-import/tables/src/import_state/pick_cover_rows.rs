//! The cover of the pressing identification picked, while the candidate's
//! draft does not have it: still to fetch, or failed
//! (`import_candidate_pick_cover`). Its table is `pick_cover_rows.sql`, which
//! every device's library holds.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverEntry, RemoteImage, RemoteImageSet};
use bae_catalogs::search::SourceFailure;
use bae_diagnostics::{category_column, UiError, UiErrorCategory};
use bae_import_base::candidate_standing::IdentificationChange;
use bae_import_base::cover_art::{PickFetch, PreparedCover};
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
    /// The fetches that this one replaced and that have not ended: the draft
    /// takes a picture one of them brings, so this fetch's end is stored after
    /// theirs.
    pub replaced: Vec<ReplacedPickFetch>,
    pub state: PickCoverState,
    /// Whether "Import automatically when identified" may import once the
    /// fetch ends.
    pub automatic_import: AutomaticImport,
}

/// A fetch of a pick's cover that another replaced before it ended.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReplacedPickFetch {
    pub fetch_id: String,
    /// The covers of it that the list of the fetch that replaced it has too,
    /// in its order: what it can still bring the draft.
    pub covers: Vec<CoverEntry>,
}

/// Whether "Import automatically when identified" may import a candidate once
/// the fetch of its pick's cover ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutomaticImport {
    Allowed,
    /// Not while the answer that picked the pressing is still to be checked
    /// against the folder's pictures: that check's write allows it, and a
    /// decision that ends the check leaves it so.
    AwaitsCheck,
    /// Not after the person retried a failed fetch or cancelled an
    /// identification, or after a later run was admitted.
    Held,
}

impl AutomaticImport {
    fn column(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::AwaitsCheck => "awaits_check",
            Self::Held => "held",
        }
    }

    fn of_column(column: &str) -> Result<Self, DbError> {
        match column {
            "allowed" => Ok(Self::Allowed),
            "awaits_check" => Ok(Self::AwaitsCheck),
            "held" => Ok(Self::Held),
            other => Err(DbError::unreadable("a pick cover's automatic import", other)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum PickCoverState {
    ToFetch {
        /// A person asked for the candidate to be imported once the fetch
        /// ends.
        import_asked: bool,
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

/// The picture a fetch of a pick's cover brought, with the entry of its list
/// that gave it.
#[derive(Debug, Clone)]
pub struct PickPicture {
    pub entry: CoverEntry,
    pub image: RemoteImageSet,
    pub source: Catalog,
    pub fetched: RemoteImage,
}

/// How a fetch of a pick's cover ended.
#[derive(Debug, Clone)]
pub enum PickCoverFetched {
    Image(PickPicture),
    /// No entry gave a picture.
    Nothing,
    Failed {
        error: UiError,
        /// The catalog whose cover it failed at.
        catalog: Option<Catalog>,
    },
}

/// What the write of a fetch's end did.
#[derive(Debug, Default)]
pub struct PickCoverEnd {
    /// What the end of the pick's fetch leaves to decide; `None` for a fetch
    /// that a decision ended or another replaced.
    pub ended: Option<EndedPickCover>,
    /// The entry of a picture that a replaced fetch brought and the draft did
    /// not take, since the list that replaced it does not have it.
    pub dropped: Option<CoverEntry>,
}

/// What an ended fetch leaves to decide: whether the candidate is imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndedPickCover {
    pub candidate_key: bae_import_base::CandidateKey,
    pub import_asked: bool,
    pub automatic_import: AutomaticImport,
}

impl EndedPickCover {
    /// What ending `pick` leaves to decide; `None` for one that was not to
    /// fetch, whose import was decided when it failed.
    pub fn of(pick: &PickCover) -> Option<Self> {
        match pick.state {
            PickCoverState::ToFetch { import_asked } => Some(Self {
                candidate_key: pick.candidate_key.clone(),
                import_asked,
                automatic_import: pick.automatic_import,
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
            'covers', json(pick.covers), 'replaced', json(pick.replaced),
            'import_asked', pick.import_asked, 'automatic_import', pick.automatic_import,
            'error', pick.error,
            'category', pick.category, 'failed_catalog', pick.failed_catalog)
            AS pick_cover
    FROM import_candidate_pick_cover AS pick
"#
);

// The keys a scan holds the files `content_hash` at.
coven::read!(
    ScanKeysOfContent(content_hash: String) { candidate_key: bae_import_base::CandidateKey },
    r#"
    SELECT scan.candidate_key
    FROM @crate::folder_scans::row_fragments::ScanContent AS scan
    WHERE scan.content_hash = :content_hash
    ORDER BY scan.candidate_key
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
        replaced: String,
        import_asked: Option<bool>,
        automatic_import: &'static str,
        error: Option<&'p str>,
        category: Option<String>,
        failed_catalog: Option<&'static str>,
    ),
    r#"
    INSERT INTO import_candidate_pick_cover
        (content_hash, fetch_id, candidate_key, covers, replaced, import_asked, automatic_import,
         error, category, failed_catalog)
    VALUES (:content_hash, :fetch_id, :candidate_key, :covers, :replaced, :import_asked,
        :automatic_import, :error, :category, :failed_catalog)
    ON CONFLICT (content_hash) DO UPDATE SET
        fetch_id = excluded.fetch_id, candidate_key = excluded.candidate_key,
        covers = excluded.covers, replaced = excluded.replaced,
        import_asked = excluded.import_asked, automatic_import = excluded.automatic_import,
        error = excluded.error, category = excluded.category,
        failed_catalog = excluded.failed_catalog
"#
);

coven::write!(
    MarkPickCoverChecked(content_hash: &'p str),
    r#"
    UPDATE import_candidate_pick_cover SET automatic_import = 'allowed'
    WHERE content_hash = :content_hash AND automatic_import = 'awaits_check'
"#
);

coven::write!(
    HoldPickCoverImport(content_hash: &'p str),
    r#"
    UPDATE import_candidate_pick_cover
    SET automatic_import = 'held', import_asked = CASE WHEN error IS NULL THEN 0 END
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

/// A pick's cover as JSON holds it: a row of its table as
/// [`PickCoverRow`] selects it, and the earlier state's of an owed check.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct StoredPickCover {
    fetch_id: String,
    candidate_key: String,
    covers: Vec<CoverEntry>,
    replaced: Vec<ReplacedPickFetch>,
    import_asked: Option<i64>,
    automatic_import: String,
    error: Option<String>,
    category: Option<String>,
    failed_catalog: Option<String>,
}

impl StoredPickCover {
    pub(super) fn of(pick: &PickCover) -> Self {
        let (import_asked, error, category, failed_catalog) = state_columns(&pick.state);
        Self {
            fetch_id: pick.fetch_id.clone(),
            candidate_key: hex::encode(pick.candidate_key.as_bytes()),
            covers: pick.covers.clone(),
            replaced: pick.replaced.clone(),
            import_asked: import_asked.map(i64::from),
            automatic_import: pick.automatic_import.column().to_string(),
            error: error.map(str::to_string),
            category,
            failed_catalog: failed_catalog.map(str::to_string),
        }
    }

    pub(super) fn pick_cover(self) -> Result<PickCover, DbError> {
        let candidate_key = hex::decode(&self.candidate_key).map_err(|error| {
            DbError::unreadable("a pick cover's candidate key", error.to_string())
        })?;
        let failed_catalog = self
            .failed_catalog
            .map(|catalog| {
                Catalog::from_str(&catalog).map_err(|_unknown| {
                    DbError::unreadable("import_candidate_pick_cover.failed_catalog", &catalog)
                })
            })
            .transpose()?;
        let state = match (self.import_asked, self.error, self.category) {
            (Some(import_asked), None, None) => {
                PickCoverState::ToFetch { import_asked: import_asked != 0 }
            }
            (None, Some(error), Some(category)) => PickCoverState::Failed {
                error: super::error_of(error, &category, "import_candidate_pick_cover.category")?,
                catalog: failed_catalog,
            },
            _ => return Err(DbError::unreadable("a pick cover's state", &self.fetch_id)),
        };
        Ok(PickCover {
            fetch_id: self.fetch_id,
            candidate_key: candidate_key.into(),
            covers: self.covers,
            replaced: self.replaced,
            state,
            automatic_import: AutomaticImport::of_column(&self.automatic_import)?,
        })
    }
}

/// The columns that hold `state`: whether Import was asked, while it is to
/// fetch, or how it failed.
fn state_columns(
    state: &PickCoverState,
) -> (Option<bool>, Option<&str>, Option<String>, Option<&'static str>) {
    match state {
        PickCoverState::ToFetch { import_asked } => (Some(*import_asked), None, None, None),
        PickCoverState::Failed {
            error: UiError::Diagnostic { category, detail, fields: _ },
            catalog,
        } => (
            None,
            Some(detail.as_str()),
            Some(category_column(category.clone())),
            catalog.map(|catalog| catalog.as_str()),
        ),
    }
}

/// The pick's cover that the JSON value `json` of a row holds.
pub(super) fn pick_cover_of(json: &str) -> Result<PickCover, DbError> {
    let stored: StoredPickCover = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("a pick's cover", json, error))?;
    stored.pick_cover()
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
    let PickCover { fetch_id, candidate_key, covers, replaced, state, automatic_import } = pick;
    let covers =
        serde_json::to_string(covers).map_err(|error| DbError::encode("a pick's covers", error))?;
    let replaced = serde_json::to_string(replaced)
        .map_err(|error| DbError::encode("the fetches a pick's cover fetch replaced", error))?;
    let (import_asked, error, category, failed_catalog) = state_columns(state);
    sql.run(&UpsertPickCoverParams {
        content_hash,
        fetch_id,
        candidate_key,
        covers,
        replaced,
        import_asked,
        automatic_import: automatic_import.column(),
        error,
        category,
        failed_catalog,
    })?;
    Ok(())
}

/// Store `pick` over the cover of the content `content_hash`'s pick, as the
/// answer that picked it does: a fetch still to end that it replaces, which
/// can bring a picture `pick`'s list has, stays one whose picture the draft
/// takes.
pub(super) fn replace_pick_cover(
    sql: &WriteContext<'_>,
    content_hash: &str,
    pick: &PickCover,
) -> Result<(), DbError> {
    let mut pick = pick.clone();
    if matches!(pick.state, PickCoverState::ToFetch { .. }) {
        if let Some(old) = load_pick_cover_on(sql, content_hash)? {
            if matches!(old.state, PickCoverState::ToFetch { .. }) {
                let last = ReplacedPickFetch { fetch_id: old.fetch_id, covers: old.covers };
                pick.replaced = old
                    .replaced
                    .into_iter()
                    .chain(std::iter::once(last))
                    .filter_map(|mut replaced| {
                        replaced.covers.retain(|entry| place_of(&pick.covers, entry).is_some());
                        (!replaced.covers.is_empty()).then_some(replaced)
                    })
                    .collect();
            }
        }
    }
    store_pick_cover(sql, content_hash, &pick)
}

/// Where `covers` has `entry`.
fn place_of(covers: &[CoverEntry], entry: &CoverEntry) -> Option<usize> {
    covers.iter().position(|cover| cover.is_same_entry(entry))
}

/// Put `picture`, which the fetch `fetch_id` of `pick`'s covers or of covers
/// it replaced brought, in the draft, unless the draft has the picture of an
/// entry before it. `false`, writing nothing, when `pick`'s list does not have
/// its entry.
fn take_pick_picture(
    sql: &WriteContext<'_>,
    content_hash: &str,
    pick: &PickCover,
    fetch_id: &str,
    picture: &PickPicture,
) -> Result<bool, DbError> {
    let Some(brought) = place_of(&pick.covers, &picture.entry) else {
        return Ok(false);
    };
    let kept = super::cover_rows::load_cover_entry_on(sql, content_hash)?;
    if kept.and_then(|kept| place_of(&pick.covers, &kept)).is_some_and(|kept| kept < brought) {
        return Ok(true);
    }
    let cover = PreparedCover::Remote {
        image: picture.image.clone(),
        source: picture.source,
        fetched: picture.fetched.clone(),
        pick_fetch: Some(PickFetch {
            fetch_id: fetch_id.to_string(),
            entry: picture.entry.clone(),
        }),
    };
    super::cover_rows::save_cover(sql, content_hash, &cover)?;
    Ok(true)
}

/// Stop the fetch of the cover of the content `content_hash`'s pick from
/// starting an import, as a later run of identification does: an Import asked
/// before it is dropped with the automatic one.
pub(super) fn hold_pick_cover_import(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&HoldPickCoverImportParams { content_hash })?;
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
    /// Every cover still to fetch, with the replaced fetches that have not
    /// ended, which a library that opens fetches.
    pub async fn pick_covers_to_fetch(&self) -> Result<Vec<PickCoverFetch>, DbError> {
        self.store
            .read(move |sql| {
                let mut fetches = Vec::new();
                for row in statement_rows(&sql, &PickCoversToFetchParams {})? {
                    let pick = pick_cover_of(&row.pick_cover)?;
                    let replaced = pick.replaced.iter().map(|replaced| PickCoverFetch {
                        content_hash: row.content_hash.clone(),
                        pick: PickCover {
                            fetch_id: replaced.fetch_id.clone(),
                            candidate_key: pick.candidate_key.clone(),
                            covers: replaced.covers.clone(),
                            replaced: Vec::new(),
                            state: PickCoverState::ToFetch { import_asked: false },
                            automatic_import: AutomaticImport::Held,
                        },
                    });
                    fetches.extend(replaced);
                    fetches.push(PickCoverFetch { content_hash: row.content_hash, pick });
                }
                Ok(fetches)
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
    /// pick's cover is fetched; `None`, asking nothing, when no cover of the
    /// content `content_hash` is to fetch. The person's decision ends a later
    /// run of identification of the files, whose answer would replace what
    /// they asked to import, at each key that has them: the keys are
    /// returned. With `refuse_identifying`, refused while one of them is
    /// being identified.
    pub async fn ask_import_after_pick_cover(
        &self,
        content_hash: &str,
        candidate_key: &bae_import_base::CandidateKey,
        refuse_identifying: bool,
    ) -> Result<Option<Vec<bae_import_base::CandidateKey>>, bae_import_base::ImportError> {
        let content_hash = content_hash.to_string();
        let candidate_key = candidate_key.clone();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let keys: Vec<bae_import_base::CandidateKey> = statement_rows(
                    sql,
                    &ScanKeysOfContentParams { content_hash: content_hash.clone() },
                )?
                .into_iter()
                .map(|row| row.candidate_key)
                .collect();
                let to_fetch = load_pick_cover_on(sql, &content_hash)?
                    .is_some_and(|pick| matches!(pick.state, PickCoverState::ToFetch { .. }));
                if !to_fetch {
                    return Ok(None);
                }
                if refuse_identifying {
                    for key in &keys {
                        let standing = super::load_standing_on(sql, key)?;
                        if standing.identification.is_some_and(|stored| stored.stage.in_flight()) {
                            return Err(bae_import_base::ImportError::CandidateBeingIdentified);
                        }
                    }
                }
                if !ask_import_after_pick_cover_on(sql, &content_hash, &candidate_key)? {
                    return Ok(None);
                }
                for key in &keys {
                    super::run_rows::refuse_runs_of_on(sql, key)?;
                    super::change_identification_on(sql, key, &IdentificationChange::Ended)?;
                }
                Ok(Some(keys))
            })
            .await
    }

    /// Stop the fetch of the cover of the content `content_hash`'s pick from
    /// starting an import, as a person's cancel of an identification does.
    pub async fn hold_pick_cover_import(&self, content_hash: &str) -> Result<(), DbError> {
        let content_hash = content_hash.to_string();
        self.store.write(move |sql| hold_pick_cover_import(&sql, &content_hash)).await
    }

    /// End the fetch `fetch_id` of the cover of the content `content_hash`
    /// with `fetched`, in one write: the picture goes into the draft, unless
    /// the draft has the picture of an entry before it, and a failure into the
    /// row. Nothing is written for a fetch that a decision ended; the draft's
    /// other edits since the pick do not end it. A fetch that another replaced
    /// leaves its picture alone to store, and decides nothing.
    pub async fn end_pick_cover_fetch(
        &self,
        content_hash: &str,
        fetch_id: &str,
        fetched: PickCoverFetched,
    ) -> Result<PickCoverEnd, DbError> {
        let content_hash = content_hash.to_string();
        let fetch_id = fetch_id.to_string();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let Some(mut pick) = load_pick_cover_on(sql, &content_hash)? else {
                    return Ok::<_, DbError>(PickCoverEnd::default());
                };
                if pick.fetch_id != fetch_id {
                    let Some(at) =
                        pick.replaced.iter().position(|replaced| replaced.fetch_id == fetch_id)
                    else {
                        return Ok(PickCoverEnd::default());
                    };
                    pick.replaced.remove(at);
                    let mut dropped = None;
                    if let PickCoverFetched::Image(picture) = &fetched {
                        if !take_pick_picture(sql, &content_hash, &pick, &fetch_id, picture)? {
                            dropped = Some(picture.entry.clone());
                        }
                    }
                    store_pick_cover(sql, &content_hash, &pick)?;
                    return Ok(PickCoverEnd { ended: None, dropped });
                }
                let Some(ended) = EndedPickCover::of(&pick) else {
                    return Ok(PickCoverEnd::default());
                };
                match &fetched {
                    PickCoverFetched::Image(picture) => {
                        if !take_pick_picture(sql, &content_hash, &pick, &fetch_id, picture)? {
                            return Err(DbError::unreadable(
                                "the entry of a pick's fetched cover",
                                format!("{:?}", picture.entry),
                            ));
                        }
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
                Ok(PickCoverEnd { ended: Some(ended), dropped: None })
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
                pick.state = PickCoverState::ToFetch { import_asked: false };
                // A check still owed decides it, as before the retry.
                if pick.automatic_import == AutomaticImport::Allowed {
                    pick.automatic_import = AutomaticImport::Held;
                }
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
