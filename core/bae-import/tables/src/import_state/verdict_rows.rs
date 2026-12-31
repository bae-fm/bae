//! The identify verdict as its own row, its matches, and the read back.
//!
//! One `import_candidate_verdict` row holds a whole terminal verdict — found,
//! nothing anywhere, manual only, or failed — and the ordered release-match
//! rows (see `match_rows`) and the rows of the ledger it recorded (see
//! `ledger_rows`) hang off it. Deleting the row clears them with it, so a
//! candidate can neither hold two verdicts nor keep matches without one.
//!
//! A run in flight is stored in the same rows, owned by the run rather than by
//! a candidate's files ([`Owner`]): how it stands, the ledger as it stands and
//! the releases its answers so far combine to, then the answer it reached.
//! Its table is `verdict_rows.sql`, which every device's library holds.

use super::ledger_rows::{
    delete_ledger, step_columns, store_ledger, MatchPositions, StoredCells, StoredLedger,
};
use super::match_rows::{store_match, Listing, MatchOwner, StoredMatches, Written};
use super::verdict_failure_rows::{failures_of, store_failures};
use super::verdict_layout::{verdict_text_on, VerdictLayout};
use super::*;
use bae_catalogs::search::MetadataResult;
use bae_catalogs::InternalFailure;
use bae_identify::{
    Declined, Findings, FolderCheck, IdentifyFailure, IdentifyRunView, MediumConflict, NamedNote,
    RunOutcome, TerminalVerdict,
};
use bae_store::WriteStatements as _;

/// Whose verdict-shaped rows these are: a candidate's verdict, under its
/// files' content hash, or how a run in flight stands, under the run.
#[derive(Clone, Copy, Debug)]
pub(super) enum Owner<'a> {
    Candidate(&'a str),
    Run(i64),
}

impl Owner<'_> {
    pub(super) fn content_hash(self) -> Option<String> {
        match self {
            Self::Candidate(content_hash) => Some(content_hash.to_string()),
            Self::Run(_) => None,
        }
    }

    pub(super) fn run(self) -> Option<i64> {
        match self {
            Self::Candidate(_) => None,
            Self::Run(run) => Some(run),
        }
    }
}

impl std::fmt::Display for Owner<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Candidate(content_hash) => f.write_str(content_hash),
            Self::Run(run) => write!(f, "run {run}"),
        }
    }
}

/// The id of an `import_candidate_verdict` row, which every row under the
/// verdict (its failures, its ledger, its matches and their lists) names it
/// by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct VerdictId(i64);

impl rusqlite::ToSql for VerdictId {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        self.0.to_sql()
    }
}

impl rusqlite::types::FromSql for VerdictId {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        i64::column_result(value).map(Self)
    }
}

impl std::fmt::Display for VerdictId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "verdict {}", self.0)
    }
}

/// An outcome as its rows store it: a run's state while its lookups are out,
/// or the verdict a run ended on.
#[derive(Clone, Copy)]
pub enum Outcome<'a> {
    Running { ledger: &'a IdentifyRunView, findings: &'a Findings, track_count: u32 },
    Settled(&'a TerminalVerdict),
}

impl<'a> Outcome<'a> {
    pub fn of(outcome: &'a RunOutcome) -> Self {
        match outcome {
            RunOutcome::Running { ledger, findings, track_count } => {
                Self::Running { ledger, findings, track_count: *track_count }
            }
            RunOutcome::Answered(verdict) => Self::Settled(verdict),
        }
    }

    pub(super) fn ledger(self) -> Option<&'a IdentifyRunView> {
        match self {
            Self::Running { ledger, .. } => Some(ledger),
            Self::Settled(verdict) => verdict.ledger(),
        }
    }

    pub(super) fn findings(self) -> Option<&'a Findings> {
        match self {
            Self::Running { findings, .. } => Some(findings),
            Self::Settled(verdict) => verdict.findings(),
        }
    }

    /// How many tracks the folder played, for an outcome that holds findings.
    pub(super) fn track_count(self) -> Option<u32> {
        match self {
            Self::Running { track_count, .. } => Some(track_count),
            Self::Settled(TerminalVerdict::Found { track_count, .. })
            | Self::Settled(TerminalVerdict::Failed { track_count, .. }) => Some(*track_count),
            Self::Settled(_) => None,
        }
    }

    fn running(self) -> bool {
        matches!(self, Self::Running { .. })
    }
}

coven::write!(
    DeleteVerdict(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_verdict WHERE content_hash = :content_hash
"#
);

/// Clear whatever verdict stands under `content_hash`. The match rows go with
/// it: they hang off the verdict row.
pub(super) fn delete_verdict(sql: &WriteContext<'_>, content_hash: &str) -> Result<(), DbError> {
    sql.run(&DeleteVerdictParams { content_hash })?;
    Ok(())
}

/// Write one whole verdict, the matches it found and the ledger it recorded
/// over whatever verdict stood under this hash: the verdict row and each
/// match row in place, so the candidate never reads as holding no verdict or
/// no matches on its way from one verdict to another, and the matches past
/// the new last go.
pub(super) fn store_verdict(
    sql: &WriteContext<'_>,
    content_hash: &str,
    identification: &DbCandidateIdentifyResult,
) -> Result<(), DbError> {
    store_outcome(
        sql,
        Owner::Candidate(content_hash),
        Outcome::Settled(&identification.verdict),
        identification.kept_own_draft,
    )
}

// The verdict's row, written over the one its owner holds. The only rows an
// insert here can conflict with are that one: the owner's, by content_hash or
// by identify_run.
coven::write!(
    UpsertVerdict(
        content_hash: Option<String>,
        identify_run: Option<i64>,
        kind: &'static str,
        track_count: Option<u32>,
        error_detail: Option<&'p str>,
        disc_id_step: Option<&'static str>,
        barcode_step: Option<&'static str>,
        catalog_step: Option<&'static str>,
        isrc_step: Option<&'static str>,
        search_step: Option<&'static str>,
        search_album: Option<&'p str>,
        search_artist: Option<&'p str>,
        artwork_position: Option<u32>,
        artwork_total: Option<u32>,
        medium_conflict: Option<&'static str>,
        unattended_pick: Option<&'p str>,
        declined: Option<&'static str>,
        kept_own_draft: bool,
    ) { verdict_id: super::verdict_rows::VerdictId },
    r#"
    INSERT INTO import_candidate_verdict
        (content_hash, identify_run, kind, track_count, error_detail, disc_id_step,
        barcode_step, catalog_step, isrc_step, search_step, search_album, search_artist,
        artwork_position, artwork_total, medium_conflict, unattended_pick, declined,
        kept_own_draft)
    VALUES (:content_hash, :identify_run, :kind, :track_count, :error_detail, :disc_id_step,
        :barcode_step, :catalog_step, :isrc_step, :search_step, :search_album, :search_artist,
        :artwork_position, :artwork_total, :medium_conflict, :unattended_pick, :declined,
        :kept_own_draft)
    ON CONFLICT DO UPDATE SET
        kind = excluded.kind, track_count = excluded.track_count, error_detail =
        excluded.error_detail, disc_id_step = excluded.disc_id_step, barcode_step =
        excluded.barcode_step, catalog_step = excluded.catalog_step, isrc_step =
        excluded.isrc_step, search_step = excluded.search_step, search_album =
        excluded.search_album, search_artist = excluded.search_artist, artwork_position =
        excluded.artwork_position, artwork_total = excluded.artwork_total, medium_conflict =
        excluded.medium_conflict, unattended_pick = excluded.unattended_pick, declined =
        excluded.declined, kept_own_draft = excluded.kept_own_draft
    RETURNING verdict_id
"#
);

/// Write `outcome` as `owner`'s, over whatever it stored before, as
/// [`store_verdict`] writes a verdict. Only a run in flight stores a ledger
/// that has not settled.
pub(super) fn store_outcome(
    sql: &WriteContext<'_>,
    owner: Owner<'_>,
    outcome: Outcome<'_>,
    kept_own_draft: bool,
) -> Result<(), DbError> {
    let (kind, track_count) = match outcome {
        Outcome::Running { track_count, .. } => ("running", Some(track_count)),
        Outcome::Settled(TerminalVerdict::Found { track_count, .. }) => {
            ("found", Some(*track_count))
        }
        Outcome::Settled(TerminalVerdict::NotFoundAnywhere { .. }) => ("not_found", None),
        Outcome::Settled(TerminalVerdict::ManualOnly { track_count, .. }) => {
            ("manual_only", Some(*track_count))
        }
        Outcome::Settled(TerminalVerdict::Failed { track_count, .. }) => {
            ("failed", Some(*track_count))
        }
        Outcome::Settled(TerminalVerdict::Error { .. }) => ("error", None),
    };
    let steps = step_columns(owner, outcome.ledger(), outcome.running());
    let medium_conflict =
        outcome.findings().and_then(|findings| findings.medium_conflict).map(|conflict| {
            match conflict {
                MediumConflict::CdRip => "cd_rip",
                MediumConflict::NotCdAudio => "not_cd_audio",
            }
        });
    let failures: &[IdentifyFailure] = match outcome {
        Outcome::Settled(TerminalVerdict::Failed { failures, .. }) => {
            // A run fails only on a lookup that failed.
            assert!(!failures.is_empty(), "failed verdict for {owner} contains no failed lookup");
            failures
        }
        Outcome::Running { .. } | Outcome::Settled(_) => &[],
    };
    let error_detail = match outcome {
        Outcome::Settled(TerminalVerdict::Error { failure }) => Some(failure.detail.as_str()),
        Outcome::Running { .. } | Outcome::Settled(_) => None,
    };
    let (unattended_pick, declined) = decision_columns(outcome);
    let verdict = sql
        .returning_one(&UpsertVerdictParams {
            content_hash: owner.content_hash(),
            identify_run: owner.run(),
            kind,
            track_count,
            error_detail,
            disc_id_step: steps.disc_id,
            barcode_step: steps.barcode,
            catalog_step: steps.catalog,
            isrc_step: steps.isrc,
            search_step: steps.search,
            search_album: steps.search_album,
            search_artist: steps.search_artist,
            artwork_position: outcome
                .ledger()
                .and_then(|ledger| ledger.artwork_image)
                .map(|image| image.position),
            artwork_total: outcome
                .ledger()
                .and_then(|ledger| ledger.artwork_image)
                .map(|image| image.total),
            medium_conflict,
            unattended_pick,
            declined,
            kept_own_draft,
        })?
        .verdict_id;
    store_failures(sql, verdict, failures)?;
    // The ledger's rows link the match rows, and the rows under each match
    // name what the match row below may change (its cover's address, its
    // media's kind), so the previous verdict's go first. The import list
    // reads none of them.
    delete_ledger(sql, verdict)?;
    super::match_rows::delete_verdict_match_entries(sql, verdict)?;
    // store_outcome checks each row against the text the owner's signals and
    // choices hold now, in this write, so it never stores a row it has not
    // checked.
    let layout = match (outcome.findings(), outcome.track_count()) {
        (Some(findings), Some(track_count)) => {
            let text = verdict_text_on(sql, owner, outcome.ledger())?;
            VerdictLayout::of(findings, outcome.ledger(), &text, track_count)
        }
        _ => VerdictLayout::empty(),
    };
    let written = store_matches(sql, verdict, outcome, &layout)?;
    super::match_rows::delete_verdict_matches_from(sql, verdict, written.len())?;
    layout.store_text(sql, verdict)?;
    if let Some(ledger) = outcome.ledger() {
        let positions: MatchPositions<'_> = written
            .iter()
            .enumerate()
            .map(|(position, result)| {
                ((result.source, result.release_id.as_str()), (position, *result))
            })
            .collect();
        // Only a run in flight stores a cell as queued or under way.
        let asked_by = outcome
            .running()
            .then(|| owner.run().expect("an outcome that is still running is a run's"));
        store_ledger(sql, verdict, ledger, &positions, asked_by)?;
    }
    Ok(())
}

/// What `outcome` decides about its releases, as its row stores it: for a
/// found verdict, the release it picks unattended by the one rule
/// ([`bae_identify::unattended_pick`]), or why it picks none. Every other
/// outcome decides nothing.
fn decision_columns<'a>(outcome: Outcome<'a>) -> (Option<&'a str>, Option<&'static str>) {
    let Outcome::Settled(TerminalVerdict::Found { findings, track_count, .. }) = outcome else {
        return (None, None);
    };
    match bae_identify::unattended_pick(
        &findings.matches,
        &findings.pressings,
        findings.medium_conflict,
        *track_count,
    ) {
        Ok(pick) => (Some(pick.records[0].release_id.as_str()), None),
        Err(declined) => (None, Some(declined_column(&declined))),
    }
}

/// `declined` as the verdict row's `declined` column stores it.
fn declined_column(declined: &Declined) -> &'static str {
    match declined {
        Declined::NothingFound => "nothing_found",
        Declined::Several => "several",
        Declined::UnreadDocument => "unread_document",
        Declined::FolderCheck(FolderCheck::SourceTracksUnknown) => "source_tracks_unknown",
        Declined::FolderCheck(FolderCheck::MediumDisagrees { .. }) => "medium_disagrees",
    }
}

/// Why a found verdict picks none of its releases, from its row's `declined`
/// column and the medium conflict the row stores beside it.
pub(super) fn declined_of(
    declined: &str,
    medium_conflict: Option<MediumConflict>,
) -> Result<Declined, DbError> {
    Ok(match declined {
        "nothing_found" => Declined::NothingFound,
        "several" => Declined::Several,
        "unread_document" => Declined::UnreadDocument,
        "source_tracks_unknown" => Declined::FolderCheck(FolderCheck::SourceTracksUnknown),
        "medium_disagrees" => {
            let folder = medium_conflict.ok_or_else(|| {
                DbError::unreadable(
                    "the medium conflict of a verdict declined for it",
                    None::<String>,
                )
            })?;
            Declined::FolderCheck(FolderCheck::MediumDisagrees { folder })
        }
        other => return Err(DbError::unreadable("import_candidate_verdict.declined", other)),
    })
}

/// The releases of one outcome, written under the row that found them: the
/// matches first, then the ones agreement narrowed out, then the ones a cell
/// of its ledger lists that neither does, each once, in the order the ledger
/// lists them — all one position sequence, each marked as what it is. A
/// found verdict, a failed one and a run in flight write theirs alike; the
/// other kinds hold no findings, and a ledger of theirs lists nothing.
/// Answers the releases written, in position order.
fn store_matches<'a>(
    sql: &WriteContext<'_>,
    verdict: VerdictId,
    outcome: Outcome<'a>,
    layout: &VerdictLayout,
) -> Result<Vec<&'a MetadataResult>, DbError> {
    let (matches, pressings, narrowed_out, named_notes): (
        &[MetadataResult],
        &[u32],
        _,
        &[NamedNote],
    ) = match outcome.findings() {
        Some(findings) => (
            &findings.matches,
            &findings.pressings,
            Some(&findings.narrowed_out),
            &findings.named_notes,
        ),
        None => (&[], &[], None, &[]),
    };
    let (narrowed_matches, narrowed_pressings): (&[MetadataResult], &[u32]) = match narrowed_out {
        Some(narrowed_out) => (&narrowed_out.matches, &narrowed_out.pressings),
        None => (&[], &[]),
    };
    let named_note = |result: &MetadataResult| {
        named_notes
            .iter()
            .find(|named| {
                named.release.catalog() == result.source && named.release.key() == result.release_id
            })
            .map(|named| named.note.as_str())
    };
    if let Some(stray) = named_notes.iter().find(|named| {
        !matches.iter().any(|result| {
            named.release.catalog() == result.source && named.release.key() == result.release_id
        })
    }) {
        panic!(
            "{verdict} names a note of {} {}, which it does not offer",
            stray.release.catalog().as_str(),
            stray.release.key()
        );
    }
    // A verdict carries one pressing entry for each release it lists.
    let rowed = |what: &str, results: &[MetadataResult], rows: &[u32]| {
        assert!(
            results.len() == rows.len(),
            "{verdict} carries {} {what} and {} pressing entries; they are \
             index-aligned",
            results.len(),
            rows.len()
        );
    };
    rowed("matches", matches, pressings);
    rowed("narrowed-out releases", narrowed_matches, narrowed_pressings);
    let mut written: Vec<(&MetadataResult, Written<'_>)> = matches
        .iter()
        .enumerate()
        .map(|(index, result)| (result, Written::Offered(layout.placed(index), named_note(result))))
        .chain(narrowed_matches.iter().enumerate().map(|(index, result)| {
            (result, Written::NarrowedOut(layout.placed(matches.len() + index)))
        }))
        .collect();
    for listed in outcome
        .ledger()
        .into_iter()
        .flat_map(IdentifyRunView::lookups)
        .flat_map(|lookup| lookup.releases())
    {
        let held = written.iter().any(|(result, _)| {
            result.source == listed.source && result.release_id == listed.release_id
        });
        if !held {
            written.push((listed, Written::Unlisted));
        }
    }
    for (position, (result, listing)) in written.iter().enumerate() {
        store_match(sql, MatchOwner::Verdict(verdict), position, result, *listing)?;
    }
    Ok(written.into_iter().map(|(result, _)| result).collect())
}

/// The columns of one stored verdict row.
pub(super) struct VerdictRow {
    pub(super) content_hash: String,
    pub(super) kind: String,
    pub(super) track_count: Option<i64>,
    /// The verdict's failures, a JSON array that [`verdict_failures_sql`]
    /// builds.
    pub(super) failures: String,
    pub(super) error_detail: Option<String>,
    pub(super) ledger: StoredLedger,
    pub(super) medium_conflict: Option<MediumConflict>,
    pub(super) kept_own_draft: bool,
}

/// The verdict a pane's read selects, as
/// [`super::state_fragments::CurrentState`] names it; none for a candidate
/// with no verdict.
pub(super) fn verdict_row_of_state(
    state: &super::state_fragments::CurrentState,
) -> Result<Option<VerdictRow>, DbError> {
    let Some(content_hash) = state.verdict_row.clone() else {
        return Ok(None);
    };
    Ok(Some(VerdictRow {
        content_hash,
        kind: super::required(state.verdict_kind.clone(), "verdict_kind")?,
        track_count: state.verdict_track_count,
        failures: state.verdict_failures.clone(),
        error_detail: state.verdict_error_detail.clone(),
        ledger: StoredLedger::of(state),
        medium_conflict: medium_conflict_of(state.verdict_medium_conflict.clone())?,
        kept_own_draft: super::required(state.verdict_kept_own_draft, "verdict_kept_own_draft")?,
    }))
}

/// Rebuild what identification concluded from its row, the matches it found
/// and the ledger it recorded.
pub(super) fn identification_of(
    row: VerdictRow,
    found: StoredMatches,
) -> Result<DbCandidateIdentifyResult, DbError> {
    let owner = row.content_hash.clone();
    match outcome_of(row, found)? {
        (RunOutcome::Answered(verdict), kept_own_draft) => {
            Ok(DbCandidateIdentifyResult { verdict, kept_own_draft })
        }
        // A run publishes only what it reached to the candidate it was of.
        (RunOutcome::Running { .. }, _) => Err(DbError::unreadable(
            format!("import_candidate_verdict.kind of candidate {owner}"),
            "running",
        )),
    }
}

/// Rebuild how a verdict row's owner stands — a run in flight, or the
/// verdict a run reached — from its row, the matches and the ledger; and
/// whether the person kept their own draft over it.
pub(super) fn outcome_of<C: StoredCells>(
    row: VerdictRow,
    found: StoredMatches,
) -> Result<(RunOutcome<C>, bool), DbError> {
    let VerdictRow {
        content_hash,
        kind,
        track_count,
        failures,
        error_detail,
        ledger,
        medium_conflict,
        kept_own_draft,
    } = row;
    let failures = failures_of(&failures)?;
    // Only a failed verdict holds failures, and it holds at least one.
    if (kind == "failed") == failures.is_empty() {
        return Err(DbError::unreadable(
            format!("the failures of verdict {kind} for {content_hash}"),
            &failures,
        ));
    }
    if let Some(stray) = ledger.stray_unlisted {
        return Err(DbError::unreadable(
            format!(
                "the position of an unlisted match of {content_hash} that no lookup in its \
                 ledger found"
            ),
            stray,
        ));
    }
    let ledger = ledger.ledger::<C>(&content_hash)?;
    let count_of = || {
        track_count
            .ok_or_else(|| {
                DbError::unreadable(
                    format!("import_candidate_verdict.track_count of {kind} {content_hash}"),
                    None::<i64>,
                )
            })
            .and_then(|count| {
                to_u32(count, &format!("the tracks verdict {kind} for {content_hash} counts"))
            })
    };
    // Only the verdicts that hold findings may list releases; a listed row
    // under any other kind is one no writer here produces.
    let findings_of = |found: StoredMatches| {
        let mut findings = Findings { medium_conflict, ..Findings::default() };
        for row in found.rows {
            match row.listing {
                Listing::Offered(listed) => {
                    if let Some(note) = listed.named_note {
                        findings
                            .named_notes
                            .push(NamedNote { release: row.result.release(), note });
                    }
                    findings.matches.push(row.result);
                    findings.pressings.push(listed.pressing);
                }
                Listing::NarrowedOut(listed) => {
                    findings.narrowed_out.matches.push(row.result);
                    findings.narrowed_out.pressings.push(listed.pressing);
                }
                Listing::Unlisted | Listing::Returned => {}
            }
        }
        findings
    };
    #[expect(
        clippy::read_aggregate,
        clippy::read_filter,
        reason = "refuses a stored verdict that lists matches its kind lists none of: checks what the statement returned for damage, and no screen shows it"
    )]
    let no_findings = |found: &StoredMatches| {
        #[expect(
            clippy::read_pick,
            reason = "refuses a stored verdict that lists matches its kind lists none of: checks what the statement returned for damage, and no screen shows it"
        )]
        if found.rows.iter().all(|row| matches!(row.listing, Listing::Unlisted)) {
            return Ok(());
        }
        Err(DbError::unreadable(
            format!("the listed matches of verdict {kind} for {content_hash}"),
            found.rows.iter().filter(|row| !matches!(row.listing, Listing::Unlisted)).count(),
        ))
    };
    let verdict = match kind.as_str() {
        "running" => {
            let ledger = ledger.ok_or_else(|| {
                DbError::unreadable(format!("the ledger of run {content_hash}"), None::<String>)
            })?;
            return Ok((
                RunOutcome::Running {
                    ledger,
                    findings: findings_of(found),
                    track_count: count_of()?,
                },
                kept_own_draft,
            ));
        }
        "found" => TerminalVerdict::Found {
            findings: findings_of(found),
            track_count: count_of()?,
            ledger,
        },
        "not_found" => {
            no_findings(&found)?;
            TerminalVerdict::NotFoundAnywhere { ledger }
        }
        "manual_only" => {
            no_findings(&found)?;
            TerminalVerdict::ManualOnly { track_count: count_of()?, ledger }
        }
        "failed" => TerminalVerdict::Failed {
            failures,
            findings: findings_of(found),
            track_count: count_of()?,
            ledger,
        },
        "error" => {
            no_findings(&found)?;
            let detail = error_detail.ok_or_else(|| {
                DbError::unreadable(
                    format!("import_candidate_verdict.error_detail of error {content_hash}"),
                    None::<String>,
                )
            })?;
            TerminalVerdict::Error { failure: InternalFailure { detail } }
        }
        other => return Err(DbError::unreadable("import_candidate_verdict.kind", other)),
    };
    Ok((RunOutcome::Answered(verdict), kept_own_draft))
}

/// The check against the folder that a found verdict declined for, from the
/// `declined` column a decision read returns and the medium conflict the
/// verdict stores beside it; `None` for no check.
pub fn folder_check_of(
    check: Option<&str>,
    medium_conflict: Option<String>,
) -> Result<Option<FolderCheck>, DbError> {
    let Some(check) = check else {
        return Ok(None);
    };
    Ok(declined_of(check, medium_conflict_of(medium_conflict)?)?.folder_check())
}

/// The stored medium conflict of a verdict row.
pub(super) fn medium_conflict_of(
    kind: Option<String>,
) -> Result<Option<bae_identify::MediumConflict>, DbError> {
    let Some(kind) = kind else {
        return Ok(None);
    };
    Ok(Some(match kind.as_str() {
        "cd_rip" => bae_identify::MediumConflict::CdRip,
        "not_cd_audio" => bae_identify::MediumConflict::NotCdAudio,
        other => {
            return Err(DbError::unreadable("import_candidate_verdict.medium_conflict", other))
        }
    }))
}

impl ImportTables {
    /// Which of `files` a verdict is stored for, as their file decisions
    /// stand at the revision named, read as one statement.
    pub async fn answered_files(
        &self,
        files: &[bae_import_base::CandidateFiles],
    ) -> Result<std::collections::HashSet<bae_import_base::CandidateFiles>, DbError> {
        let asked = files
            .iter()
            .map(|files| {
                Ok(serde_json::json!({
                    "content_hash": files.content_hash,
                    "edit_revision": to_i64(files.file_edit_revision, "a file edit revision")?,
                }))
            })
            .collect::<Result<Vec<_>, DbError>>()?;
        let request = AnsweredOfParams {
            files: serde_json::to_string(&asked)
                .map_err(|error| DbError::encode("the files to look for verdicts of", error))?,
        };
        self.store
            .read_rows(request)
            .await?
            .into_iter()
            .map(|row| {
                Ok(bae_import_base::CandidateFiles {
                    file_edit_revision: to_u64(
                        row.answered.answered_revision,
                        "import_candidate_state.edit_revision",
                    )?,
                    content_hash: row.answered.answered_hash,
                })
            })
            .collect()
    }

    /// Whether showing identification's results for the candidate at `key`
    /// owes a run: none while a verdict is stored for its files as they
    /// stand, read with the candidate's entry as one statement. Refused for a
    /// candidate the import list doesn't show, and for one whose files this
    /// device imported.
    pub async fn automatic_run_owed(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<bool, bae_import_base::ImportError> {
        let request = CandidateAnswerParams { key: key.clone() };
        let row = self.store.read(move |sql| bae_store::statement_optional(&sql, &request)).await?;
        let (entry, answered) = row.map(|row| (row.entry, row.answered)).unzip();
        let entry = crate::release_groupings::listed_entry_of(key, entry)?;
        if let Some(release_id) = entry.imported {
            return Err(bae_import_base::ImportError::FilesAlreadyImported { release_id });
        }
        Ok(answered.flatten().is_none())
    }
}

// The files among `files` that a verdict is stored for: the candidate state
// holds them at the file decision revision named, with a verdict.
coven::fragment!(
    AnsweredFiles with files(content_hash TEXT, edit_revision INTEGER) {},
    r#"
    SELECT state.content_hash AS answered_hash, state.edit_revision AS answered_revision
    FROM files
    JOIN import_candidate_state AS state ON state.content_hash = files.content_hash
        AND state.edit_revision = files.edit_revision
    JOIN import_candidate_verdict AS verdict ON verdict.content_hash = state.content_hash
"#
);

coven::read!(
    AnsweredOf(files: String),
    r#"
    SELECT answered.*
    FROM @crate::import_state::verdict_rows::AnsweredFiles(files: (
        SELECT asked.value ->> 'content_hash' AS content_hash,
               asked.value ->> 'edit_revision' AS edit_revision
        FROM json_each(:files) AS asked)) AS answered
"#
);

// A candidate's entry, with whether a verdict is stored for its files as the
// scan holds them.
coven::read!(
    CandidateAnswer(key: bae_import_base::CandidateKey),
    r#"
    SELECT entry.*, answered.*
    FROM @crate::release_groupings::fragments::EnteredCandidate(key: :key) AS entry
    LEFT JOIN @crate::import_state::verdict_rows::AnsweredFiles(files: (
        SELECT scanned.content_hash AS content_hash,
               scanned.file_edit_revision AS edit_revision
        FROM @crate::folder_scans::row_fragments::ScanContent AS scanned WHERE scanned.candidate_key = :key))
        AS answered ON 1
"#
);

/// What a caller supplies to record one candidate's identify verdict via
/// [`crate::ImportTables::store_verdict`]. Every outcome,
/// failed included, becomes one `import_candidate_verdict` row. Their timestamp
/// is stamped by the write path from the injected clock, the same convention as
/// `created_at` in bae-records' row writers: a timestamp that
/// records "when this write happened" is the DB layer's to assign, not data a
/// caller hands in.
///
/// It carries no file decisions: those are the user's half of the row and the
/// verdict write leaves them alone.
#[derive(Debug, Clone)]
pub struct NewImportCandidateVerdict {
    /// The files the verdict answers: the row it addresses, and the
    /// file-decision revision it was derived from.
    pub content_hash: String,
    pub file_edit_revision: u64,
    /// Where the candidate was last seen on disk. Not identity — the hash is —
    /// so a moved folder keeps reading the same row under its unchanged hash.
    pub candidate_key: bae_import_base::CandidateKey,
    pub verdict: bae_identify::TerminalVerdict,
    /// The settled signals the run reached this verdict on: the disc ID, the
    /// barcodes, the classified text, and what every audio unit plays for.
    /// Stored beside the verdict so the pane and the queue read them back
    /// instead of extracting them again.
    pub signals: bae_identify::signals::SettledSignals,
    /// The release this verdict picked unattended and the draft read from
    /// it, or `None` where it picked none. Only a run that settled on one
    /// release picks one, and the pick replaces whatever link and draft
    /// stand.
    pub pick: Option<VerdictPick>,
    /// The catalog releases the run read, and the pick's as its settle read
    /// them: each one the verdict's rows or the pick name is stored in the
    /// verdict's write.
    pub releases: Vec<bae_catalogs::source_release::SourceRelease>,
    /// What of the folder's pictures the verdict was reached on.
    pub pictures: AnswerPictures,
}

/// What of the folder's pictures a run reached its verdict on.
#[derive(Debug, Clone, PartialEq)]
pub enum AnswerPictures {
    /// The folder has pictures whose clues the run did not have: the verdict is
    /// to be checked against them, by a check that starts from what the run
    /// asked and got.
    Unread(Box<bae_identify::RunLookups>),
    /// The verdict's clues include what the pictures say, or the folder has
    /// none that bae reads.
    Read,
    /// The verdict is the check `check_id` of an earlier one, over clues that
    /// include what the pictures say. It lands only while that check is owed.
    Check { check_id: String },
}

/// The release an identification run picked unattended, and the draft it
/// read from it.
#[derive(Debug, Clone)]
pub struct VerdictPick {
    pub link: bae_identify::PressingLink,
    /// The draft, with no cover of its own: the candidate keeps the one it
    /// has until one of `covers` is fetched.
    pub metadata: bae_import_base::CandidateMetadataDraft,
    /// The covers the pick's releases offer, in the order to try them, which
    /// are fetched after the verdict's write.
    pub covers: Vec<bae_catalogs::remote_image::ArchiveCover>,
}

/// What identification concluded about one candidate. Present as a whole or
/// absent as a whole: it is one verdict row with the match rows hanging off
/// it, written or cleared in one transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct DbCandidateIdentifyResult {
    pub verdict: bae_identify::TerminalVerdict,
    /// The person kept their own draft over what the verdict offered: none
    /// of its releases is the folder's, or it found none. A decision about
    /// this verdict, so the next one starts without it.
    pub kept_own_draft: bool,
}

#[cfg(test)]
#[path = "verdict_rows_tests.rs"]
pub mod tests;
