//! Each identify run in flight (`import_identify_run`), stored in the shape
//! of the verdict it may end on: how it stands is a verdict row, its matches
//! and its ledger rows, and what extraction read for it is a signals row,
//! each owned by the run (see `Owner::Run`).
//!
//! A folder candidate's run has its rows only while the candidate's standing
//! names the run. Its first state is written in the write that starts it
//! (`ImportTables::start_candidate_run`), a later one only while the standing
//! still names it (`ImportTables::publish_candidate_run`), and the run table's
//! triggers delete it in whatever write moves the standing off it. A library
//! release's re-identify run has no standing: its rows stay until the run
//! ends or the release's sheet closes. The run that checks a candidate's
//! stored answer against its pictures (`picture_check`) has no standing
//! either, and no screen shows it as the candidate's run. So every other run
//! of a key with no identification standing is a release's.
//!
//! Beside it, `import_candidate_run` has each run of a folder candidate that
//! started and whether its answer is refused, which a combine or a separation
//! sets for the candidates it replaces, and an Import asked over a later run
//! for its candidate.
//! Its tables are `run_rows.sql`, which every device's library holds.

use super::signal_rows::{store_signals, StoredPaneSignals, StoredSignals};
use super::standing_rows::change_identification_on;
use super::verdict_rows::{outcome_of, store_outcome};
use super::verdict_rows::{Outcome, Owner};
use super::*;
use bae_catalogs::source_release::SourceRelease;
use bae_identify::signals::Signals;
use bae_identify::{IdentifyState, PublishedRun, RunOutcome, VerdictCards};
use bae_import_base::candidate_standing::{
    IdentificationChange, IdentificationMove, IdentificationStage, StoredRuntime,
};
use bae_import_base::CandidateFiles;
use bae_import_base::IdentifyRunId;
use bae_store::WriteStatements as _;

// The run in flight each key of `keys` shows: the one its standing names,
// else a release's running run before its others, newest first; NULL for a
// key with none.
coven::fragment!(
    ChosenRun complete with keys(candidate_key TEXT) {
        chosen_key: bae_import_base::CandidateKey,
        identify_run: Option<i64>
    },
    r#"
    SELECT keys.candidate_key AS chosen_key, (
        SELECT run.identify_run
        FROM import_identify_run AS run
        CROSS JOIN import_candidate_verdict AS verdict ON verdict.identify_run = run.identify_run
        LEFT JOIN import_candidate_standing AS standing
            ON standing.candidate_key = run.candidate_key
        WHERE run.candidate_key = keys.candidate_key
            AND run.picture_check = 0
            AND (standing.identification IS NULL OR run.identify_run = standing.identify_run)
        ORDER BY verdict.kind = 'running' DESC, run.identify_run DESC
        LIMIT 1
    ) AS identify_run
    FROM keys
"#);

coven::fragment!(
    RuntimeRows with keys(candidate_key TEXT) {
        runtime_key: bae_import_base::CandidateKey,
        runtime_run: Option<i64>
    },
    r#"
    WITH chosen AS (
        SELECT run.chosen_key AS candidate_key, run.identify_run AS identify_run
        FROM @crate::import_state::run_rows::ChosenRun(keys: (SELECT * FROM keys)) AS run
    ), owners AS (
        SELECT NULL AS content_hash, chosen.identify_run AS identify_run
        FROM chosen
        WHERE chosen.identify_run IS NOT NULL
    )
    SELECT chosen.candidate_key AS runtime_key, chosen.identify_run AS runtime_run,
        standing.*, state.*
    FROM chosen
    LEFT JOIN @crate::import_state::fragments::Standing(
        keys: (SELECT * FROM keys)) AS standing ON standing.standing_key = chosen.candidate_key
    LEFT JOIN @crate::import_state::state_fragments::CurrentState(
        owner: (SELECT * FROM owners), cell_cards_of: (SELECT * FROM owners)) AS state ON state.owner_row = 'run ' || chosen.identify_run
"#);

// The run each key shows, with the cards it published: one row for each
// pressing row of its cards.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    RuntimeOf(key: bae_import_base::CandidateKey),
    r#"
    SELECT runtime.*, cards.*
    FROM @crate::import_state::run_rows::RuntimeRows(
        keys: (SELECT :key AS candidate_key)) AS runtime
    LEFT JOIN @crate::import_state::card_fragments::KeyOwnerCards(
        keys: (SELECT :key AS candidate_key)) AS cards
        ON cards.cards_key = runtime.runtime_key AND cards.owner_kind = 'run'
    ORDER BY cards.drawn_place
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    EveryRuntime,
    r#"
    WITH keys AS (
        SELECT standing.candidate_key AS candidate_key FROM import_candidate_standing AS standing
        UNION SELECT run.candidate_key FROM import_identify_run AS run
            JOIN import_candidate_verdict AS verdict ON verdict.identify_run = run.identify_run
            WHERE run.picture_check = 0
        UNION SELECT typed.candidate_key FROM import_candidate_search AS typed
    )
    SELECT runtime.*, cards.*
    FROM @crate::import_state::run_rows::RuntimeRows(keys: (SELECT * FROM keys))
        AS runtime
    LEFT JOIN @crate::import_state::card_fragments::KeyOwnerCards(
        keys: (SELECT * FROM keys)) AS cards
        ON cards.cards_key = runtime.runtime_key AND cards.owner_kind = 'run'
    ORDER BY runtime.runtime_key, cards.drawn_place
"#
);

coven::read!(
    RunSignals(key: bae_import_base::CandidateKey, run: i64),
    r#"
    WITH owners AS (
        SELECT NULL AS content_hash, run.identify_run AS identify_run
        FROM import_identify_run AS run
        WHERE run.candidate_key = :key AND run.identify_run = :run
    )
    SELECT signals.*, lines.*
    FROM @crate::import_state::state_fragments::Signals(
        owner: (SELECT * FROM owners)) AS signals
    LEFT JOIN @crate::import_state::state_fragments::SignalTextPool(
        owner: (SELECT * FROM owners)) AS lines ON lines.owner_row = signals.owner_row
"#
);

/// What a key's row of a runtime read holds, as the runtime shows it: where the
/// key stands and what the run it names last published, with that run's
/// `cards`.
/// What is in flight for the key of `runtime`, as its snapshot shows it, with
/// the cards `cards` of its run; `None` when nothing is.
pub fn runtime_snapshot_of(
    runtime: RuntimeRows,
    cards: VerdictCards,
) -> Result<Option<bae_import_base::CandidateRuntimeSnapshot>, DbError> {
    let (key, stored) = runtime_of(runtime, cards)?;
    Ok(bae_import_base::candidate_standing::compose(&key, &stored))
}

pub(crate) fn runtime_of(
    runtime: RuntimeRows,
    cards: VerdictCards,
) -> Result<(CandidateKey, StoredRuntime), DbError> {
    let key = runtime.runtime_key.clone();
    let standing = super::standing_of(runtime.standing.clone(), &key)?;
    Ok((key.clone(), StoredRuntime { standing, run: run_of(&key, runtime, cards)? }))
}

/// What the run a runtime read chose last published, under the key it is of,
/// with its `cards`.
fn run_of(
    key: &CandidateKey,
    row: RuntimeRows,
    cards: VerdictCards,
) -> Result<Option<(IdentifyRunId, PublishedRun)>, DbError> {
    let Some(run) = row.runtime_run else {
        return Ok(None);
    };
    let state = row.state.ok_or_else(|| {
        DbError::unreadable(format!("the stored rows of {key}'s run {run}"), None::<String>)
    })?;
    let owner = format!("run {run}");
    let verdict = super::verdict_rows::verdict_row_of_state(&state)?.ok_or_else(|| {
        DbError::unreadable(format!("the verdict row of {key}'s run {run}"), None::<String>)
    })?;
    let matches = super::match_record::match_rows_of(&owner, &state.candidate_matches)?;
    let (outcome, _) = outcome_of(verdict, matches)?;
    let number = to_u64(run, &format!("{key}'s run number"))?;
    Ok(Some((IdentifyRunId::of_number(number), PublishedRun { outcome, cards })))
}

/// The runtime of the one key the rows of a [`RuntimeOf`] read hold.
#[cfg(any(test, feature = "test-utils"))]
pub fn runtime_in(rows: Vec<RuntimeOfRow>) -> Result<StoredRuntime, DbError> {
    let mut runtimes = runtimes_of(rows.into_iter().map(|row| (row.runtime, row.cards)).collect())?;
    match (runtimes.pop(), runtimes.is_empty()) {
        (Some((_, runtime)), true) => Ok(runtime),
        (held, _) => Err(DbError::unreadable(
            "the keys of a read of one key's runtime",
            held.map_or(0, |_| runtimes.len() + 1),
        )),
    }
}

/// The runtime of each key whose rows `rows` hold, in key order, each key's
/// rows being one after another.
#[cfg(any(test, feature = "test-utils"))]
pub fn runtimes_of(
    rows: Vec<(RuntimeRows, Option<super::card_fragments::KeyOwnerCards>)>,
) -> Result<Vec<(CandidateKey, StoredRuntime)>, DbError> {
    super::runs_by_key(rows, |(runtime, _)| runtime.runtime_key.clone())
        .into_iter()
        .map(|(_, run)| {
            let (runtime, cards) = super::first_with_cards(
                run,
                |(_, card): &mut (RuntimeRows, Option<super::card_fragments::KeyOwnerCards>)| {
                    card.take()
                },
            );
            runtime_of(runtime.0, super::key_verdicts_of(cards)?.run)
        })
        .collect()
}

coven::write!(
    DeleteEveryRun,
    r#"
    DELETE FROM import_identify_run
"#
);

coven::write!(
    DeleteEveryCandidateRun,
    r#"
    DELETE FROM import_candidate_run
"#
);

/// Delete every run's published state, and the record of each candidate's run
/// that started: nothing of a run outlives the process that ran it.
pub fn delete_every_run_on(sql: &WriteContext<'_>) -> Result<(), DbError> {
    sql.run(&DeleteEveryRunParams {})?;
    sql.run(&DeleteEveryCandidateRunParams {})?;
    Ok(())
}

coven::write!(
    InsertCandidateRun(run: i64, key: &'p bae_import_base::CandidateKey, refused: bool),
    r#"
    INSERT INTO import_candidate_run (identify_run, candidate_key, refused)
    VALUES (:run, :key, :refused)
"#
);

coven::write!(
    RefuseCandidateRuns(key: &'p bae_import_base::CandidateKey),
    r#"UPDATE import_candidate_run SET refused = 1 WHERE candidate_key = :key"#
);

coven::read!(
    CandidateRunRefused(run: i64) { refused: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM import_candidate_run AS run
        WHERE run.identify_run = :run AND run.refused = 1
    ) AS refused
"#
);

coven::write!(
    DeleteCandidateRun(run: i64),
    r#"DELETE FROM import_candidate_run WHERE identify_run = :run"#
);

/// Delete the record of `run`, inside the write that stores its answer: a
/// combine or a separation made after it ends no run and refuses nothing.
pub(super) fn forget_run_on(sql: &WriteContext<'_>, run: IdentifyRunId) -> Result<(), DbError> {
    let run = to_i64(run.number(), "an identify run")?;
    sql.run(&DeleteCandidateRunParams { run })?;
    Ok(())
}

/// Refuse the answer of every run of `key` that has started, inside the write
/// of a combine or a separation that replaces the candidate, or of a person's
/// Import that waits for its pick's cover.
pub(super) fn refuse_runs_of_on(sql: &WriteContext<'_>, key: &CandidateKey) -> Result<(), DbError> {
    sql.run(&RefuseCandidateRunsParams { key })?;
    Ok(())
}

/// Whether the answer of `run` is refused. A run of no candidate, and one
/// that has reported nothing, has none refused.
pub(super) fn run_refused_on(
    sql: &impl bae_store::ReadStatements,
    run: IdentifyRunId,
) -> Result<bool, DbError> {
    let run = to_i64(run.number(), "an identify run")?;
    Ok(bae_store::statement_row(sql, &CandidateRunRefusedParams { run })?.refused)
}

coven::write!(
    ClaimRunKey(
        run: i64,
        key: &'p bae_import_base::CandidateKey,
        picture_check: bool,
    ) { candidate_key: bae_import_base::CandidateKey },
    r#"
    INSERT INTO import_identify_run (identify_run, candidate_key, picture_check)
    VALUES (:run, :key, :picture_check)
    ON CONFLICT (identify_run) DO UPDATE SET candidate_key = candidate_key
    RETURNING candidate_key
"#
);

coven::write!(
    BeginRunWait(run: i64, key: &'p bae_import_base::CandidateKey),
    r#"
    INSERT INTO import_identify_run_musicbrainz_wait (identify_run)
    SELECT run.identify_run FROM import_identify_run AS run
    WHERE run.identify_run = :run AND run.candidate_key = :key
    ON CONFLICT (identify_run) DO NOTHING
"#
);

coven::write!(
    EndRunWait(run: i64),
    r#"
    DELETE FROM import_identify_run_musicbrainz_wait WHERE identify_run = :run
"#
);

/// Store `outcome` as how `run` of `key` stands, with each of `releases`
/// its rows name, and `signals`, where given, as what extraction last read
/// for it. An answer ends the run's wait on MusicBrainz, in the same write.
/// `picture_check` says that the run checks a stored answer against the
/// candidate's pictures.
fn store_run_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    run: i64,
    picture_check: bool,
    outcome: &RunOutcome,
    releases: &[SourceRelease],
    signals: Option<&Signals>,
) -> Result<(), DbError> {
    let claim = ClaimRunKeyParams { run, key, picture_check };
    let stored_key = sql.returning_one(&claim)?.candidate_key;
    // Each run is minted for one key.
    assert!(stored_key == *key, "run {run} of {key} is stored as another key's");
    let owner = Owner::Run(run);
    // Store the signals first, because the outcome write checks its rows
    // against their text.
    if let Some(signals) = signals {
        store_signals(sql, owner, signals)?;
    }
    store_outcome(sql, owner, Outcome::of(outcome), false)?;
    crate::source_releases::store_named_releases_on(sql, releases)?;
    if outcome.is_answered() {
        sql.run(&EndRunWaitParams { run })?;
    }
    Ok(())
}

/// How `outcome`, which `run` of `key` published, stands, read in the store's
/// work: a run publishes no `Idle` while it runs.
pub fn published_outcome(
    key: &CandidateKey,
    run: IdentifyRunId,
    outcome: Option<RunOutcome>,
) -> RunOutcome {
    outcome.unwrap_or_else(|| panic!("{key}'s run {run:?} published no state to store"))
}

/// Store how `run` of the library release whose re-identify key is `key`
/// stands, with each of the `releases` it read that its rows name, and the
/// signals it last read where it read new ones.
pub fn store_release_run_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    run: IdentifyRunId,
    outcome: &RunOutcome,
    releases: &[SourceRelease],
    signals: Option<&Signals>,
) -> Result<(), DbError> {
    let run = to_i64(run.number(), "an identify run")?;
    store_run_on(sql, key, run, false, outcome, releases, signals)
}

coven::read!(
    StandingNamesRun(candidate_key: CandidateKey, run: i64) { named: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM import_candidate_standing AS standing
        WHERE standing.candidate_key = :candidate_key AND standing.identify_run = :run
    ) AS named
"#
);

/// Store how `run` of the folder candidate `key` stands, with the releases
/// its rows name, and the signals it last read, if its standing names that
/// run; whether it did.
pub fn publish_candidate_run_on(
    sql: &WriteContext<'_>,
    key: &CandidateKey,
    run: IdentifyRunId,
    outcome: &RunOutcome,
    releases: &[SourceRelease],
    signals: Option<&Signals>,
) -> Result<bool, DbError> {
    let run = to_i64(run.number(), "an identify run")?;
    let named =
        bae_store::statement_row(sql, &StandingNamesRunParams { candidate_key: key.clone(), run })?
            .named;
    if named {
        store_run_on(sql, key, run, false, outcome, releases, signals)?;
    }
    Ok(named)
}

coven::write!(
    DeleteRunOfKey(key: &'p bae_import_base::CandidateKey, run: i64),
    r#"
    DELETE FROM import_identify_run WHERE candidate_key = :key AND identify_run = :run
"#
);

// A cancel ends what a person sees running, which no check is.
coven::write!(
    DeleteRunsOfKey(key: &'p bae_import_base::CandidateKey),
    r#"
    DELETE FROM import_identify_run WHERE candidate_key = :key AND picture_check = 0
"#
);

impl ImportTables {
    /// Where `key` stands and what each of its runs in flight last published.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_candidate_runtime(
        &self,
        key: &CandidateKey,
    ) -> Result<StoredRuntime, DbError> {
        runtime_in(self.store.read_rows(RuntimeOfParams { key: key.clone() }).await?)
    }

    /// Every key something is running for, as [`Self::load_candidate_runtime`]
    /// reads each.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_candidate_runtimes(
        &self,
    ) -> Result<Vec<(CandidateKey, StoredRuntime)>, DbError> {
        let rows = self.store.read_rows(EveryRuntimeParams {}).await?;
        runtimes_of(rows.into_iter().map(|row| (row.runtime, row.cards)).collect())
    }

    /// Whether the answer of `run` is refused; see [`run_refused_on`].
    pub async fn run_answer_refused(&self, run: IdentifyRunId) -> Result<bool, DbError> {
        self.store.read(move |sql| run_refused_on(&sql, run)).await
    }

    /// The signals `run` of `key` last read, as its rows hold them; `None`
    /// once the run's rows are gone or before extraction reported to it.
    pub async fn load_candidate_run_signals(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
    ) -> Result<Option<Signals>, DbError> {
        let key = key.clone();
        let run = to_i64(run.number(), "an identify run")?;
        self.store
            .read(move |sql| {
                let request = RunSignalsParams { key, run };
                let row = statement_optional(&sql, &request)?;
                row.map(|row| {
                    let lines = row.lines.map(|lines| lines.signals_text_pool);
                    StoredPaneSignals::of(Some(&row.signals))
                        .map(|pane| {
                            StoredSignals::of(
                                pane,
                                super::required(lines, "the signals' text lines")?,
                            )
                            .signals()
                        })
                        .transpose()
                })
                .transpose()
                .map(Option::flatten)
            })
            .await
    }

    /// What is in flight for `key`, live: a value as each write of its
    /// standing or runs leaves it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_candidate_runtime_snapshot(
        &self,
        key: &CandidateKey,
    ) -> coven::LiveQuery<Option<bae_import_base::CandidateRuntimeSnapshot>, bae_store::DbError>
    {
        let key = key.clone();
        self.store.subscribe(RuntimeOfParams { key: key.clone() }).process(move |rows| {
            let stored = runtime_in(rows)?;
            Ok(bae_import_base::candidate_standing::compose(&key, &stored))
        })
    }

    /// Start `run` from `key`'s wait for `files`, with `state` as the first
    /// thing it published and the releases it read, in one write: what it
    /// published is stored only if the standing moves to it, and a run the
    /// standing does not move to has its answer refused. A run that
    /// `cancelled` says is cancelled moves nothing: what waits at `key` was
    /// asked for after the cancel. The write asks, so no wait is admitted
    /// between the question and the move. Returns whether the standing moved
    /// to the run.
    pub async fn start_candidate_run(
        &self,
        key: &CandidateKey,
        files: &CandidateFiles,
        run: IdentifyRunId,
        state: &IdentifyState,
        cancelled: impl FnOnce() -> bool + Send + 'static,
    ) -> Result<bool, DbError> {
        let outcome = RunOutcome::of(state);
        let releases = state.read_releases();
        let key = key.clone();
        let change = IdentificationChange::RunStarted { files: files.clone(), run };
        self.store
            .call(move |sql| {
                let outcome = published_outcome(&key, run, outcome);
                let held = match cancelled() {
                    true => false,
                    false => change_identification_on(sql, &key, &change)?
                        .after
                        .is_some_and(|after| after.stage == IdentificationStage::Running { run }),
                };
                sql.run(&InsertCandidateRunParams {
                    run: to_i64(run.number(), "an identify run")?,
                    key: &key,
                    refused: !held,
                })?;
                publish_candidate_run_on(sql, &key, run, &outcome, &releases, None)?;
                Ok(held)
            })
            .await
    }

    /// Store `state` as how `run` of the folder candidate `key` stands, with
    /// each of the releases it read that its rows name, and the signals it
    /// last read where it read new ones, if its standing still names the run;
    /// whether it did.
    pub async fn publish_candidate_run(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        state: &IdentifyState,
        signals: Option<&Signals>,
    ) -> Result<bool, DbError> {
        let outcome = RunOutcome::of(state);
        let releases = state.read_releases();
        let key = key.clone();
        let signals = signals.cloned();
        self.store
            .call(move |sql| {
                let outcome = published_outcome(&key, run, outcome);
                publish_candidate_run_on(sql, &key, run, &outcome, &releases, signals.as_ref())
            })
            .await
    }

    /// Store `state` as how `run` of the library release whose re-identify
    /// key is `key` stands, with each of the releases it read that its rows
    /// name, and the signals it last read where it read new ones. `Idle` ends
    /// the run: its rows go.
    pub async fn publish_release_run(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        state: &IdentifyState,
        signals: Option<&Signals>,
    ) -> Result<(), DbError> {
        self.publish_run_without_standing(key, run, false, state, signals).await
    }

    /// [`Self::publish_release_run`] for the run that checks the stored answer
    /// of the folder candidate `key` against its pictures, which the search
    /// form reads its progress and clues from.
    pub async fn publish_check_run(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        state: &IdentifyState,
        signals: Option<&Signals>,
    ) -> Result<(), DbError> {
        self.publish_run_without_standing(key, run, true, state, signals).await
    }

    async fn publish_run_without_standing(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        picture_check: bool,
        state: &IdentifyState,
        signals: Option<&Signals>,
    ) -> Result<(), DbError> {
        let outcome = RunOutcome::of(state);
        let releases = state.read_releases();
        let key = key.clone();
        let signals = signals.cloned();
        let run = to_i64(run.number(), "an identify run")?;
        self.store
            .call(move |sql| match outcome {
                Some(outcome) => store_run_on(
                    sql,
                    &key,
                    run,
                    picture_check,
                    &outcome,
                    &releases,
                    signals.as_ref(),
                ),
                None => {
                    sql.run(&DeleteRunOfKeyParams { key: &key, run })?;
                    Ok(())
                }
            })
            .await
    }

    /// Delete what `run` of `key` published.
    pub async fn delete_run(&self, key: &CandidateKey, run: IdentifyRunId) -> Result<(), DbError> {
        let key = key.clone();
        let run = to_i64(run.number(), "an identify run")?;
        self.store
            .call(move |sql| {
                sql.run(&DeleteRunOfKeyParams { key: &key, run })?;
                Ok(())
            })
            .await
    }

    /// Write whether MusicBrainz keeps `run` of `key` waiting. A run whose
    /// rows are gone waits for nothing, so it writes nothing.
    pub async fn set_candidate_run_musicbrainz_wait(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        waiting: bool,
    ) -> Result<(), DbError> {
        let key = key.clone();
        let run = to_i64(run.number(), "an identify run")?;
        self.store
            .call(move |sql| {
                if waiting {
                    sql.run(&BeginRunWaitParams { run, key: &key })?;
                } else {
                    sql.run(&EndRunWaitParams { run })?;
                }
                Ok(())
            })
            .await
    }

    /// End `key`'s identification, whatever its standing holds, and every run
    /// of it, a library release's included, in one write.
    pub async fn cancel_candidate_identification(
        &self,
        key: &CandidateKey,
    ) -> Result<IdentificationMove, DbError> {
        let key = key.clone();
        self.store
            .call(move |sql| {
                let moved = change_identification_on(sql, &key, &IdentificationChange::Cancelled)?;
                sql.run(&DeleteRunsOfKeyParams { key: &key })?;
                Ok(moved)
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
pub mod support;
#[cfg(test)]
#[path = "run_rows_tests.rs"]
pub mod tests;
