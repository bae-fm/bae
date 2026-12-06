//! A key's typed search, read as three live queries of their own: its head
//! (what was asked, where the search stands as a whole, and the clues the form
//! suggests), each source's part, and its match cards. The identify state read
//! carries none of them.

use super::cards_read::match_cards_of;
use super::search_rows::{query_of, status_of, QueryColumns, StoredPart};
use super::signal_rows::StoredPaneSignals;
use super::*;
use crate::candidate_search::{SearchHead, SourceSearch, TypedSearchHead};
use bae_catalogs::catalog::LookupCatalog;

// The head of the search `key` holds, always one row: the typed search's query
// as columns and where it stands as a whole, empty while the key holds none,
// and the signals the form suggests clues from: the run's while one reads the
// folder, else the candidate's stored ones.
coven::read!(
    writer SearchHeadOf(key: crate::CandidateKey) {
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

// Each catalog's part of the typed search `key` holds, in the catalogs' order,
// with how many releases it returned.
coven::read!(
    writer SearchSourcesOf(key: crate::CandidateKey) {
        catalog: String,
        state: String,
        failure: Option<String>,
        failure_status: Option<i64>,
        error_detail: Option<String>,
        found: i64
    },
    r#"
    SELECT part.catalog, part.state, part.failure, part.failure_status, part.error_detail, (
            SELECT COUNT(*)
            FROM import_candidate_match AS found
            WHERE found.search_run = part.search_run AND found.source = part.catalog
        ) AS found
    FROM import_candidate_search AS typed
    JOIN import_candidate_search_source AS part ON part.search_run = typed.search_run
    WHERE typed.candidate_key = :key
    ORDER BY part.position
"#
);

// The cards of the typed search `key` holds, one row for each pressing row, in
// the order the pane draws them.
coven::read!(
    writer SearchCardRowsOf(key: crate::CandidateKey),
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

/// The head of a search a [`SearchHeadOf`] read returned.
pub(super) fn search_head_of(row: SearchHeadOfRow) -> Result<SearchHead, DbError> {
    let signals = StoredPaneSignals::of(row.signals.as_ref())
        .map(StoredPaneSignals::signals)
        .transpose()?
        .map(|signals| signals.text);
    let typed = match (row.mode.as_deref(), row.status.as_deref()) {
        (Some(mode), Some(status)) => Some(TypedSearchHead {
            query: query_of(QueryColumns {
                mode,
                artist: row.artist.as_deref(),
                album: row.album.as_deref(),
                catalog_number: row.catalog_number.as_deref(),
                barcode: row.barcode.as_deref(),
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

/// The parts the rows of a [`SearchSourcesOf`] read hold, in the catalogs'
/// order.
pub(super) fn search_sources_of(
    rows: Vec<SearchSourcesOfRow>,
) -> Result<Vec<(LookupCatalog, SourceSearch)>, DbError> {
    rows.into_iter()
        .map(|row| {
            StoredPart {
                catalog: row.catalog,
                state: row.state,
                failure: row.failure,
                failure_status: row.failure_status,
                error_detail: row.error_detail,
                found: row.found,
            }
            .part()
        })
        .collect()
}

/// The cards the rows of a [`SearchCardRowsOf`] read hold.
pub(super) fn search_cards_of(
    rows: Vec<SearchCardRowsOfRow>,
) -> Result<Vec<bae_identify::release_group::ReleaseGroup>, DbError> {
    Ok(match_cards_of(rows.into_iter().map(|row| row.rows))?.groups)
}

#[cfg(test)]
impl crate::tables::ImportTables {
    /// The typed search `key` holds as its three reads answer now, put
    /// together; `None` while it holds none.
    pub(crate) async fn load_candidate_search_for_test(
        &self,
        key: &crate::CandidateKey,
    ) -> Option<crate::candidate_search::CandidateSearch> {
        let head = search_head_of(
            self.store.read_row(SearchHeadOfParams { key: key.clone() }).await.unwrap(),
        )
        .unwrap()
        .typed?;
        let sources = search_sources_of(
            self.store.read_rows(SearchSourcesOfParams { key: key.clone() }).await.unwrap(),
        )
        .unwrap();
        let groups = search_cards_of(
            self.store.read_rows(SearchCardRowsOfParams { key: key.clone() }).await.unwrap(),
        )
        .unwrap();
        Some(crate::candidate_search::CandidateSearch {
            query: head.query,
            sources,
            groups,
            status: head.status,
        })
    }
}
