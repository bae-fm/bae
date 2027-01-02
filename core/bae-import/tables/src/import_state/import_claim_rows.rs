//! The import that owns a candidate, in the import columns of its standing
//! (`import_candidate_standing`), which are the only place that says which
//! imports wait and run.
//!
//! The write that asks for an import claims the candidate for it, queued. The
//! worker writes each step of the import before it takes it, and the import's
//! end in the write that ends it. A cancel ends the import in the row itself,
//! unless the row says that the import is writing its release. The worker
//! writes that step before it writes the release, so of a cancel and the
//! release's write one alone wins, and an import that no longer owns its
//! candidate finds so at its next step.

use super::standing_rows::{change_identification_on, load_standing_on, write_on};
use super::*;
#[cfg(any(test, feature = "test-utils"))]
use bae_import_base::candidate_standing::IdentificationMove;
use bae_import_base::candidate_standing::{IdentificationChange, StoredImport};
use bae_import_base::{ImportPhase, ImportStep, PrepareStep};

/// Claim `candidate_key` for `import_id`, queued. `false`, changing nothing,
/// when an import already owns it: one import of a candidate at a time.
fn claim_import_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    import_id: &str,
) -> Result<bool, DbError> {
    let mut standing = load_standing_on(sql, candidate_key)?;
    if standing.import.is_some() {
        return Ok(false);
    }
    standing.import = Some(StoredImport {
        import_id: import_id.to_string(),
        step: ImportStep::Preparing(PrepareStep::Queued),
    });
    write_on(sql, candidate_key, &standing)?;
    super::pick_cover_rows::delete_pick_cover_to_fetch_of_candidate(sql, candidate_key)?;
    Ok(true)
}

/// The step the import `import_id` that owns `candidate_key` is at now, or
/// its end with `None`, inside the caller's write; whether it moved. Only the
/// import holding a claim moves or ends it, so it moves nothing when that
/// import does not own the candidate.
pub(super) fn move_import_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
    import_id: &str,
    next: Option<ImportStep>,
) -> Result<bool, DbError> {
    let mut standing = load_standing_on(sql, candidate_key)?;
    if standing.import.as_ref().is_none_or(|import| import.import_id != import_id) {
        return Ok(false);
    }
    standing.import = next.map(|step| StoredImport { import_id: import_id.to_string(), step });
    write_on(sql, candidate_key, &standing)?;
    Ok(true)
}

/// What a cancel of a candidate's import did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportCancel {
    /// No import owns the candidate.
    NotImporting,
    /// The import `import_id` owned it, and does no more.
    Cancelled { import_id: String },
    /// Its import is writing its release, and goes on.
    Writing,
}

/// End the import that owns `candidate_key`, inside the caller's write, unless
/// it is writing its release.
fn cancel_import_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
) -> Result<ImportCancel, DbError> {
    let Some(StoredImport { import_id, step }) = load_standing_on(sql, candidate_key)?.import
    else {
        return Ok(ImportCancel::NotImporting);
    };
    match step {
        ImportStep::Running(ImportPhase::Finalizing) => Ok(ImportCancel::Writing),
        ImportStep::Preparing(PrepareStep::Queued | PrepareStep::ValidatingSourceFiles)
        | ImportStep::Running(ImportPhase::ReadingFiles | ImportPhase::MeasuringLoudness) => {
            move_import_on(sql, candidate_key, &import_id, None)?;
            Ok(ImportCancel::Cancelled { import_id })
        }
    }
}

// The candidates that an import owns.
coven::read!(
    ImportingCandidates { candidate_key: CandidateKey },
    r#"
    SELECT standing.candidate_key
    FROM import_candidate_standing AS standing
    WHERE standing.import_step IS NOT NULL
"#
);

/// What a test's claim of a candidate for an import did.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug, Clone, PartialEq)]
pub enum ImportClaim {
    /// The import owns the candidate, and the identification change the
    /// claim made with it, when it was asked to make one, did this.
    Claimed { identification: Option<IdentificationMove> },
    /// Another import owns it; nothing changed.
    Refused,
}

impl ImportTables {
    /// Claim `candidate_key` for `import_id` whatever the scan holds at it,
    /// for a test, and, when the claim lands, make `identification` to the
    /// candidate's identification in the same write.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn claim_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        import_id: &str,
        identification: Option<IdentificationChange>,
    ) -> Result<ImportClaim, DbError> {
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        self.store
            .call(move |sql| {
                if !claim_import_on(sql, &candidate_key, &import_id)? {
                    return Ok(ImportClaim::Refused);
                }
                let identification = identification
                    .map(|change| change_identification_on(sql, &candidate_key, &change))
                    .transpose()?
                    .map(|moves| moves.own);
                Ok(ImportClaim::Claimed { identification })
            })
            .await
    }

    /// Claim the scanned candidate at `candidate_key`, prepared from the
    /// files `files` names, for `import_id`, ending its identification in
    /// the same write. The write reads the candidate's entry and standing
    /// itself, and is refused unless the scan lists it with those files and
    /// it may still be edited — and, with `refuse_identifying`, while it is
    /// being identified.
    pub async fn claim_scanned_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        files: &bae_import_base::CandidateFiles,
        import_id: &str,
        refuse_identifying: bool,
    ) -> Result<(), bae_import_base::ImportError> {
        let candidate_key = candidate_key.clone();
        let files = files.clone();
        let import_id = import_id.to_string();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let entry = crate::release_groupings::require_editable_files_on(
                    sql,
                    &candidate_key,
                    &files.content_hash,
                    files.file_edit_revision,
                )?;
                if refuse_identifying && entry.runtime.identifying() {
                    return Err(bae_import_base::ImportError::CandidateBeingIdentified);
                }
                // The standing the gate just read, in this write, holds no
                // import.
                assert!(
                    claim_import_on(sql, &candidate_key, &import_id)?,
                    "the unclaimed candidate {candidate_key} refused a claim"
                );
                change_identification_on(sql, &candidate_key, &IdentificationChange::Ended)?;
                Ok(())
            })
            .await
    }

    /// The step the import `import_id` that owns `candidate_key` is at now.
    /// Refused when that import does not own it, as one that a person
    /// cancelled does not.
    pub async fn move_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        import_id: &str,
        next: ImportStep,
    ) -> Result<(), bae_import_base::ImportError> {
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        let moved = {
            let (candidate_key, import_id) = (candidate_key.clone(), import_id.clone());
            self.store
                .call(move |sql| move_import_on(sql, &candidate_key, &import_id, Some(next)))
                .await?
        };
        match moved {
            true => Ok(()),
            false => Err(CandidateStateRefusal::NotOwner { import_id, candidate_key }.into()),
        }
    }

    /// The import `import_id` of `candidate_key` is over, with nothing else
    /// to store; `false` when it does not own the candidate, so its end is
    /// stored already.
    pub async fn end_candidate_import(
        &self,
        candidate_key: &CandidateKey,
        import_id: &str,
    ) -> Result<bool, DbError> {
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        self.store.call(move |sql| move_import_on(sql, &candidate_key, &import_id, None)).await
    }

    /// Cancel the import that owns `candidate_key`, unless it is writing its
    /// release.
    pub async fn cancel_candidate_import(
        &self,
        candidate_key: &CandidateKey,
    ) -> Result<ImportCancel, DbError> {
        let candidate_key = candidate_key.clone();
        self.store.call(move |sql| cancel_import_on(sql, &candidate_key)).await
    }

    /// Cancel each import that is not writing its release, in one write, and
    /// return their candidates and ids.
    pub async fn cancel_every_import(&self) -> Result<Vec<(CandidateKey, String)>, DbError> {
        self.store
            .call(move |sql| {
                let mut cancelled = Vec::new();
                for row in bae_store::statement_rows(sql, &ImportingCandidatesParams {})? {
                    let key = row.candidate_key;
                    if let ImportCancel::Cancelled { import_id } = cancel_import_on(sql, &key)? {
                        cancelled.push((key, import_id));
                    }
                }
                Ok(cancelled)
            })
            .await
    }
}

#[cfg(test)]
#[path = "import_claim_rows_tests.rs"]
mod tests;
