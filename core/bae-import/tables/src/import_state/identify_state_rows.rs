//! The identify state a key's pane shows, and the match cards of that state,
//! as two fragments, one for each live query a screen runs, with what each
//! one's rows decode to.
//!
//! One statement decides which owner the state is the state of: the queue's
//! wait while the key's standing queues its identification; the run it names
//! while the standing runs, writes or reads a pick for it, or, for a key with
//! no identification standing (a library release's re-identify session), the
//! key's chosen run, whatever it has answered; otherwise the verdict stored
//! for the key's current files, else nothing. The state's rows and the cards'
//! rows are the rows of that owner.

use super::signal_rows::StoredPaneSignals;
use super::verdict_rows::{outcome_of, verdict_row_of_state};
use super::*;
use bae_identify::{IdentifyStateView, NoCards};
use bae_import_base::candidate_standing::{CandidateRuntimeView, ShownIdentifyState, ShownState};

// Which owner each key of `keys` shows the identify state of: `queued` for
// the wait, `run` with the run's number, `stored` with the content hash its
// verdict is stored under, or `idle`.
coven::fragment!(
    ShownOwner with keys(candidate_key TEXT) {
        shown_key: sql,
        shown: sql,
        shown_content_hash: sql,
        shown_run: sql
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
        LEFT JOIN @crate::import_state::fragments::Standing(keys: (SELECT * FROM keys))
            AS standing ON standing.standing_key = keys.candidate_key
        LEFT JOIN @crate::import_state::run_rows::ChosenRun(keys: (SELECT * FROM keys))
            AS chosen ON chosen.chosen_key = keys.candidate_key
        LEFT JOIN @crate::import_state::current_owner::CurrentOwner(
            keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    ) AS shown
"#);

// The identify state of each key of `keys`: which owner it shows, and the
// owner's current state, signals and verdict facts.
coven::fragment!(
    IdentifyStateRows with keys(candidate_key TEXT) {
        state_key: bae_import_base::CandidateKey,
        shown: String,
        musicbrainz_wait: bool,
        search_musicbrainz_wait: bool,
        link_musicbrainz_wait: bool
    },
    r#"
    WITH shown AS (
        SELECT * FROM @crate::import_state::identify_state_rows::ShownOwner(
            keys: (SELECT * FROM keys))
    ), owners AS (
        SELECT shown.shown_content_hash AS content_hash, shown.shown_run AS identify_run
        FROM shown
        WHERE shown.shown IN ('run', 'stored')
    )
    SELECT keys.candidate_key AS state_key, shown.shown,
        EXISTS (SELECT 1 FROM import_identify_run_musicbrainz_wait AS wait
                WHERE wait.identify_run = shown.shown_run) AS musicbrainz_wait,
        EXISTS (SELECT 1 FROM import_candidate_search AS typed
                JOIN import_candidate_search_source AS part
                    ON part.search_run = typed.search_run
                WHERE typed.candidate_key = keys.candidate_key AND part.musicbrainz_busy)
            AS search_musicbrainz_wait,
        EXISTS (SELECT 1 FROM @crate::album_link_waits::WaitingAlbumLinks AS linking
                WHERE linking.linking_key = keys.candidate_key) AS link_musicbrainz_wait,
        state.*, facts.*
    FROM keys
    CROSS JOIN shown ON shown.shown_key = keys.candidate_key
    LEFT JOIN @crate::import_state::state_fragments::CurrentState(
        owner: (SELECT * FROM owners),
        cell_cards_of: (SELECT NULL AS content_hash, NULL AS identify_run WHERE 0)) AS state ON state.owner_row =
            COALESCE(shown.shown_content_hash, 'run ' || shown.shown_run)
    LEFT JOIN @crate::import_state::card_fragments::VerdictFacts(
        owner: (SELECT * FROM owners)) AS facts ON facts.facts_row =
            COALESCE(shown.shown_content_hash, 'run ' || shown.shown_run)
"#);

// The cards of the owner the key shows the identify state of, one row for each
// pressing row, in the order the pane draws them.
coven::fragment!(
    ShownCardRows(key: bae_import_base::CandidateKey),
    r#"
    WITH owners AS (
        SELECT shown.shown_content_hash AS content_hash, shown.shown_run AS identify_run
        FROM @crate::import_state::identify_state_rows::ShownOwner(
            keys: (SELECT :key AS candidate_key)) AS shown
        WHERE shown.shown IN ('run', 'stored')
    )
    SELECT cards.*
    FROM @crate::import_state::card_fragments::VerdictCardRows(
        owner: (SELECT * FROM owners)) AS cards
"#
);

/// The state the owner's rows hold, its ledger without its cells' cards, and
/// the sample rate its signals say rules out a CD.
fn state_of(
    key: &CandidateKey,
    row: &IdentifyStateRows,
) -> Result<(IdentifyStateView<NoCards>, Option<u32>), DbError> {
    let missing =
        |what: &str| DbError::unreadable(format!("the {what} of {key}'s state"), None::<String>);
    let state = row.state.as_ref().ok_or_else(|| missing("stored rows"))?;
    let verdict = verdict_row_of_state(state)?.ok_or_else(|| missing("verdict row"))?;
    let matches = super::match_record::match_rows_of(&state.owner_row, &state.candidate_matches)?;
    let (outcome, _) = outcome_of::<NoCards>(verdict, matches)?;
    let not_cd_rate = StoredPaneSignals::of(state.signals.as_ref())
        .map(StoredPaneSignals::signals)
        .transpose()?
        .and_then(|signals| signals.origin.not_cd_rate);
    let facts = super::cards_read::verdict_facts_of(row.facts.as_ref())?;
    let cover_failure = state
        .pick_cover
        .as_ref()
        .map(|row| super::pick_cover_rows::pick_cover_of(&row.pick_cover))
        .transpose()?
        .and_then(|pick| pick.failure());
    Ok((IdentifyStateView::of(outcome, facts).with_cover_failure(cover_failure), not_cd_rate))
}

/// The view of the identify state and what runs for the key that
/// [`IdentifyStateRows`] states of it.
pub fn runtime_view_of(row: IdentifyStateRows) -> Result<CandidateRuntimeView, DbError> {
    let key = row.state_key.clone();
    let identify_state = match row.shown.as_str() {
        "queued" => ShownIdentifyState::Queued,
        "run" | "stored" => {
            let (view, not_cd_rate) = state_of(&key, &row)?;
            ShownIdentifyState::State(ShownState { view, not_cd_rate })
        }
        "idle" => ShownIdentifyState::State(ShownState::idle()),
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
        musicbrainz_busy: row.musicbrainz_wait
            || row.search_musicbrainz_wait
            || row.link_musicbrainz_wait,
    })
}

/// The match cards of an identify state, from the card rows [`ShownCardRows`]
/// returns in the order the pane draws them.
pub fn candidate_cards_of(
    rows: impl IntoIterator<Item = ShownCardRows>,
) -> Result<bae_identify::MatchCards, DbError> {
    super::cards_read::match_cards_of(rows.into_iter().map(|row| row.cards.rows))
}

// The state fragment as the domain's tests read it.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    IdentifyStateOf(key: bae_import_base::CandidateKey),
    r#"
    SELECT identify.*
    FROM @crate::import_state::identify_state_rows::IdentifyStateRows(
        keys: (SELECT :key AS candidate_key)) AS identify
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// The identify state `key`'s pane shows and what is running for it, live.
    pub fn subscribe_candidate_runtime(
        &self,
        key: &CandidateKey,
    ) -> coven::LiveQuery<CandidateRuntimeView, DbError> {
        self.store.subscribe(IdentifyStateOfParams { key: key.clone() }).process(|rows| {
            runtime_view_of(bae_store::exactly_one::<IdentifyStateOfParams, _>(rows)?.identify)
        })
    }
}
