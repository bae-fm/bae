//! A person's typed search for a candidate (`import_candidate_search`): the
//! query as columns, each catalog's part of it
//! (`import_candidate_search_source`), and the releases each part returned,
//! as match rows the search owns ([`MatchOwner::Search`]). The reads of
//! [`super::search_reads`] build the cards a surface draws from these rows,
//! and bae never stores them; they also count each part's releases and
//! decide the search's status as a whole.
//!
//! Each change is one write that decides from the rows it changes. A
//! catalog's answer lands only on a part that is still searching, of the
//! search it was asked for: an answer to a replaced search, to a part
//! switched off, or a second answer to a part that settled lands nowhere. A
//! folder candidate's search is of the files it names, and the scan write
//! that leaves the candidate with other files or none ends it
//! ([`end_search_unless_of_on`]). A library release's names none; a new
//! search replaces it, and the table is emptied as the library opens.
//! Its tables are `search_rows.sql`, which every device's library holds.

use super::layout::lay_out_search_on;
use super::lookup_failure_columns::failure_columns;
use super::match_rows::{store_match, MatchOwner, Written};
use super::*;
use bae_catalogs::album_links::AlbumLinks;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::{MetadataResult, SearchQuery};
use bae_catalogs::Failure;
use bae_import_base::candidate_search::{SearchRun, SearchStatus};
use bae_import_base::CandidateFiles;
use bae_preferences::{CatalogAvailability, SourceAvailability};
use bae_store::WriteStatements as _;
use std::str::FromStr;

coven::write!(
    DeleteEverySearch,
    r#"
    DELETE FROM import_candidate_search
"#
);

/// Delete every typed search: none outlives the process that asked it.
pub(super) fn delete_every_search_on(sql: &WriteContext<'_>) -> Result<(), DbError> {
    sql.run(&DeleteEverySearchParams {})?;
    Ok(())
}

/// A query as its row's columns: the mode, and the values that mode asks.
pub(super) struct QueryColumns<'a> {
    pub(super) mode: &'a str,
    pub(super) artist: Option<&'a str>,
    pub(super) album: Option<&'a str>,
    pub(super) catalog_number: Option<&'a str>,
    pub(super) barcode: Option<&'a str>,
}

fn query_columns(query: &SearchQuery) -> QueryColumns<'_> {
    let none =
        QueryColumns { mode: "", artist: None, album: None, catalog_number: None, barcode: None };
    match query {
        SearchQuery::General { artist, album } => {
            QueryColumns { mode: "general", artist: Some(artist), album: Some(album), ..none }
        }
        SearchQuery::CatalogNumber { catalog_number } => {
            QueryColumns { mode: "catalog_number", catalog_number: Some(catalog_number), ..none }
        }
        SearchQuery::Barcode { barcode } => {
            QueryColumns { mode: "barcode", barcode: Some(barcode), ..none }
        }
    }
}

/// The query a search row's columns hold.
pub(super) fn query_of(columns: QueryColumns<'_>) -> Result<SearchQuery, DbError> {
    let QueryColumns { mode, artist, album, catalog_number, barcode } = columns;
    let value = |column: &str, value: Option<&str>| {
        value.map(str::to_owned).ok_or_else(|| {
            DbError::unreadable(
                format!("import_candidate_search.{column} of a {mode} search"),
                None::<String>,
            )
        })
    };
    Ok(match mode {
        "general" => {
            SearchQuery::General { artist: value("artist", artist)?, album: value("album", album)? }
        }
        "catalog_number" => {
            SearchQuery::CatalogNumber { catalog_number: value("catalog_number", catalog_number)? }
        }
        "barcode" => SearchQuery::Barcode { barcode: value("barcode", barcode)? },
        other => return Err(DbError::unreadable("import_candidate_search.mode", other)),
    })
}

/// A part's state as its columns: the state, a catalog's failure and its
/// HTTP status, or the error chain of bae breaking.
struct PartColumns<'a> {
    state: &'static str,
    failure: Option<&'static str>,
    failure_status: Option<i64>,
    error_detail: Option<&'a str>,
}

/// The state a part starts in, given whether the library asks its catalog.
fn starting_state(availability: SourceAvailability) -> &'static str {
    match availability {
        SourceAvailability::On => "searching",
        SourceAvailability::Off => "off",
        SourceAvailability::NotConfigured => "not_configured",
    }
}

/// The columns of a part a catalog answered with `outcome`.
fn landed_columns(outcome: &Result<Vec<MetadataResult>, Failure>) -> PartColumns<'_> {
    let settled =
        |state| PartColumns { state, failure: None, failure_status: None, error_detail: None };
    match outcome {
        Ok(_) => settled("done"),
        Err(Failure::Lookup(failure)) => {
            let columns = failure_columns(Some(failure));
            PartColumns {
                failure: columns.kind,
                failure_status: columns.status,
                ..settled("failed")
            }
        }
        Err(Failure::Internal(failure)) => {
            PartColumns { error_detail: Some(&failure.detail), ..settled("failed") }
        }
    }
}

/// The status [`super::search_reads::SearchHeadFacts`] decides.
pub(super) fn status_of(status: &str) -> Result<SearchStatus, DbError> {
    Ok(match status {
        "searching" => SearchStatus::Searching,
        "found" => SearchStatus::Found,
        "no_matches" => SearchStatus::NoMatches,
        "failed" => SearchStatus::Failed,
        other => return Err(DbError::unreadable("a search's status", other)),
    })
}

/// A MusicBrainz result a pick read: what its documents state its album is on
/// the other lookup catalog, `Unread` where bae could not fetch them.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PickedResult {
    pub(super) release_id: String,
    pub(super) links: AlbumLinks,
}

// The picks of the search `run` as one JSON list, in the order bae stored
// them, each with the albums its documents named.
coven::read!(
    SearchPicks(run: i64) { picks: String },
    r#"
    SELECT (SELECT json_group_array(json_object(
                       'release_id', pick.release_id, 'links', pick.links,
                       'albums', json((SELECT json_group_array(json_object(
                                                 'catalog', album.catalog, 'key', album.key)
                                             ORDER BY album.ordinal)
                                      FROM import_candidate_search_pick_album AS album
                                      WHERE album.search_run = pick.search_run
                                        AND album.release_id = pick.release_id)))
                   ORDER BY pick.rowid)
            FROM import_candidate_search_pick AS pick
            WHERE pick.search_run = :run) AS picks
"#
);

/// One pick as the `SearchPicks` read holds it.
#[derive(serde::Deserialize)]
struct StoredPick {
    release_id: String,
    links: String,
    albums: Vec<crate::album_link_rows::AlbumLinkRow>,
}

fn picks_of(json: &str) -> Result<Vec<PickedResult>, DbError> {
    let picks: Vec<StoredPick> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json("a search's stored picks", json, error))?;
    picks
        .into_iter()
        .map(|StoredPick { release_id, links, albums }| {
            let links = crate::album_link_rows::album_links_of(
                &format!("the pick of release {release_id}"),
                &links,
                albums,
            )?;
            Ok(PickedResult { release_id, links })
        })
        .collect()
}

/// What the picks of the search `run` read, in the order bae stored them.
pub(super) fn load_picks_on(
    sql: &impl bae_store::ReadStatements,
    run: i64,
) -> Result<Vec<PickedResult>, DbError> {
    picks_of(&bae_store::statement_row(sql, &SearchPicksParams { run })?.picks)
}

coven::write!(
    DeleteSearchPick(run: i64, release_id: &'p str),
    r#"
    DELETE FROM import_candidate_search_pick WHERE search_run = :run AND release_id = :release_id
"#
);

coven::write!(
    InsertSearchPick(run: i64, release_id: &'p str, links: &'static str),
    r#"
    INSERT INTO import_candidate_search_pick (search_run, release_id, links)
    VALUES (:run, :release_id, :links)
"#
);

coven::write!(
    InsertSearchPickAlbum(
        run: i64,
        release_id: &'p str,
        ordinal: i64,
        catalog: &'p str,
        key: &'p str,
    ),
    r#"
    INSERT INTO import_candidate_search_pick_album (search_run, release_id, ordinal, catalog, key)
    VALUES (:run, :release_id, :ordinal, :catalog, :key)
"#
);

/// Store what a pick of the release `release_id` read, in place of what an
/// earlier pick of it read.
fn store_pick_on(
    sql: &WriteContext<'_>,
    run: i64,
    release_id: &str,
    links: &AlbumLinks,
) -> Result<(), DbError> {
    sql.run(&DeleteSearchPickParams { run, release_id })?;
    sql.run(&InsertSearchPickParams {
        run,
        release_id,
        links: crate::album_link_rows::album_links_column(links),
    })?;
    for (ordinal, album) in links.read().iter().enumerate() {
        sql.run(&InsertSearchPickAlbumParams {
            run,
            release_id,
            ordinal: super::match_rows::ordinal_column(ordinal)?,
            catalog: album.catalog().as_str(),
            key: album.key(),
        })?;
    }
    Ok(())
}

coven::write!(
    DeleteSearchOf(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    DELETE FROM import_candidate_search WHERE candidate_key = :candidate_key
"#
);

coven::write!(
    DeleteSearchOfOtherFiles(
        candidate_key: &'p bae_import_base::CandidateKey,
        content_hash: &'p str,
        file_edit_revision: i64,
    ),
    r#"
    DELETE FROM import_candidate_search
    WHERE candidate_key = :candidate_key
        AND (content_hash, file_edit_revision) IS NOT (:content_hash, :file_edit_revision)
"#
);

/// End, inside the caller's scan write, `key`'s search unless it is of
/// `held` — the files the write leaves the candidate with, `None` for a write
/// that leaves the scan without it. Every row it owns goes with it.
pub(super) fn end_search_unless_of_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    held: Option<&CandidateFiles>,
) -> Result<(), DbError> {
    match held {
        None => sql.run(&DeleteSearchOfParams { candidate_key: key })?,
        Some(files) => sql.run(&DeleteSearchOfOtherFilesParams {
            candidate_key: key,
            content_hash: &files.content_hash,
            file_edit_revision: to_i64(files.file_edit_revision, "a file edit revision")?,
        })?,
    };
    Ok(())
}

coven::write!(
    InsertSearch(
        candidate_key: &'p bae_import_base::CandidateKey,
        content_hash: Option<&'p str>,
        file_edit_revision: Option<i64>,
        mode: &'p str,
        artist: Option<&'p str>,
        album: Option<&'p str>,
        catalog_number: Option<&'p str>,
        barcode: Option<&'p str>,
    ),
    r#"
    INSERT INTO import_candidate_search
        (candidate_key, content_hash, file_edit_revision, mode, artist, album, catalog_number,
        barcode)
    VALUES (:candidate_key, :content_hash, :file_edit_revision, :mode, :artist, :album,
        :catalog_number, :barcode)
    RETURNING search_run
"#
);

coven::write!(
    InsertSearchSource(run: i64, catalog: &'p str, position: i64, state: &'static str),
    r#"
    INSERT INTO import_candidate_search_source (search_run, catalog, position, state)
    VALUES (:run, :catalog, :position, :state)
"#
);

/// Store a search of `query` as `key`'s, of `files`, in place of any search
/// it had, with a part for each of `sources` in their order: searching where
/// the library asks the catalog. The run its parts' answers land on, and the
/// catalogs to ask, in their order.
fn start_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    files: Option<&CandidateFiles>,
    query: &SearchQuery,
    sources: &[CatalogAvailability],
) -> Result<(SearchRun, Vec<LookupCatalog>), DbError> {
    sql.run(&DeleteSearchOfParams { candidate_key: key })?;
    let query = query_columns(query);
    let run = sql
        .returning_one(&InsertSearchParams {
            candidate_key: key,
            content_hash: files.map(|files| files.content_hash.as_str()),
            file_edit_revision: files
                .map(|files| to_i64(files.file_edit_revision, "a file edit revision"))
                .transpose()?,
            mode: query.mode,
            artist: query.artist,
            album: query.album,
            catalog_number: query.catalog_number,
            barcode: query.barcode,
        })?
        .search_run;
    for (position, source) in sources.iter().enumerate() {
        sql.run(&InsertSearchSourceParams {
            run,
            catalog: source.catalog.as_str(),
            position: super::match_rows::ordinal_column(position)?,
            state: starting_state(source.state),
        })?;
    }
    // The parts just written searching are the catalogs to ask.
    let asked = sources
        .iter()
        .filter(|source| source.state == SourceAvailability::On)
        .map(|source| source.catalog)
        .collect();
    Ok((SearchRun::of(run), asked))
}

/// The catalog a part's `catalog` column names.
pub(super) fn catalog_of(catalog: &str) -> Result<LookupCatalog, DbError> {
    LookupCatalog::from_str(catalog)
        .map_err(|_unknown| DbError::unreadable("import_candidate_search_source.catalog", catalog))
}

coven::write!(
    LandSearchSource(
        state: &'static str,
        failure: Option<&'static str>,
        failure_status: Option<i64>,
        error_detail: Option<&'p str>,
        run: i64,
        catalog: &'p str,
    ),
    r#"
    UPDATE import_candidate_search_source
    SET state = :state, failure = :failure, failure_status = :failure_status,
        error_detail = :error_detail, musicbrainz_busy = 0
    WHERE search_run = :run AND catalog = :catalog AND state = 'searching'
"#
);

coven::write!(
    SetSearchMusicBrainzBusy(run: i64, busy: bool),
    r#"
    UPDATE import_candidate_search_source
    SET musicbrainz_busy = :busy
    WHERE search_run = :run AND catalog = 'musicbrainz' AND state = 'searching'
"#
);

coven::read!(
    NextSearchPosition(run: i64) { next: i64 },
    r#"
    SELECT COALESCE(MAX(found.position) + 1, 0) AS next
    FROM import_candidate_match AS found
    WHERE found.search_run = :run
"#
);

// The search of the candidate `key`, with its query's columns.
coven::read!(
    KeySearch(key: CandidateKey),
    r#"
    SELECT typed.search_run, typed.mode, typed.artist, typed.album, typed.catalog_number,
           typed.barcode
    FROM import_candidate_search AS typed
    WHERE typed.candidate_key = :key
"#
);

// The searches that still ask `catalog`, each with its query's columns.
coven::read!(
    SearchesAsking(catalog: String) { candidate_key: CandidateKey },
    r#"
    SELECT typed.candidate_key, typed.search_run, typed.mode, typed.artist, typed.album,
           typed.catalog_number, typed.barcode
    FROM import_candidate_search_source AS part
    JOIN import_candidate_search AS typed ON typed.search_run = part.search_run
    WHERE part.catalog = :catalog AND part.state = 'searching'
    ORDER BY typed.search_run
"#
);

// The searches that hold a release `source` returned.
coven::read!(
    SearchesHoldingSource(source: String) { search_run: i64 },
    r#"
    SELECT DISTINCT found.search_run
    FROM import_candidate_match AS found
    WHERE found.search_run IS NOT NULL AND found.source = :source
    ORDER BY found.search_run
"#
);

// The search of the candidate `key` and the group of its first listing of
// the release `release_id` from `source`.
coven::read!(
    SearchFirstListing(key: CandidateKey, source: String, release_id: String),
    r#"
    SELECT typed.search_run, found.source_group_id
    FROM import_candidate_search AS typed
    JOIN import_candidate_match AS found ON found.search_run = typed.search_run
    WHERE typed.candidate_key = :key AND found.source = :source
      AND found.release_id = :release_id
    ORDER BY found.position
    LIMIT 1
"#
);

/// Land `catalog`'s answer on its part of the search `run`, if that part is
/// still searching; whether it landed.
fn land_on(
    sql: &WriteContext<'_>,
    run: SearchRun,
    catalog: LookupCatalog,
    outcome: &Result<Vec<MetadataResult>, Failure>,
) -> Result<bool, DbError> {
    let results = outcome.as_deref().unwrap_or_default();
    let columns = landed_columns(outcome);
    let landed = sql.run(&LandSearchSourceParams {
        state: columns.state,
        failure: columns.failure,
        failure_status: columns.failure_status,
        error_detail: columns.error_detail,
        run: run.number(),
        catalog: catalog.as_str(),
    })?;
    if landed == 0 {
        return Ok(false);
    }
    let next = bae_store::statement_row(sql, &NextSearchPositionParams { run: run.number() })?.next;
    let next = to_usize(next, "a search's next position")?;
    for (offset, result) in results.iter().enumerate() {
        // A catalog's search answers with its own releases.
        assert!(
            result.source == catalog,
            "{} answered a search with a {} release",
            catalog.as_str(),
            result.source.as_str()
        );
        store_match(
            sql,
            MatchOwner::Search(run.number()),
            next + offset,
            result,
            Written::Returned,
        )?;
    }
    // Every catalog's answer pairs with the others', so this write groups the
    // whole list again.
    lay_out_search_on(sql, run.number())?;
    Ok(true)
}

coven::write!(
    RetryFailedSources(run: i64),
    r#"
    UPDATE import_candidate_search_source
    SET state = 'searching', failure = NULL, failure_status = NULL, error_detail = NULL
    WHERE search_run = :run AND state = 'failed'
    RETURNING position, catalog
"#
);

coven::write!(
    DeleteEverySearchPick,
    r#"
    DELETE FROM import_candidate_search_pick
"#
);

coven::write!(
    SwitchSourceOff(catalog: &'p str),
    r#"
    UPDATE import_candidate_search_source
    SET state = 'off', failure = NULL, failure_status = NULL, error_detail = NULL,
        musicbrainz_busy = 0
    WHERE catalog = :catalog AND state <> 'off'
    RETURNING search_run
"#
);

impl ImportTables {
    /// Store a search of `query` as `key`'s in place of any search it had,
    /// with a part for each of `sources`: a folder candidate's of the files
    /// the scan holds it with now, a library release's of none. Answers the
    /// run its parts' answers land on and the catalogs to ask, in their
    /// order. Refuses a folder key the scan holds no candidate at, and fails
    /// when `sources`, the library's settings, ask no catalog, writing
    /// nothing.
    pub async fn start_candidate_search(
        &self,
        key: &CandidateKey,
        query: &SearchQuery,
        sources: &[CatalogAvailability],
    ) -> Result<(SearchRun, Vec<LookupCatalog>), bae_import_base::ImportError> {
        if !bae_preferences::asks_a_source(sources) {
            return Err(bae_import_base::ImportError::NoCatalogAsked);
        }
        let key = key.clone();
        let query = query.clone();
        let sources = sources.to_vec();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let files = if key.names_release() {
                    None
                } else {
                    let Some(stored) =
                        crate::release_groupings::load_candidate_entry_on(sql, &key)?
                    else {
                        return Err(CandidateStateRefusal::NotScanned(key).into());
                    };
                    Some(CandidateFiles::of(&stored.candidate))
                };
                Ok(start_on(sql, &key, files.as_ref(), &query, &sources)?)
            })
            .await
    }

    /// Put every failed part of `key`'s search back to searching: the run it
    /// is on, its query and the catalogs to ask again, in their order.
    /// `None`, writing nothing, when the key has no search or none of its
    /// parts failed.
    pub async fn retry_candidate_search(
        &self,
        key: &CandidateKey,
    ) -> Result<Option<(SearchRun, SearchQuery, Vec<LookupCatalog>)>, DbError> {
        let key = key.clone();
        self.store
            .call(move |sql| {
                let Some(search) =
                    bae_store::statement_optional(sql, &KeySearchParams { key: key.clone() })?
                else {
                    return Ok(None);
                };
                let run = search.search_run;
                let query = query_of(QueryColumns {
                    mode: &search.mode,
                    artist: search.artist.as_deref(),
                    album: search.album.as_deref(),
                    catalog_number: search.catalog_number.as_deref(),
                    barcode: search.barcode.as_deref(),
                });
                let mut retried: Vec<(i64, String)> = sql
                    .returning(&RetryFailedSourcesParams { run })?
                    .into_iter()
                    .map(|row| (row.position, row.catalog))
                    .collect();
                if retried.is_empty() {
                    return Ok(None);
                }
                retried.sort();
                let catalogs = retried
                    .into_iter()
                    .map(|(_, catalog)| catalog_of(&catalog))
                    .collect::<Result<_, _>>()?;
                Ok(Some((SearchRun::of(run), query?, catalogs)))
            })
            .await
    }

    /// The searches whose part of `catalog` is still searching: the candidate of
    /// each, its run and its query.
    pub async fn searches_asking(
        &self,
        catalog: LookupCatalog,
    ) -> Result<Vec<(CandidateKey, SearchRun, SearchQuery)>, DbError> {
        let asked = SearchesAskingParams { catalog: catalog.as_str().to_owned() };
        let asking =
            self.store.read(move |sql| Ok(bae_store::statement_rows(&sql, &asked)?)).await?;
        asking
            .into_iter()
            .map(|search| {
                let query = query_of(QueryColumns {
                    mode: &search.mode,
                    artist: search.artist.as_deref(),
                    album: search.album.as_deref(),
                    catalog_number: search.catalog_number.as_deref(),
                    barcode: search.barcode.as_deref(),
                })?;
                Ok((search.candidate_key, SearchRun::of(search.search_run), query))
            })
            .collect()
    }

    /// Write whether MusicBrainz keeps the search `run` waiting. A search
    /// with no MusicBrainz part still searching waits for nothing, so it
    /// writes nothing.
    pub async fn set_candidate_search_musicbrainz_busy(
        &self,
        run: SearchRun,
        busy: bool,
    ) -> Result<(), DbError> {
        self.store
            .call(move |sql| {
                sql.run(&SetSearchMusicBrainzBusyParams { run: run.number(), busy })?;
                Ok(())
            })
            .await
    }

    /// Stop asking `catalog` on every search: its part closes, and the
    /// releases it returned go. Each search keeps its run, so another
    /// catalog's answer still lands; `catalog`'s, still out, finds its part
    /// no longer searching. Returns the searches whose part closed.
    pub async fn switch_search_source_off(
        &self,
        catalog: LookupCatalog,
    ) -> Result<Vec<SearchRun>, DbError> {
        self.store
            .call(move |sql| {
                // A part holds releases only while it stands answered, so they go
                // first, and every search that held some lays out what is left.
                let held = bae_store::statement_rows(
                    sql,
                    &SearchesHoldingSourceParams { source: catalog.as_str().to_owned() },
                )?;
                super::match_rows::delete_search_matches_of(sql, catalog)?;
                if catalog == LookupCatalog::MusicBrainz {
                    // A person can pick only a MusicBrainz release.
                    sql.run(&DeleteEverySearchPickParams {})?;
                }
                for search in held {
                    lay_out_search_on(sql, search.search_run)?;
                }
                let closed = sql.returning(&SwitchSourceOffParams { catalog: catalog.as_str() })?;
                Ok(closed.into_iter().map(|part| SearchRun::of(part.search_run)).collect())
            })
            .await
    }

    /// Land `catalog`'s answer on its part of the search `run`, if that part
    /// is still searching; whether it landed.
    pub async fn land_candidate_search(
        &self,
        run: SearchRun,
        catalog: LookupCatalog,
        outcome: Result<Vec<MetadataResult>, Failure>,
    ) -> Result<bool, DbError> {
        self.store.call(move |sql| land_on(sql, run, catalog, &outcome)).await
    }

    /// Land what the documents of `release`, which a pick read, state its
    /// album is on `key`'s search, and keep what its album on the search's
    /// list was then read to be for its release group, in one write. Nothing
    /// when the key has no search, or `release` is no MusicBrainz release on
    /// its list.
    pub async fn land_candidate_search_pick(
        &self,
        key: &CandidateKey,
        release: &bae_catalogs::records::LookupRef,
        links: AlbumLinks,
    ) -> Result<(), DbError> {
        let key = key.clone();
        let release = release.clone();
        self.store
            .call(move |sql| {
                if release.catalog() != LookupCatalog::MusicBrainz {
                    return Ok(());
                }
                // The search's first listing of the release names its group.
                let first = SearchFirstListingParams {
                    key: key.clone(),
                    source: release.catalog().as_str().to_owned(),
                    release_id: release.key().to_string(),
                };
                let Some(listing) = bae_store::statement_optional(sql, &first)? else {
                    return Ok(());
                };
                let (run, Some(group)) = (listing.search_run, listing.source_group_id) else {
                    return Ok(());
                };
                store_pick_on(sql, run, release.key(), &links)?;
                let read = lay_out_search_on(sql, run)?;
                let landed = super::match_record::load_search_run_matches_on(sql, run)?;
                let landed: Vec<&MetadataResult> = landed.iter().map(|row| &row.result).collect();
                let groups: Vec<_> = read.into_iter().filter(|read| read.group == group).collect();
                let kept = bae_catalogs::album_links::to_keep(&groups, &landed);
                crate::album_link_rows::replace_group_album_links_on(sql, &kept)
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// Plant damage for a test: every release a search returns, in the
    /// library under `directory`, fails to be stored, as a full disk fails
    /// it.
    pub async fn fail_search_match_writes_for_test(directory: &std::path::Path) {
        let refused = "CREATE TRIGGER fail_search_match_write BEFORE INSERT ON \
                       import_candidate_match BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;";
        Self::plant_in_searches_for_test(directory, refused).await;
    }

    /// Refuse each write that would end a catalog's part of a search, in the
    /// library file in `directory`, as a full disk would.
    pub async fn refuse_search_ends_for_test(directory: &std::path::Path) {
        let refused = "CREATE TRIGGER refuse_search_ends BEFORE UPDATE ON \
                       import_candidate_search_source WHEN NEW.state <> 'searching' \
                       BEGIN SELECT RAISE(ABORT, 'planted: no search ends'); END;";
        Self::plant_in_searches_for_test(directory, refused).await;
    }

    /// Undo [`Self::refuse_search_ends_for_test`].
    pub async fn take_search_ends_for_test(directory: &std::path::Path) {
        Self::plant_in_searches_for_test(directory, "DROP TRIGGER refuse_search_ends;").await;
    }

    async fn plant_in_searches_for_test(directory: &std::path::Path, damage: &'static str) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_search",
                damage,
            )
        })
        .await;
    }
}

#[cfg(test)]
#[path = "search_rows_tests.rs"]
pub mod tests;
