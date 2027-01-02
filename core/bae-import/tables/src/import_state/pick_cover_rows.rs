//! The cover of the pressing identification picked, while the candidate's
//! draft does not have it: still to fetch, or failed
//! (`import_candidate_pick_cover`). Its table is `pick_cover_rows.sql`, which
//! every device's library holds.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{ArchiveCover, RemoteImage};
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
    pub covers: Vec<ArchiveCover>,
    /// The fetches that this one replaced and that have not ended: the draft
    /// takes a picture one of them brings, so this fetch's end is stored after
    /// theirs.
    pub replaced: Vec<ReplacedPickFetch>,
    pub state: PickCoverState,
    /// Whether "Import automatically when identified" may import once the
    /// fetch ends: not while the answer that picked the pressing is still to
    /// be checked against the folder's pictures, and not after the person
    /// retried the fetch or cancelled an identification, or after a later run
    /// was admitted. A check's write that keeps the covers allows it again.
    pub automatic_import: bool,
}

/// A fetch of a pick's cover that another replaced before it ended.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ReplacedPickFetch {
    pub fetch_id: String,
    /// The covers of it that the list of the fetch that replaced it has too,
    /// in its order: what it can still bring the draft.
    pub covers: Vec<ArchiveCover>,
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
    },
}

impl PickCover {
    /// What a pane says of a failed fetch; `None` while it is to fetch.
    pub fn failure(&self) -> Option<bae_identify::CoverFailure> {
        let PickCoverState::Failed { error } = &self.state else {
            return None;
        };
        let UiError::Diagnostic { category, .. } = error;
        Some(match category {
            // A pick's covers are the Cover Art Archive's, MusicBrainz's art.
            UiErrorCategory::CatalogLookupFailed { catalog: _, failure } => {
                bae_identify::CoverFailure::Lookup(SourceFailure {
                    source: Catalog::MusicBrainz,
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
    pub entry: ArchiveCover,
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
    },
}

/// What the write of a fetch's end did.
#[derive(Debug)]
pub enum PickCoverEnd {
    /// Nothing: a fetch that this one replaced has not ended, and its picture
    /// comes first.
    AfterReplaced,
    Stored {
        /// What the end of the pick's fetch leaves to decide; `None` for a
        /// fetch that a decision ended or another replaced.
        ended: Option<EndedPickCover>,
        /// The entry of a picture that a replaced fetch brought and the draft
        /// did not take, since the list that replaced it does not have it.
        dropped: Option<ArchiveCover>,
    },
}

impl PickCoverEnd {
    /// The end of a fetch that leaves nothing to decide.
    const NOTHING_LEFT: Self = Self::Stored { ended: None, dropped: None };
}

/// What an ended fetch leaves to decide: whether the candidate is imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndedPickCover {
    pub candidate_key: bae_import_base::CandidateKey,
    pub import_asked: bool,
    pub automatic_import: bool,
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

/// The covers that the rows say are to fetch.
#[derive(Debug, Default)]
pub struct CoversToFetch {
    /// Each with the replaced fetches that have not ended, before it.
    pub fetches: Vec<PickCoverFetch>,
    pub damaged: Vec<DamagedPickCover>,
}

/// A cover to fetch whose row can't be read.
#[derive(Debug)]
pub struct DamagedPickCover {
    pub content_hash: String,
    pub fetch_id: String,
    pub candidate_key: bae_import_base::CandidateKey,
    pub error: DbError,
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
            'category', pick.category)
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

// Each cover to fetch, as the columns hold it: a row that can't be decoded
// fails for itself alone.
coven::read!(
    PickCoversToFetch {
        content_hash: String,
        fetch_id: String,
        candidate_key: bae_import_base::CandidateKey,
        covers: String,
        replaced: String,
        import_asked: bool,
        automatic_import: bool,
    },
    r#"
    SELECT pick.content_hash, pick.fetch_id, pick.candidate_key, pick.covers, pick.replaced,
        pick.import_asked = 1 AS import_asked, pick.automatic_import
    FROM import_candidate_pick_cover AS pick
    WHERE pick.error IS NULL
    ORDER BY pick.content_hash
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
        automatic_import: bool,
        error: Option<&'p str>,
        category: Option<String>,
    ),
    r#"
    INSERT INTO import_candidate_pick_cover
        (content_hash, fetch_id, candidate_key, covers, replaced, import_asked, automatic_import,
         error, category)
    VALUES (:content_hash, :fetch_id, :candidate_key, :covers, :replaced, :import_asked,
        :automatic_import, :error, :category)
    ON CONFLICT (content_hash) DO UPDATE SET
        fetch_id = excluded.fetch_id, candidate_key = excluded.candidate_key,
        covers = excluded.covers, replaced = excluded.replaced,
        import_asked = excluded.import_asked, automatic_import = excluded.automatic_import,
        error = excluded.error, category = excluded.category
"#
);

coven::write!(
    MarkPickCoverChecked(content_hash: &'p str),
    r#"
    UPDATE import_candidate_pick_cover SET automatic_import = 1
    WHERE content_hash = :content_hash
"#
);

coven::write!(
    HoldPickCoverImport(content_hash: &'p str),
    r#"
    UPDATE import_candidate_pick_cover
    SET automatic_import = 0, import_asked = CASE WHEN error IS NULL THEN 0 END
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

coven::write!(
    DeletePickCoverFetch(content_hash: &'p str, fetch_id: &'p str),
    r#"
    DELETE FROM import_candidate_pick_cover
    WHERE content_hash = :content_hash AND fetch_id = :fetch_id AND error IS NULL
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
    covers: Vec<ArchiveCover>,
    replaced: Vec<ReplacedPickFetch>,
    import_asked: Option<i64>,
    automatic_import: i64,
    error: Option<String>,
    category: Option<String>,
}

impl StoredPickCover {
    pub(super) fn of(pick: &PickCover) -> Self {
        let (import_asked, error, category) = state_columns(&pick.state);
        Self {
            fetch_id: pick.fetch_id.clone(),
            candidate_key: hex::encode(pick.candidate_key.as_bytes()),
            covers: pick.covers.clone(),
            replaced: pick.replaced.clone(),
            import_asked: import_asked.map(i64::from),
            automatic_import: i64::from(pick.automatic_import),
            error: error.map(str::to_string),
            category,
        }
    }

    pub(super) fn pick_cover(self) -> Result<PickCover, DbError> {
        let candidate_key = hex::decode(&self.candidate_key).map_err(|error| {
            DbError::unreadable("a pick cover's candidate key", error.to_string())
        })?;
        let state = match (self.import_asked, self.error, self.category) {
            (Some(import_asked), None, None) => {
                PickCoverState::ToFetch { import_asked: import_asked != 0 }
            }
            (None, Some(error), Some(category)) => PickCoverState::Failed {
                error: super::error_of(error, &category, "import_candidate_pick_cover.category")?,
            },
            _ => return Err(DbError::unreadable("a pick cover's state", &self.fetch_id)),
        };
        Ok(PickCover {
            fetch_id: self.fetch_id,
            candidate_key: candidate_key.into(),
            covers: self.covers,
            replaced: self.replaced,
            state,
            automatic_import: self.automatic_import != 0,
        })
    }
}

/// The columns that hold `state`: whether Import was asked, while it is to
/// fetch, or how it failed.
fn state_columns(state: &PickCoverState) -> (Option<bool>, Option<&str>, Option<String>) {
    match state {
        PickCoverState::ToFetch { import_asked } => (Some(*import_asked), None, None),
        PickCoverState::Failed { error: UiError::Diagnostic { category, detail, fields: _ } } => {
            (None, Some(detail.as_str()), Some(category_column(category.clone())))
        }
    }
}

/// The cover to fetch that `row` holds.
fn pick_cover_to_fetch(row: &PickCoversToFetchRow) -> Result<PickCover, DbError> {
    let covers = serde_json::from_str(&row.covers)
        .map_err(|error| DbError::unreadable_json("a pick's covers", &row.covers, error))?;
    let replaced = serde_json::from_str(&row.replaced).map_err(|error| {
        DbError::unreadable_json("the fetches a pick's cover fetch replaced", &row.replaced, error)
    })?;
    Ok(PickCover {
        fetch_id: row.fetch_id.clone(),
        candidate_key: row.candidate_key.clone(),
        covers,
        replaced,
        state: PickCoverState::ToFetch { import_asked: row.import_asked },
        automatic_import: row.automatic_import,
    })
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
    let (import_asked, error, category) = state_columns(state);
    sql.run(&UpsertPickCoverParams {
        content_hash,
        fetch_id,
        candidate_key,
        covers,
        replaced,
        import_asked,
        automatic_import: *automatic_import,
        error,
        category,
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
fn place_of(covers: &[ArchiveCover], entry: &ArchiveCover) -> Option<usize> {
    covers.iter().position(|cover| cover.is_same_picture(entry))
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
        image: picture.entry.image.clone(),
        source: Catalog::MusicBrainz,
        fetched: picture.fetched.clone(),
        pick_fetch: Some(PickFetch {
            fetch_id: fetch_id.to_string(),
            entry: picture.entry.clone(),
        }),
    };
    super::cover_rows::save_cover(sql, content_hash, &cover)?;
    Ok(true)
}

/// The keys a scan holds the files `content_hash` at.
fn scan_keys_of_content_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<Vec<bae_import_base::CandidateKey>, DbError> {
    let statement = ScanKeysOfContentParams { content_hash: content_hash.to_string() };
    Ok(statement_rows(sql, &statement)?.into_iter().map(|row| row.candidate_key).collect())
}

/// Whether one of `keys` is being identified.
fn identifying_on(
    sql: &WriteContext<'_>,
    keys: &[bae_import_base::CandidateKey],
) -> Result<bool, DbError> {
    for key in keys {
        let standing = super::load_standing_on(sql, key)?;
        if standing.identification.is_some_and(|stored| stored.stage.in_flight()) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Stop the fetch of the cover of the content `content_hash`'s pick from
/// starting an import while a copy of its files is being identified.
pub(super) fn hold_pick_cover_import_while_identifying(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    if identifying_on(sql, &scan_keys_of_content_on(sql, content_hash)?)? {
        hold_pick_cover_import(sql, content_hash)?;
    }
    Ok(())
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
    /// ended.
    pub async fn pick_covers_to_fetch(&self) -> Result<CoversToFetch, DbError> {
        self.store
            .read(move |sql| {
                let mut left = CoversToFetch::default();
                for row in statement_rows(&sql, &PickCoversToFetchParams {})? {
                    let pick = match pick_cover_to_fetch(&row) {
                        Ok(pick) => pick,
                        Err(error) => {
                            left.damaged.push(DamagedPickCover {
                                content_hash: row.content_hash,
                                fetch_id: row.fetch_id,
                                candidate_key: row.candidate_key,
                                error,
                            });
                            continue;
                        }
                    };
                    let replaced = pick.replaced.iter().map(|replaced| PickCoverFetch {
                        content_hash: row.content_hash.clone(),
                        pick: PickCover {
                            fetch_id: replaced.fetch_id.clone(),
                            candidate_key: pick.candidate_key.clone(),
                            covers: replaced.covers.clone(),
                            replaced: Vec::new(),
                            state: PickCoverState::ToFetch { import_asked: false },
                            automatic_import: false,
                        },
                    });
                    left.fetches.extend(replaced);
                    left.fetches.push(PickCoverFetch { content_hash: row.content_hash, pick });
                }
                Ok(left)
            })
            .await
    }

    /// End the fetch `fetch_id` of the cover of the content `content_hash`,
    /// whose row can't be read: the row goes, and the candidate keeps the cover
    /// its draft has.
    pub async fn end_damaged_pick_cover(
        &self,
        content_hash: &str,
        fetch_id: &str,
    ) -> Result<(), DbError> {
        let (content_hash, fetch_id) = (content_hash.to_string(), fetch_id.to_string());
        self.store
            .call(move |sql| {
                let fetch =
                    DeletePickCoverFetchParams { content_hash: &content_hash, fetch_id: &fetch_id };
                if sql.run(&fetch)? == 1 {
                    super::picture_check_rows::mark_cover_fetch_ended_on(sql, &content_hash)?;
                }
                Ok(())
            })
            .await
    }

    /// The pick's cover of the content `content_hash`, for a test.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_pick_cover(&self, content_hash: &str) -> Result<Option<PickCover>, DbError> {
        let content_hash = content_hash.to_string();
        self.store.read(move |sql| load_pick_cover_on(&sql, &content_hash)).await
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
                let keys = scan_keys_of_content_on(sql, &content_hash)?;
                let to_fetch = load_pick_cover_on(sql, &content_hash)?
                    .is_some_and(|pick| matches!(pick.state, PickCoverState::ToFetch { .. }));
                if !to_fetch {
                    return Ok(None);
                }
                if refuse_identifying && identifying_on(sql, &keys)? {
                    return Err(bae_import_base::ImportError::CandidateBeingIdentified);
                }
                if !ask_import_after_pick_cover_on(sql, &content_hash, &candidate_key)? {
                    return Ok(None);
                }
                for key in &keys {
                    super::change_identification_on(sql, key, &IdentificationChange::Ended)?;
                }
                Ok(Some(keys))
            })
            .await
    }

    /// End the fetch `fetch_id` of the cover of the content `content_hash`
    /// with `fetched`, in one write: the picture goes into the draft, unless
    /// the draft has the picture of an entry before it, and a failure into the
    /// row. Nothing is written for a fetch that a decision ended; the draft's
    /// other edits since the pick do not end it. A fetch that another replaced
    /// leaves its picture alone to store, and decides nothing. The other one
    /// ends after it, so that its end is decided over the picture it brought.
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
                    return Ok::<_, DbError>(PickCoverEnd::NOTHING_LEFT);
                };
                if pick.fetch_id != fetch_id {
                    let Some(at) =
                        pick.replaced.iter().position(|replaced| replaced.fetch_id == fetch_id)
                    else {
                        return Ok(PickCoverEnd::NOTHING_LEFT);
                    };
                    pick.replaced.remove(at);
                    let mut dropped = None;
                    if let PickCoverFetched::Image(picture) = &fetched {
                        if !take_pick_picture(sql, &content_hash, &pick, &fetch_id, picture)? {
                            dropped = Some(picture.entry.clone());
                        }
                    }
                    store_pick_cover(sql, &content_hash, &pick)?;
                    return Ok(PickCoverEnd::Stored { ended: None, dropped });
                }
                let Some(ended) = EndedPickCover::of(&pick) else {
                    return Ok(PickCoverEnd::NOTHING_LEFT);
                };
                if !pick.replaced.is_empty() {
                    return Ok(PickCoverEnd::AfterReplaced);
                }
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
                    PickCoverFetched::Failed { error } => {
                        pick.state = PickCoverState::Failed { error: error.clone() };
                        store_pick_cover(sql, &content_hash, &pick)?;
                    }
                }
                Ok(PickCoverEnd::Stored { ended: Some(ended), dropped: None })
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
                pick.automatic_import = false;
                store_pick_cover(sql, &content_hash, &pick)?;
                Ok(Some(PickCoverFetch { content_hash: content_hash.clone(), pick }))
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    async fn plant_in_pick_covers_for_test(directory: &std::path::Path, damage: String) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_standing",
                &damage,
            )
        })
        .await;
    }

    /// Refuse the end of each fetch of a pick's cover, in the library file in
    /// `directory`, as a full disk would. An Import can still be asked.
    pub async fn refuse_pick_cover_ends_for_test(directory: &std::path::Path) {
        let refusal = "BEGIN SELECT RAISE(ABORT, 'planted: the disk is full'); END;";
        let refused = format!(
            "CREATE TRIGGER refuse_pick_cover_deletes BEFORE DELETE ON \
             import_candidate_pick_cover {refusal}
             CREATE TRIGGER refuse_pick_cover_failures BEFORE UPDATE ON \
             import_candidate_pick_cover WHEN NEW.error IS NOT NULL {refusal}"
        );
        Self::plant_in_pick_covers_for_test(directory, refused).await;
    }

    /// Undo [`Self::refuse_pick_cover_ends_for_test`], as a disk that has room
    /// again.
    pub async fn allow_pick_cover_ends_for_test(directory: &std::path::Path) {
        let repair = "DROP TRIGGER refuse_pick_cover_deletes; \
                      DROP TRIGGER refuse_pick_cover_failures;";
        Self::plant_in_pick_covers_for_test(directory, repair.to_string()).await;
    }

    /// Fail each read and write of the covers of picks, in the library file in
    /// `directory`.
    pub async fn lose_pick_covers_for_test(directory: &std::path::Path) {
        // A rename that leaves the triggers and the views as they are, which
        // SQLite otherwise reads again with functions this connection lacks.
        let lost = "PRAGMA legacy_alter_table = ON;
                    ALTER TABLE import_candidate_pick_cover RENAME TO lost_pick_cover;";
        Self::plant_in_pick_covers_for_test(directory, lost.to_string()).await;
    }

    /// Undo [`Self::lose_pick_covers_for_test`].
    pub async fn find_pick_covers_for_test(directory: &std::path::Path) {
        let found = "PRAGMA legacy_alter_table = ON;
                     ALTER TABLE lost_pick_cover RENAME TO import_candidate_pick_cover;";
        Self::plant_in_pick_covers_for_test(directory, found.to_string()).await;
    }

    /// Damage the stored cover of the pick of the files `content_hash`, in the
    /// library file in `directory`, so that it can't be read.
    pub async fn damage_pick_cover_for_test(directory: &std::path::Path, content_hash: &str) {
        let damage = format!(
            "UPDATE import_candidate_pick_cover SET covers = '[{{}}]' \
             WHERE content_hash = '{content_hash}';"
        );
        Self::plant_in_pick_covers_for_test(directory, damage).await;
    }
}
