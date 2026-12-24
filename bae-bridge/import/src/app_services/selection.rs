//! Acting on the import list's selection on [`ImportServices`]. The surface
//! keeps the selected keys, a read of the list it shows
//! ([`ImportServices::import_list_selected`]) gives the selected rows it shows,
//! and the caller hands those rows here, in the order the list shows them.

use super::ImportServices;
use bae_import::triage::CandidateAction;
use bae_import::ImportError;

/// One selected candidate, and the name a report of a bulk action gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedCandidate {
    pub candidate_key: bae_import::CandidateKey,
    pub name: String,
}

/// Every selected row as the tables place it: the candidates, and the folders
/// that failed validation, which the person can select to look into but which
/// offer nothing to do.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SelectedRows {
    pub candidates: Vec<SelectedCandidate>,
    /// The keys of the selected folders that failed validation.
    pub invalid: Vec<bae_import::CandidateKey>,
}

/// One selected candidate a bulk action could not run on, and why.
#[derive(Debug)]
pub struct SelectionActionFailure {
    pub candidate_key: bae_import::CandidateKey,
    pub name: String,
    pub error: ImportError,
}

impl ImportServices {
    /// The folders of every selected candidate, for a surface to show where
    /// they are.
    pub async fn import_selection_source_folders(
        &self,
        selected: &SelectedRows,
    ) -> Result<Vec<std::path::PathBuf>, ImportError> {
        let mut folders = Vec::new();
        for candidate in &selected.candidates {
            folders.extend(
                self.library.import().candidate_source_folders(&candidate.candidate_key).await?,
            );
        }
        Ok(folders)
    }

    /// Read every selected candidate as one release, and answer with its key.
    pub async fn combine_import_selection(
        &self,
        selected: &SelectedRows,
    ) -> Result<bae_import::CandidateKey, ImportError> {
        self.library
            .import()
            .combine_candidates(
                selected
                    .candidates
                    .iter()
                    .map(|candidate| candidate.candidate_key.clone())
                    .collect(),
            )
            .await
    }

    /// Read the one selected candidate as the releases it is made of, and
    /// answer with their keys in path order. The pane that offers it opens for
    /// one selected release, so a selection of anything else is refused.
    pub async fn separate_import_selection(
        &self,
        selected: &SelectedRows,
    ) -> Result<Vec<bae_import::CandidateKey>, ImportError> {
        match (selected.candidates.as_slice(), selected.invalid.as_slice()) {
            ([only], []) => self.library.import().separate_candidate(&only.candidate_key).await,
            _ => Err(ImportError::Internal {
                detail: format!(
                    "separating takes one selected release, not {} rows",
                    selected.candidates.len() + selected.invalid.len()
                ),
            }),
        }
    }

    /// Run `action` on `selected`, the selected candidates that offer it now,
    /// which the caller read from the list for that action, one at a time in
    /// the order the list shows them, telling `progress` how many are done of
    /// how many. The identification and import queues start candidates in the
    /// order this function sends them, so the top rows start first. The
    /// function returns each candidate the action fails on and goes on with
    /// the rest.
    pub async fn run_import_selection_action(
        &self,
        selected: &SelectedRows,
        action: CandidateAction,
        progress: impl Fn(u64, u64),
    ) -> Result<Vec<SelectionActionFailure>, ImportError> {
        let selected = &selected.candidates;
        let keys: Vec<bae_import::CandidateKey> =
            selected.iter().map(|candidate| candidate.candidate_key.clone()).collect();
        let total = keys.len() as u64;
        let name_of = |key: &bae_import::CandidateKey| {
            selected
                .iter()
                .find(|candidate| &candidate.candidate_key == key)
                .map_or_else(|| key.to_string(), |candidate| candidate.name.clone())
        };
        let mut failures = Vec::new();
        progress(0, total);
        // Cancelling a batch of runs is one command, not one per candidate.
        if action == CandidateAction::CancelIdentification {
            self.library.identification().cancel(keys).await?;
            progress(total, total);
            return Ok(failures);
        }
        for (done, key) in keys.iter().enumerate() {
            if let Err(error) = self.run_on_candidate(action, key).await {
                tracing::error!("{action:?} failed for {key}: {error}");
                failures.push(SelectionActionFailure {
                    candidate_key: key.clone(),
                    name: name_of(key),
                    error,
                });
            }
            progress(done as u64 + 1, total);
        }
        Ok(failures)
    }

    /// Run one candidate's part of a bulk action.
    async fn run_on_candidate(
        &self,
        action: CandidateAction,
        key: &bae_import::CandidateKey,
    ) -> Result<(), ImportError> {
        match action {
            CandidateAction::Import => self.library.import().import_selected(key).await.map(|_| ()),
            // Re-asking what failed is identifying again: the run reads the
            // candidate afresh, and the response cache answers what had
            // succeeded.
            CandidateAction::Identify | CandidateAction::RetryIdentification => {
                self.library.identification().rerun_identify(key.clone());
                Ok(())
            }
            CandidateAction::CancelImport => self.library.import().cancel_import(key).await,
            CandidateAction::ResetToFileMetadata => {
                self.library.import().select_candidate_file_tags(key.clone()).await.map(|_| ())
            }
            CandidateAction::ClearMetadata => {
                self.library.import().clear_candidate_metadata(key.clone()).await.map(|_| ())
            }
            // A bulk action reports only what it failed on; the releases a
            // separation returns join the list unselected.
            CandidateAction::Separate => {
                self.library.import().separate_candidate(key).await.map(|_| ())
            }
            CandidateAction::Skip => {
                self.library.import().set_candidate_skipped(key.clone(), true).await
            }
            CandidateAction::Restore => {
                self.library.import().set_candidate_skipped(key.clone(), false).await
            }
            // Cancelling runs, combining and showing folders act on the whole
            // selection at once.
            CandidateAction::CancelIdentification
            | CandidateAction::Combine
            | CandidateAction::RevealFolder => Err(ImportError::Internal {
                detail: format!("{action:?} does not run candidate by candidate"),
            }),
        }
    }
}
