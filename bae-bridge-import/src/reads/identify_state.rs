//! The identify state a candidate's pane shows and that state's match cards,
//! each a live query of its own.

use bae_identify::MatchCards;
use bae_import::tables::import_state::identify_state_rows::{candidate_cards_of, runtime_view_of};
use bae_import::{CandidateKey, CandidateRuntimeView};
use bae_store::{DbError, Store};

coven::read!(
    ShownRuntime(key: bae_import::CandidateKey),
    r#"
    SELECT identify.*
    FROM @bae_import::tables::import_state::identify_state_rows::IdentifyStateRows(
        keys: (SELECT :key AS candidate_key)) AS identify
"#
);

coven::read!(
    ShownCards(key: bae_import::CandidateKey),
    r#"
    SELECT shown.*
    FROM @bae_import::tables::import_state::identify_state_rows::ShownCardRows(key: :key) AS shown
    ORDER BY shown.card_order, shown.section_number, shown.row_kind = 'narrowed_out',
        shown.row_order
"#
);

/// The identify state `key`'s pane shows and what is running for it, live.
pub(crate) fn subscribe_runtime_view(
    store: &Store,
    key: &CandidateKey,
) -> coven::LiveQuery<CandidateRuntimeView, DbError> {
    store.subscribe(ShownRuntimeParams { key: key.clone() }).process(|rows| {
        runtime_view_of(bae_store::exactly_one::<ShownRuntimeParams, _>(rows)?.identify)
    })
}

/// The match cards of the identify state `key`'s pane shows, live.
pub(crate) fn subscribe_shown_cards(
    store: &Store,
    key: &CandidateKey,
) -> coven::LiveQuery<MatchCards, DbError> {
    store
        .subscribe(ShownCardsParams { key: key.clone() })
        .process(|rows| candidate_cards_of(rows.into_iter().map(|row| row.shown)))
}

#[cfg(test)]
#[path = "identify_state_tests.rs"]
mod tests;
