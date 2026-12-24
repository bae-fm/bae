//! A candidate's typed search as the pane reads it, in three live queries: its
//! head, the part of each source that has not answered and its match cards.

use bae_catalogs::catalog::LookupCatalog;
use bae_identify::release_group::ReleaseGroup;
use bae_import::tables::import_state::search_reads::{
    search_cards_of, search_head_of, search_source_of,
};
use bae_import::{CandidateKey, SearchHead, SourceSearch};
use bae_store::{DbError, Store};

coven::read!(
    ShownSearchHead(key: bae_import::CandidateKey),
    r#"
    SELECT head.*
    FROM @bae_import_tables::import_state::search_reads::SearchHeadFacts(key: :key) AS head
"#
);

coven::read!(
    ShownSearchSources(key: bae_import::CandidateKey),
    r#"
    SELECT part.*
    FROM @bae_import_tables::import_state::search_reads::SearchSourceParts(key: :key) AS part
    WHERE part.state IN ('searching', 'failed')
    ORDER BY part.position
"#
);

coven::read!(
    ShownSearchCards(key: bae_import::CandidateKey),
    r#"
    SELECT cards.*
    FROM @bae_import_tables::import_state::search_reads::TypedSearchCardRows(key: :key) AS cards
    ORDER BY cards.drawn_place
"#
);

/// The head of the search `key` holds, live: its typed search while it holds
/// one, and the clues the search form suggests.
pub(crate) fn subscribe_search_head(
    store: &Store,
    key: &CandidateKey,
) -> coven::LiveQuery<SearchHead, DbError> {
    store.subscribe(ShownSearchHeadParams { key: key.clone() }).process(|rows| {
        search_head_of(bae_store::exactly_one::<ShownSearchHeadParams, _>(rows)?.head)
    })
}

/// The part of each catalog still searching `key`'s typed search or failed at it, live,
/// in the catalogs' order; none while it holds no search.
pub(crate) fn subscribe_search_sources(
    store: &Store,
    key: &CandidateKey,
) -> coven::LiveQuery<Vec<(LookupCatalog, SourceSearch)>, DbError> {
    store
        .subscribe(ShownSearchSourcesParams { key: key.clone() })
        .process(|rows| rows.into_iter().map(|row| search_source_of(row.part)).collect())
}

/// The match cards of `key`'s typed search, live.
pub(crate) fn subscribe_search_cards(
    store: &Store,
    key: &CandidateKey,
) -> coven::LiveQuery<Vec<ReleaseGroup>, DbError> {
    store
        .subscribe(ShownSearchCardsParams { key: key.clone() })
        .process(|rows| search_cards_of(rows.into_iter().map(|row| row.cards)))
}

#[cfg(test)]
#[path = "typed_search_tests.rs"]
mod tests;
