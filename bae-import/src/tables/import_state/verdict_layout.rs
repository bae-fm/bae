//! How bae places a verdict's or a run's releases into rows and cards, and
//! checks them against the folder's own text. The write that changes the
//! releases, the text or the discounted catalog numbers works out the layout
//! and stores it with the rows: each release's card and place among its row's
//! records, which of its fields the text agrees with, and the text of each
//! card and row. A read selects what that write stored and never checks or
//! groups the rows again.

use super::layout::{store_list_text, ListLayout, ListOwner, OwnersList, Place};
use super::match_record::match_rows_of;
use super::match_rows::{ordinal_column, MatchOwner, Placed, StoredMatches};
use super::verdict_rows::{outcome_of, verdict_row_of_state, Outcome, Owner, VerdictId};
use super::*;
use bae_catalogs::search::MetadataResult;
use bae_identify::signals::{SourcedValue, TextLine};
use bae_identify::{
    Agreements, CandidateText, CatalogStepView, Findings, IdentifyRunView, JudgedFindings,
};
use bae_store::WriteStatements as _;

/// A verdict's releases as the rules laid them out, aligned with
/// [`Findings::releases`]: the offered releases, then the ones set aside.
pub(super) struct VerdictLayout {
    places: Vec<Place>,
    agreements: Vec<Agreements>,
    text: ListLayout,
}

impl VerdictLayout {
    /// What a verdict that found nothing lays out.
    pub(super) fn empty() -> Self {
        Self {
            places: Vec::new(),
            agreements: Vec::new(),
            text: ListLayout { places: Vec::new(), cards: Vec::new(), rows: Vec::new() },
        }
    }

    /// The layout of `findings` judged against `text`; `ledger` is the run's,
    /// whose disc-ID lookups say which releases agree on a disc ID.
    pub(super) fn of(
        findings: &Findings,
        ledger: Option<&IdentifyRunView>,
        text: &CandidateText,
        track_count: u32,
    ) -> Self {
        let judged = JudgedFindings::of(findings, ledger, text, track_count);
        let list: Vec<MetadataResult> = findings.releases().cloned().collect();
        let rows: Vec<u32> =
            findings.pressings.iter().chain(&findings.narrowed_out.pressings).copied().collect();
        // Each list numbers its rows on its own, as the run numbered them.
        let layout = ListLayout::of_verdict(&list, &judged.groups, &rows, findings.matches.len());
        Self { places: layout.places.clone(), agreements: judged.agreements, text: layout }
    }

    /// Where the release at `index` of [`Findings::releases`] stands, and
    /// what the text agrees with about it.
    pub(super) fn placed(&self, index: usize) -> Placed {
        Placed { place: self.places[index], agreements: self.agreements[index] }
    }

    /// Store the text of each card and row as `verdict`'s own list.
    pub(super) fn store_text(
        &self,
        sql: &WriteContext<'_>,
        verdict: VerdictId,
    ) -> Result<(), DbError> {
        store_list_text(
            sql,
            ListOwner { owner: MatchOwner::Verdict(verdict), list: OwnersList::OwnList },
            &self.text,
        )
    }
}

// The text lines of the signals the candidate `content_hash` stored, in order.
coven::read!(
    writer CandidateTextLines(content_hash: String),
    r#"
    SELECT line.text, line.origin
    FROM import_candidate_signals AS signals
    JOIN import_candidate_text_line AS line ON line.signals_id = signals.signals_id
    WHERE signals.content_hash = :content_hash
    ORDER BY line.position
"#
);

// The barcodes of the signals the candidate `content_hash` stored, in order.
coven::read!(
    writer CandidateBarcodes(content_hash: String),
    r#"
    SELECT listed.value, listed.origin_path
    FROM import_candidate_signals AS signals
    JOIN import_candidate_signal_value AS listed ON listed.signals_id = signals.signals_id
    WHERE signals.content_hash = :content_hash AND listed.list = 'barcode'
    ORDER BY listed.position
"#
);

// The text lines of the signals the run `run` stored, in order.
coven::read!(
    writer RunTextLines(run: i64),
    r#"
    SELECT line.text, line.origin
    FROM import_candidate_signals AS signals
    JOIN import_candidate_text_line AS line ON line.signals_id = signals.signals_id
    WHERE signals.identify_run = :run
    ORDER BY line.position
"#
);

// The barcodes of the signals the run `run` stored, in order.
coven::read!(
    writer RunBarcodes(run: i64),
    r#"
    SELECT listed.value, listed.origin_path
    FROM import_candidate_signals AS signals
    JOIN import_candidate_signal_value AS listed ON listed.signals_id = signals.signals_id
    WHERE signals.identify_run = :run AND listed.list = 'barcode'
    ORDER BY listed.position
"#
);

// The catalog numbers the candidate `content_hash`'s lookup choices
// discounted.
coven::read!(
    writer DiscountedCatalogs(content_hash: String),
    r#"
    SELECT discounted.value
    FROM import_candidate_discounted_catalog AS discounted
    WHERE discounted.content_hash = :content_hash
"#
);

/// The text the layout checks and orders `owner`'s rows against: its stored
/// signals' lines and barcodes, without the discounted catalog numbers. A
/// candidate's discounted numbers come from its lookup choices; a run's are
/// the rows its `ledger` excludes.
pub(super) fn verdict_text_on(
    sql: &WriteContext<'_>,
    owner: Owner<'_>,
    ledger: Option<&IdentifyRunView>,
) -> Result<CandidateText, DbError> {
    let (lines, barcodes): (Vec<(String, String)>, Vec<SourcedValue>) = match owner {
        Owner::Candidate(content_hash) => (
            bae_store::statement_rows(
                sql,
                &CandidateTextLinesParams { content_hash: content_hash.to_owned() },
            )?
            .into_iter()
            .map(|line| (line.text, line.origin))
            .collect(),
            bae_store::statement_rows(
                sql,
                &CandidateBarcodesParams { content_hash: content_hash.to_owned() },
            )?
            .into_iter()
            .map(|listed| SourcedValue { value: listed.value, origin_path: listed.origin_path })
            .collect(),
        ),
        Owner::Run(run) => (
            bae_store::statement_rows(sql, &RunTextLinesParams { run })?
                .into_iter()
                .map(|line| (line.text, line.origin))
                .collect(),
            bae_store::statement_rows(sql, &RunBarcodesParams { run })?
                .into_iter()
                .map(|listed| SourcedValue { value: listed.value, origin_path: listed.origin_path })
                .collect(),
        ),
    };
    let pool: Vec<TextLine> = lines
        .into_iter()
        .map(|(text, origin)| {
            Ok(TextLine {
                origin: origin.parse().map_err(|_unknown| {
                    DbError::unreadable("a stored text line's origin", &origin)
                })?,
                text,
            })
        })
        .collect::<Result<_, DbError>>()?;
    let struck_out: Vec<String> = match owner {
        Owner::Candidate(content_hash) => bae_store::statement_rows(
            sql,
            &DiscountedCatalogsParams { content_hash: content_hash.to_owned() },
        )?
        .into_iter()
        .map(|discounted| discounted.value)
        .collect(),
        Owner::Run(_) => match ledger.map(|ledger| &ledger.catalog) {
            Some(CatalogStepView::Numbers { rows, .. }) => {
                rows.iter().filter(|row| row.excluded).map(|row| row.value.clone()).collect()
            }
            Some(CatalogStepView::NoneFound) | None => Vec::new(),
        },
    };
    Ok(CandidateText::of(&pool, &struck_out, &barcodes))
}

coven::read!(
    writer VerdictOf(content_hash: Option<String>, run: Option<i64>)
        { verdict_id: crate::tables::import_state::verdict_rows::VerdictId },
    r#"
    SELECT verdict.verdict_id AS verdict_id, state.*
    FROM import_candidate_verdict AS verdict
    JOIN @crate::tables::import_state::state_fragments::CurrentState(
        owner: (SELECT :content_hash AS content_hash, :run AS identify_run),
        cell_cards_of: (SELECT :content_hash AS content_hash, :run AS identify_run)) AS state
        ON state.owner_row = COALESCE(verdict.content_hash, 'run ' || verdict.identify_run)
    WHERE verdict.content_hash IS :content_hash AND verdict.identify_run IS :run
"#
);

coven::write!(
    PlaceVerdictMatch(
        card: u32,
        record_order: u32,
        section: u32,
        row_order: u32,
        agrees_disc_id: bool,
        agrees_barcode: bool,
        agrees_catalog: bool,
        agrees_label: bool,
        agrees_year: bool,
        agrees_country: bool,
        agrees_title: bool,
        agrees_person: bool,
        verdict: super::verdict_rows::VerdictId,
        position: i64,
    ),
    r#"
    UPDATE import_candidate_match SET
        card = :card, record_order = :record_order, section = :section, row_order = :row_order,
        agrees_disc_id = :agrees_disc_id, agrees_barcode = :agrees_barcode, agrees_catalog =
        :agrees_catalog, agrees_label = :agrees_label, agrees_year = :agrees_year,
        agrees_country = :agrees_country, agrees_title = :agrees_title, agrees_person =
        :agrees_person
    WHERE verdict_id = :verdict AND position = :position
"#
);

/// Lay out `owner`'s stored releases again, at the end of a write that
/// changes their signals' text or the discounted catalog numbers.
/// An owner with no verdict, or one that found nothing, holds no layout.
pub(super) fn lay_out_matches_on(sql: &WriteContext<'_>, owner: Owner<'_>) -> Result<(), DbError> {
    let request = VerdictOfParams { content_hash: owner.content_hash(), run: owner.run() };
    let Some(stored) = statement_optional(sql, &request)? else {
        return Ok(());
    };
    let verdict = stored.verdict_id;
    let row = verdict_row_of_state(&stored.state)?.ok_or_else(|| {
        DbError::unreadable(format!("the verdict row of {owner}"), None::<String>)
    })?;
    let found: StoredMatches = match_rows_of(&owner.to_string(), &stored.state.candidate_matches)?;
    let (outcome, _) = outcome_of(row, found)?;
    let outcome = Outcome::of(&outcome);
    let (Some(findings), Some(track_count)) = (outcome.findings(), outcome.track_count()) else {
        return Ok(());
    };
    let text = verdict_text_on(sql, owner, outcome.ledger())?;
    let layout = VerdictLayout::of(findings, outcome.ledger(), &text, track_count);
    for index in 0..findings.releases().count() {
        let placed = layout.placed(index);
        let agrees = placed.agreements;
        sql.run(&PlaceVerdictMatchParams {
            card: placed.place.card,
            record_order: placed.place.record_order,
            section: placed.place.section,
            row_order: placed.place.row_order,
            agrees_disc_id: agrees.disc_id,
            agrees_barcode: agrees.barcode,
            agrees_catalog: agrees.catalog,
            agrees_label: agrees.label,
            agrees_year: agrees.year,
            agrees_country: agrees.country,
            agrees_title: agrees.title,
            agrees_person: agrees.artist,
            verdict,
            position: ordinal_column(index)?,
        })?;
    }
    layout.store_text(sql, verdict)
}

#[cfg(test)]
#[path = "verdict_layout_tests.rs"]
mod tests;
