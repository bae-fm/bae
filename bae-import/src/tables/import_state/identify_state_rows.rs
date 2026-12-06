//! The identify state a key's pane shows, and the match cards of that state,
//! each read by the key.
//!
//! One statement decides which owner the state is the state of: the queue's
//! wait while the key's standing queues its identification; the run it names
//! while the standing runs, writes or reads a pick for it, or, for a key with
//! no identification standing (a library release's re-identify session), the
//! key's chosen run, whatever it has answered; otherwise the verdict stored
//! for the key's current files, else nothing. The state's rows and the cards'
//! rows are the rows of that owner.

use super::signal_rows::{StoredPaneSignals, StoredSignals};
use super::verdict_rows::{outcome_of, verdict_row_of_state};
use super::*;
use crate::candidate_runtime::{
    CandidateRuntimeView, ImportInFlight, ShownIdentifyState, ShownState,
};
use bae_identify::{IdentifyStateView, PublishedRun};

// Which owner each key of `keys` shows the identify state of: `queued` for
// the wait, `run` with the run's number, `stored` with the content hash its
// verdict is stored under, or `idle`.
coven::fragment!(
    ShownOwner with keys(candidate_key TEXT) {
        shown_key: crate::CandidateKey,
        shown: String,
        shown_content_hash: Option<String>,
        shown_run: Option<i64>
    },
    r#"
    SELECT shown.shown_key, shown.shown,
        CASE WHEN shown.shown = 'stored' THEN shown.owner_hash END AS shown_content_hash,
        CASE WHEN shown.shown = 'run' THEN shown.chosen_run END AS shown_run
    FROM (
        SELECT keys.candidate_key AS shown_key,
            CASE
                WHEN standing.identification = 'queued' THEN 'queued'
                WHEN chosen.identify_run IS NULL AND standing.identification
                    IN ('running', 'finalizing', 'reading_pick') THEN 'missing_run'
                WHEN chosen.identify_run IS NOT NULL AND (standing.identification IS NULL
                    OR standing.identification IN ('running', 'finalizing', 'reading_pick'))
                    THEN 'run'
                WHEN owner.content_hash IS NOT NULL AND EXISTS (
                    SELECT 1
                    FROM import_candidate_verdict AS stored
                    WHERE stored.content_hash = owner.content_hash
                        AND stored.identify_run IS owner.identify_run)
                    THEN 'stored'
                ELSE 'idle'
            END AS shown, owner.content_hash AS owner_hash, chosen.identify_run AS chosen_run
        FROM keys
        LEFT JOIN @crate::tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
            AS standing ON standing.standing_key = keys.candidate_key
        LEFT JOIN @crate::tables::import_state::run_rows::ChosenRun(keys: (SELECT * FROM keys))
            AS chosen ON chosen.chosen_key = keys.candidate_key
        LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(
            keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    ) AS shown
"#);

// The identify state of each key of `keys`: which owner it shows, the
// owner's current state, signals and verdict facts, where the key's import
// stands and its typed search.
coven::fragment!(
    IdentifyStateRows with keys(candidate_key TEXT) {
        state_key: crate::CandidateKey,
        shown: String
    },
    r#"
    WITH shown AS (
        SELECT * FROM @crate::tables::import_state::identify_state_rows::ShownOwner(
            keys: (SELECT * FROM keys))
    ), owners AS (
        SELECT shown.shown_content_hash AS content_hash, shown.shown_run AS identify_run
        FROM shown
        WHERE shown.shown IN ('run', 'stored')
    )
    SELECT keys.candidate_key AS state_key, shown.shown, standing.*, state.*, lines.*,
        facts.*, search.*
    FROM keys
    JOIN shown ON shown.shown_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
        AS standing ON standing.standing_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::state_fragments::CurrentState(
        owner: (SELECT * FROM owners),
        cell_cards_of: (SELECT NULL AS content_hash, NULL AS identify_run WHERE 0)) AS state ON state.owner_row =
            COALESCE(shown.shown_content_hash, 'run ' || shown.shown_run)
    LEFT JOIN @crate::tables::import_state::state_fragments::SignalTextPool(
        owner: (SELECT * FROM owners)) AS lines ON lines.owner_row =
            COALESCE(shown.shown_content_hash, 'run ' || shown.shown_run)
    LEFT JOIN @crate::tables::import_state::card_fragments::VerdictFacts(
        owner: (SELECT * FROM owners)) AS facts ON facts.facts_row =
            COALESCE(shown.shown_content_hash, 'run ' || shown.shown_run)
    LEFT JOIN @crate::tables::import_state::search_rows::RuntimeSearch(
        keys: (SELECT * FROM keys)) AS search ON search.search_key = keys.candidate_key
"#);

coven::read!(
    writer IdentifyStateOf(key: crate::CandidateKey),
    r#"
    SELECT identify.*
    FROM @crate::tables::import_state::identify_state_rows::IdentifyStateRows(
        keys: (SELECT :key AS candidate_key)) AS identify
"#
);

// The cards of the owner the key shows the identify state of, one row for each
// pressing row, in the order the pane draws them.
coven::read!(
    writer CandidateCardRows(key: crate::CandidateKey),
    r#"
    WITH owners AS (
        SELECT shown.shown_content_hash AS content_hash, shown.shown_run AS identify_run
        FROM @crate::tables::import_state::identify_state_rows::ShownOwner(
            keys: (SELECT :key AS candidate_key)) AS shown
        WHERE shown.shown IN ('run', 'stored')
    )
    SELECT cards.*
    FROM @crate::tables::import_state::card_fragments::VerdictCardRows(
        owner: (SELECT * FROM owners)) AS cards
    ORDER BY cards.card_order, cards.section_number, cards.row_kind = 'narrowed_out',
        cards.row_order
"#
);

/// The state a run shows: what it published, built from its rows.
fn run_state_of(
    key: &CandidateKey,
    row: &IdentifyStateRows,
) -> Result<(IdentifyStateView, Option<u32>, Option<bae_identify::signals::Signals>), DbError> {
    let missing =
        |what: &str| DbError::unreadable(format!("the {what} of {key}'s run"), None::<String>);
    let state = row.state.as_ref().ok_or_else(|| missing("stored rows"))?;
    let verdict = verdict_row_of_state(state)?.ok_or_else(|| missing("verdict row"))?;
    let matches = super::match_record::match_rows_of(&state.owner_row, &state.candidate_matches)?;
    let (outcome, _) = outcome_of(verdict, matches)?;
    let signals = StoredPaneSignals::of(state.signals.as_ref())
        .map(|pane| {
            let lines = row.lines.as_ref().map(|lines| lines.signals_text_pool.clone());
            StoredSignals::of(pane, super::required(lines, "the signals' text lines")?).signals()
        })
        .transpose()?;
    let published = PublishedRun {
        outcome,
        signals,
        cards: super::cards_read::verdict_facts_of(row.facts.as_ref())?,
    };
    Ok((published.view(), published.rate_ruling_out_cd(), published.signals))
}

/// The view of the identify state and what runs for the key that one row of
/// [`IdentifyStateOf`] holds.
pub(crate) fn runtime_view_of(row: IdentifyStateOfRow) -> Result<CandidateRuntimeView, DbError> {
    let row = row.identify;
    let key = row.state_key.clone();
    let standing = super::standing_of(row.standing.clone(), &key)?;
    let search = super::run_rows::search_of(row.search.clone())?;
    let (identify_state, signals) = match row.shown.as_str() {
        "queued" => (ShownIdentifyState::Queued, None),
        "run" => {
            let (view, not_cd_rate, signals) = run_state_of(&key, &row)?;
            (ShownIdentifyState::State(ShownState { view, not_cd_rate }), signals)
        }
        "stored" => {
            let state = row.state.clone().ok_or_else(|| {
                DbError::unreadable(format!("the stored rows of {key}'s verdict"), None::<String>)
            })?;
            let current = super::current_state_of(state)?;
            let not_cd_rate =
                current.signals.as_ref().and_then(|signals| signals.origin.not_cd_rate);
            let cards = super::cards_read::verdict_facts_of(row.facts.as_ref())?;
            let view = super::stored_verdict_view(Some(&current), cards).ok_or_else(|| {
                DbError::unreadable(format!("the stored verdict of {key}"), None::<String>)
            })?;
            (ShownIdentifyState::State(ShownState { view, not_cd_rate }), None)
        }
        "idle" => (ShownIdentifyState::State(ShownState::idle()), None),
        "missing_run" => {
            return Err(DbError::unreadable(
                format!("the run that {key}'s standing names"),
                None::<String>,
            ));
        }
        other => return Err(DbError::unreadable("the shown identify state", other)),
    };
    Ok(CandidateRuntimeView {
        identify_state,
        has_cards: row.facts.as_ref().is_some_and(|facts| facts.has_cards),
        import: standing.import.map(|import| ImportInFlight { step: import.step }),
        search,
        signals,
    })
}
