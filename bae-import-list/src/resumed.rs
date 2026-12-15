//! What a candidate's stored verdict resumes it as and the file evidence its
//! folder holds, which tests read beside the pane's reads.

use super::*;
use bae_import_tables::import_state;

// The state and file evidence of each candidate of `keys`.
coven::fragment!(
    ResumedRows with keys(candidate_key BLOB) { resumed_key: sql },
    r#"
    SELECT keys.candidate_key AS resumed_key, state.*, evidence.*
    FROM keys
    LEFT JOIN @bae_import_tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    LEFT JOIN @bae_import_tables::import_state::state_fragments::CurrentState(
        owner: (SELECT owner.content_hash, owner.identify_run
            FROM @bae_import_tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner),
        cell_cards_of: (SELECT owner.content_hash, owner.identify_run
            FROM @bae_import_tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner))
        AS state ON state.owner_row = owner.content_hash
    LEFT JOIN @bae_import_tables::import_state::fragments::FileEvidence(keys: (SELECT * FROM keys))
        AS evidence ON evidence.file_evidence_key = keys.candidate_key
"#);

// The candidate at `key` with one row for each pressing row of the cards of
// its stored verdict and of its run in flight.
coven::read!(
    ResumedCandidateOf(key: bae_import_base::CandidateKey),
    r#"
    SELECT resumed.*, owner_cards.*
    FROM @crate::resumed::ResumedRows(
        keys: (SELECT :key AS candidate_key)) AS resumed
    LEFT JOIN @bae_import_tables::import_state::card_fragments::KeyOwnerCards(
        keys: (SELECT :key AS candidate_key)) AS owner_cards
        ON owner_cards.cards_key = resumed.resumed_key
    ORDER BY owner_cards.owner_kind, owner_cards.drawn_place
"#
);

impl ImportList {
    /// What the stored verdict of the candidate at `key` resumes it as
    /// (`Idle` when it holds none) and the file evidence of its folder.
    pub async fn load_resumed_candidate(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<
        (bae_identify::IdentifyStateView, Vec<bae_import_base::FileEvidence>),
        bae_import_base::ImportError,
    > {
        let statement = ResumedCandidateOfParams { key: key.clone() };
        let rows = self.store.read(move |sql| Ok(statement_rows(&sql, &statement)?)).await?;
        let unreadable =
            |what: &str| DbError::unreadable(format!("{what} of {key}"), None::<String>);
        if rows.is_empty() {
            return Err(unreadable("the rows").into());
        }
        let (row, owner_cards) =
            import_state::first_with_cards(rows, |row: &mut ResumedCandidateOfRow| {
                row.owner_cards.take()
            });
        let verdicts = import_state::key_verdicts_of(owner_cards)?;
        let current = row.resumed.state.map(import_state::current_state_of).transpose()?;
        let resumed = import_state::stored_verdict_view(current.as_ref(), verdicts.stored)
            .unwrap_or(bae_identify::IdentifyStateView::Idle);
        let evidence = import_state::file_evidence_of_json(
            row.resumed.evidence.ok_or_else(|| unreadable("the file evidence"))?.file_evidence(),
        )?;
        Ok((resumed, evidence))
    }
}

#[cfg(test)]
#[path = "resumed_tests.rs"]
pub mod tests;
