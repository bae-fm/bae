//! A key's typed search as three fragments, one for each live query a screen
//! runs: its head (what was asked, where the search stands as a whole, and the
//! clues the form suggests), each source's part, and its match cards, with what
//! each one's rows decode to. The identify state read carries none of them.

use super::cards_read::match_cards_of;
use super::lookup_failure_columns::failure_of;
use super::search_rows::{catalog_of, query_of, status_of, QueryColumns};
use super::signal_rows::StoredPaneSignals;
use super::*;
use crate::candidate_search::{SearchHead, SourceSearch, TypedSearchHead};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::{Failure, InternalFailure};

// The head of the search `key` holds, always one row: the typed search's query
// as columns and where it stands as a whole, empty while the key holds none,
// and the signals the form suggests clues from: the run's while one reads the
// folder, else the candidate's stored ones.
coven::fragment!(
    SearchHeadFacts(key: crate::CandidateKey) {
        mode: Option<String>,
        artist: Option<String>,
        album: Option<String>,
        catalog_number: Option<String>,
        barcode: Option<String>,
        status: Option<String>
    },
    r#"
    WITH shown AS (
        SELECT * FROM @crate::tables::import_state::identify_state_rows::ShownOwner(
            keys: (SELECT :key AS candidate_key))
    ), owners AS (
        SELECT NULL AS content_hash, shown.shown_run AS identify_run
        FROM shown
        WHERE shown.shown = 'run'
        UNION ALL
        SELECT current.content_hash, NULL
        FROM @crate::tables::import_state::current_owner::CurrentOwner(
            keys: (SELECT :key AS candidate_key)) AS current
        WHERE NOT EXISTS (SELECT 1 FROM shown WHERE shown.shown = 'run')
    )
    SELECT typed.mode, typed.artist, typed.album, typed.catalog_number, typed.barcode,
        CASE WHEN typed.search_run IS NULL THEN NULL WHEN EXISTS (
            SELECT 1
            FROM import_candidate_search_source AS part
            WHERE part.search_run = typed.search_run AND part.state = 'searching'
        ) THEN 'searching' WHEN EXISTS (
            SELECT 1
            FROM import_candidate_search_source AS part
            WHERE part.search_run = typed.search_run AND part.state = 'failed'
        ) THEN 'failed' WHEN EXISTS (
            SELECT 1
            FROM import_candidate_search_source AS part
            WHERE part.search_run = typed.search_run AND part.state = 'done'
        ) AND NOT EXISTS (
            SELECT 1
            FROM import_candidate_match AS found
            WHERE found.search_run = typed.search_run
        ) THEN 'no_matches' ELSE 'found' END AS status, signals.*
    FROM (SELECT :key AS candidate_key) AS asked
    LEFT JOIN import_candidate_search AS typed ON typed.candidate_key = asked.candidate_key
    LEFT JOIN @crate::tables::import_state::state_fragments::Signals(
        owner: (SELECT * FROM owners)) AS signals ON signals.owner_row =
            (SELECT COALESCE(owners.content_hash, 'run ' || owners.identify_run) FROM owners)
"#
);

// Each catalog's part of the typed search `key` holds, with how many releases it
// returned and its place in the catalogs' order.
coven::fragment!(
    SearchSourceParts(key: crate::CandidateKey) {
        position: sql,
        catalog: String,
        state: String,
        failure: Option<String>,
        failure_status: Option<i64>,
        error_detail: Option<String>,
        found: i64
    },
    r#"
    SELECT part.position, part.catalog, part.state, part.failure, part.failure_status,
        part.error_detail, (
            SELECT COUNT(*)
            FROM import_candidate_match AS found
            WHERE found.search_run = part.search_run AND found.source = part.catalog
        ) AS found
    FROM import_candidate_search AS typed
    JOIN import_candidate_search_source AS part ON part.search_run = typed.search_run
    WHERE typed.candidate_key = :key
"#
);

// The cards of the typed search `key` holds, one row for each pressing row, in
// the order the pane draws them.
coven::fragment!(
    TypedSearchCardRows(key: crate::CandidateKey),
    r#"
    WITH typed AS (
        SELECT search.search_run, search.content_hash
        FROM import_candidate_search AS search
        WHERE search.candidate_key = :key
    )
    SELECT rows.*
    FROM @crate::tables::import_state::cards_fragment::CardRows(
        members: (
            SELECT card_list.list AS list,
                ROW_NUMBER() OVER (ORDER BY part.position, found.position) - 1 AS ord,
                found.card, found.pressing, found.record_order, found.section, found.row_order,
                'returned' AS kind, found.source, found.release_id, 0 AS a_disc_id,
                0 AS a_barcode, 0 AS a_catalog, 0 AS a_label, 0 AS a_year, 0 AS a_country,
                0 AS a_title, 0 AS a_person, NULL AS named_note, EXISTS (
                    SELECT 1
                    FROM import_candidate_release_link AS release_link
                    WHERE release_link.content_hash = typed.content_hash
                        AND release_link.kind = 'pressing'
                        AND release_link.source = found.source
                        AND release_link.release_id = found.release_id
                ) AS chosen, 0 AS pick_being_read
            FROM typed
            JOIN import_candidate_card_list AS card_list ON card_list.search_run = typed.search_run
            JOIN import_candidate_match AS found ON found.search_run = typed.search_run
            JOIN import_candidate_search_source AS part ON part.search_run = found.search_run
                AND part.catalog = found.source
        ),
        records: (
            SELECT card_list.list AS list, ROW_NUMBER() OVER (ORDER BY part.position, found.position) - 1 AS ord,
                json(@crate::tables::import_state::match_record::MatchRecord(parent: found))
                    AS record
            FROM typed
            JOIN import_candidate_card_list AS card_list ON card_list.search_run = typed.search_run
            JOIN import_candidate_match AS found ON found.search_run = typed.search_run
            JOIN import_candidate_search_source AS part ON part.search_run = found.search_run
                AND part.catalog = found.source
        )) AS rows
"#
);

/// The head of a search as [`SearchHeadFacts`] states it.
pub fn search_head_of(facts: SearchHeadFacts) -> Result<SearchHead, DbError> {
    let signals = StoredPaneSignals::of(facts.signals.as_ref())
        .map(StoredPaneSignals::signals)
        .transpose()?
        .map(|signals| signals.text);
    let typed = match (facts.mode.as_deref(), facts.status.as_deref()) {
        (Some(mode), Some(status)) => Some(TypedSearchHead {
            query: query_of(QueryColumns {
                mode,
                artist: facts.artist.as_deref(),
                album: facts.album.as_deref(),
                catalog_number: facts.catalog_number.as_deref(),
                barcode: facts.barcode.as_deref(),
            })?,
            status: status_of(status)?,
        }),
        (None, None) => None,
        (mode, status) => {
            return Err(DbError::unreadable(
                "import_candidate_search.mode and its status",
                format!("{mode:?} with {status:?}"),
            ))
        }
    };
    Ok(SearchHead { typed, signals })
}

/// One source's part as [`SearchSourceParts`] states it, with the catalog it is
/// of.
pub fn search_source_of(part: SearchSourceParts) -> Result<(LookupCatalog, SourceSearch), DbError> {
    let SearchSourceParts { catalog, state, failure, failure_status, error_detail, found } = part;
    let part = match state.as_str() {
        "off" => SourceSearch::Off,
        "not_configured" => SourceSearch::NotConfigured,
        "searching" => SourceSearch::Searching,
        "done" => SourceSearch::Done {
            found: u32::try_from(found).map_err(|_too_many| {
                DbError::unreadable(format!("the count of a search's {catalog} part"), found)
            })?,
        },
        "failed" => {
            SourceSearch::Failed(match (failure_of(failure, failure_status)?, error_detail) {
                (Some(failure), None) => Failure::Lookup(failure),
                (None, Some(detail)) => Failure::Internal(InternalFailure { detail }),
                (failure, detail) => {
                    return Err(DbError::unreadable(
                        format!("the failure of a search's failed {catalog} part"),
                        (failure, detail),
                    ))
                }
            })
        }
        other => return Err(DbError::unreadable("import_candidate_search_source.state", other)),
    };
    Ok((catalog_of(&catalog)?, part))
}

/// The cards of a typed search, from the card rows [`TypedSearchCardRows`]
/// returns.
pub fn search_cards_of(
    rows: impl IntoIterator<Item = TypedSearchCardRows>,
) -> Result<Vec<bae_identify::release_group::ReleaseGroup>, DbError> {
    Ok(match_cards_of(rows.into_iter().map(|row| row.rows))?.groups)
}

// The three fragments as the domain's tests read them.
#[cfg(test)]
coven::read!(
    SearchHeadOf(key: crate::CandidateKey),
    r#"
    SELECT head.*
    FROM @crate::tables::import_state::search_reads::SearchHeadFacts(key: :key) AS head
"#
);

#[cfg(test)]
coven::read!(
    SearchSourcesOf(key: crate::CandidateKey),
    r#"
    SELECT part.*
    FROM @crate::tables::import_state::search_reads::SearchSourceParts(key: :key) AS part
    ORDER BY part.position
"#
);

#[cfg(test)]
coven::read!(
    SearchCardRowsOf(key: crate::CandidateKey),
    r#"
    SELECT cards.*
    FROM @crate::tables::import_state::search_reads::TypedSearchCardRows(key: :key) AS cards
    ORDER BY cards.card_order, cards.section_number, cards.row_kind = 'narrowed_out',
        cards.row_order
"#
);

#[cfg(test)]
impl crate::tables::ImportTables {
    /// The head of `key`'s search, live.
    pub(crate) fn subscribe_candidate_search_head(
        &self,
        key: &crate::CandidateKey,
    ) -> coven::LiveQuery<SearchHead, DbError> {
        self.store.subscribe(SearchHeadOfParams { key: key.clone() }).process(|rows| {
            search_head_of(bae_store::exactly_one::<SearchHeadOfParams, _>(rows)?.head)
        })
    }

    /// Each catalog's part of `key`'s typed search, live.
    pub(crate) fn subscribe_candidate_search_sources(
        &self,
        key: &crate::CandidateKey,
    ) -> coven::LiveQuery<Vec<(LookupCatalog, SourceSearch)>, DbError> {
        self.store
            .subscribe(SearchSourcesOfParams { key: key.clone() })
            .process(|rows| rows.into_iter().map(|row| search_source_of(row.part)).collect())
    }

    /// The match cards of `key`'s typed search, live.
    pub(crate) fn subscribe_candidate_search_cards(
        &self,
        key: &crate::CandidateKey,
    ) -> coven::LiveQuery<Vec<bae_identify::release_group::ReleaseGroup>, DbError> {
        self.store
            .subscribe(SearchCardRowsOfParams { key: key.clone() })
            .process(|rows| search_cards_of(rows.into_iter().map(|row| row.cards)))
    }

    /// The typed search `key` holds as its three reads answer now, put
    /// together; `None` while it holds none.
    pub(crate) async fn load_candidate_search_for_test(
        &self,
        key: &crate::CandidateKey,
    ) -> Option<crate::candidate_search::CandidateSearch> {
        let head = search_head_of(
            self.store.read_row(SearchHeadOfParams { key: key.clone() }).await.unwrap().head,
        )
        .unwrap()
        .typed?;
        let sources = self
            .store
            .read_rows(SearchSourcesOfParams { key: key.clone() })
            .await
            .unwrap()
            .into_iter()
            .map(|row| search_source_of(row.part))
            .collect::<Result<_, _>>()
            .unwrap();
        let cards =
            self.store.read_rows(SearchCardRowsOfParams { key: key.clone() }).await.unwrap();
        Some(crate::candidate_search::CandidateSearch {
            query: head.query,
            sources,
            groups: search_cards_of(cards.into_iter().map(|row| row.cards)).unwrap(),
            status: head.status,
        })
    }
}
