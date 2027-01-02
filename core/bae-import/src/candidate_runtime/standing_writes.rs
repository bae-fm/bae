//! The writes that change where a folder candidate stands, each awaited by
//! the owner of what it changes.
//!
//! A change is decided from the row as stored inside its own write (see
//! [`IdentificationChange::applied`]), so a run that lost its standing — it
//! was cancelled, or its candidate put on the queue again — reports into
//! nothing rather than over a newer one. The identification count moves in the
//! same write as the change that moves it.

use super::CandidateRuntime;
use crate::candidate_standing::{IdentificationChange, IdentificationStage};
#[cfg(any(test, feature = "test-utils"))]
use crate::tables::ImportClaim;
use crate::tables::{
    CancelledIdentification, IdentificationMoves, ImportCancel, NextIdentification,
};
#[cfg(test)]
use crate::triage::TriageRuntimeFacts;
use crate::CandidateKey;
use crate::IdentifyRunId;
use crate::ImportStep;
use crate::{CandidateFiles, SaveFailure};
use bae_store::DbError;

/// What a run identifies: a folder candidate's files, whose standing the
/// table holds, a library release, which has none, or a folder candidate's
/// stored answer again with its pictures read, which has none either and
/// starts from what that answer's run asked and got.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RunSubject {
    Candidate(CandidateFiles),
    Release,
    Check(std::sync::Arc<bae_identify::RunLookups>),
}

impl CandidateRuntime {
    /// Tell the test readers of every change what each of `keys` reads as
    /// now, and of every count what the count reads as when it moved.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn tell_every_change(&self, keys: impl Iterator<Item = &CandidateKey>) {
        let count = self
            .identification_progress()
            .await
            .expect("a test reads back the count it just moved");
        let moved = {
            let mut told = self.told_count.lock().expect("told count lock poisoned");
            let moved = *told != count;
            *told = count;
            moved
        };
        if moved {
            self.every_count
                .lock()
                .expect("count readers lock poisoned")
                .retain(|reader| reader.send(count).is_ok());
        }
        if self.every_change.lock().expect("change readers lock poisoned").is_empty() {
            return;
        }
        for key in keys {
            let change = match self
                .snapshot(key)
                .await
                .expect("a test reads back the standing it just wrote")
            {
                Some(runtime) => {
                    super::CandidateRuntimeChange::Updated { key: key.clone(), runtime }
                }
                None => super::CandidateRuntimeChange::Removed { key: key.clone() },
            };
            self.every_change
                .lock()
                .expect("change readers lock poisoned")
                .retain(|reader| reader.send(change.clone()).is_ok());
        }
    }

    async fn change_identification(
        &self,
        key: &CandidateKey,
        change: IdentificationChange,
    ) -> Result<IdentificationMoves, DbError> {
        let (_, moves) = self
            .tables
            .change_candidate_identifications(vec![(key.clone(), change)])
            .await?
            .pop()
            .expect("one change makes one move");
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key).chain(&moves.copies)).await;
        Ok(moves)
    }

    /// Put the release at `key` on the identification queue as a person's
    /// request; see [`ImportTables::ask_identification`].
    ///
    /// [`ImportTables::ask_identification`]: crate::tables::ImportTables::ask_identification
    pub(crate) async fn ask_identification(
        &self,
        key: &CandidateKey,
    ) -> Result<Vec<CandidateKey>, crate::ImportError> {
        let queued = self.tables.ask_identification(key).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(queued.iter()).await;
        Ok(queued)
    }

    /// Make `edit` to what the identification of the candidate at `key` asks
    /// about, and put it on the queue where its lookups ask something else;
    /// see [`ImportTables::edit_pane_lookup_choices`].
    ///
    /// [`ImportTables::edit_pane_lookup_choices`]: crate::tables::ImportTables::edit_pane_lookup_choices
    pub(crate) async fn edit_lookup_choices(
        &self,
        key: &CandidateKey,
        edit: bae_identify::LookupChoiceEdit,
    ) -> Result<Vec<CandidateKey>, crate::ImportError> {
        let queued = self.tables.edit_pane_lookup_choices(key, edit).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(queued.iter()).await;
        Ok(queued)
    }

    /// Put each candidate whose run has not answered on the queue again.
    /// Returns the keys it queued.
    pub(crate) async fn ask_running_identifications_again(
        &self,
    ) -> Result<Vec<CandidateKey>, DbError> {
        let queued = self.tables.ask_running_identifications_again().await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(queued.iter()).await;
        Ok(queued)
    }

    /// Take the next candidate off the queue for `run`; see
    /// [`ImportTables::take_next_identification`].
    ///
    /// [`ImportTables::take_next_identification`]: crate::tables::ImportTables::take_next_identification
    pub(crate) async fn take_next_identification(
        &self,
        run: IdentifyRunId,
        shown: Vec<CandidateKey>,
    ) -> Result<Option<NextIdentification>, DbError> {
        let next = self.tables.take_next_identification(run, shown).await?;
        // The write that found the candidate told no reader.
        #[cfg(any(test, feature = "test-utils"))]
        {
            let changed = match &next {
                Some(NextIdentification::Taken(taken))
                    if taken.admission == crate::Admission::Automatic =>
                {
                    Some(taken.candidate.key())
                }
                Some(NextIdentification::Damaged { key, .. }) => Some(key.clone()),
                Some(NextIdentification::Taken(_)) | None => None,
            };
            self.tell_every_change(changed.iter()).await;
        }
        Ok(next)
    }

    /// `run` started for the candidate the queue took it for, having published
    /// `state` first, which is stored in the same write; `false` when the
    /// candidate is not queued with that run any more, and the run's reports
    /// are no standing's.
    pub(crate) async fn run_started(
        &self,
        key: &CandidateKey,
        files: &CandidateFiles,
        run: IdentifyRunId,
        state: &bae_identify::IdentifyState,
    ) -> Result<bool, DbError> {
        let held = self.tables.start_candidate_run(key, files, run, state).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(held)
    }

    /// `run` reached its answer, which is now being written; `false` when
    /// the key's standing is not that run's any more.
    pub(crate) async fn run_answered(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        reads_pick: bool,
    ) -> Result<bool, DbError> {
        let moved = self
            .change_identification(key, IdentificationChange::RunAnswered { run, reads_pick })
            .await?;
        Ok(moved.own.after != moved.own.before)
    }

    /// `run` ended without an answer; what it published goes in the same
    /// write.
    pub(crate) async fn run_ended(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
    ) -> Result<(), DbError> {
        self.change_identification(key, IdentificationChange::RunEnded { run }).await?;
        Ok(())
    }

    /// Cancel the identification of each of `keys` and of each copy with it;
    /// see [`ImportTables::cancel_identifications`].
    ///
    /// [`ImportTables::cancel_identifications`]: crate::tables::ImportTables::cancel_identifications
    pub(crate) async fn cancel_identifications(
        &self,
        keys: Vec<CandidateKey>,
    ) -> Result<Vec<CancelledIdentification>, DbError> {
        #[cfg(any(test, feature = "test-utils"))]
        let told = keys.clone();
        let cancelled = self.tables.cancel_identifications(keys).await?;
        #[cfg(any(test, feature = "test-utils"))]
        {
            let copies = cancelled.iter().map(|cancelled| &cancelled.key);
            self.tell_every_change(told.iter().chain(copies.filter(|key| !told.contains(key))))
                .await;
        }
        Ok(cancelled)
    }

    /// [`Self::cancel_identifications`] for each candidate being identified.
    pub(crate) async fn cancel_every_identification(
        &self,
    ) -> Result<Vec<CancelledIdentification>, DbError> {
        let cancelled = self.tables.cancel_every_identification().await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(cancelled.iter().map(|cancelled| &cancelled.key)).await;
        Ok(cancelled)
    }

    /// Whether `key` is being identified, waiting for its run included.
    pub(crate) async fn is_being_identified(&self, key: &CandidateKey) -> Result<bool, DbError> {
        let in_flight = self.tables.identifications_in_flight([key]).await?;
        Ok(!in_flight.is_empty())
    }

    /// `run`'s answer is disposed of with no write of its verdict. Returns
    /// whether a person had asked for the candidate to be imported once that
    /// answer stored its pick.
    pub(crate) async fn end_identification_answer(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
    ) -> Result<bool, DbError> {
        let moved =
            self.change_identification(key, IdentificationChange::AnswerEnded { run }).await?;
        Ok(moved.own.ended_with_import_asked())
    }

    /// How far the batch of identifications in flight has got: ended of
    /// admitted, for a test; the live view carries it to everyone else.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn identification_progress(&self) -> Result<(u32, u32), DbError> {
        let (ended, admitted, _importing) = self.tables.load_import_progress().await?;
        Ok((ended, admitted))
    }

    /// `run`'s answer for `files` could not be written, for `key` and the
    /// copies that waited for it; `false`, recording nothing, when the answer
    /// is refused.
    pub(crate) async fn fail_identification(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        files: &CandidateFiles,
        failure: SaveFailure,
    ) -> Result<bool, DbError> {
        let error = failure.error().to_string();
        let written =
            self.tables.record_answer_failure(run, key.clone(), files.clone(), failure).await;
        // An answer that did not land is bae's own failure, so it is logged as
        // one, unless the write of the failure found the answer refused.
        if !matches!(written, Ok(None)) {
            tracing::error!("identification: {key}'s answer did not land: {error}");
        }
        let failed = written?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(failed.iter().flatten()).await;
        Ok(failed.is_some())
    }

    /// `run`, which the queue took `key` for, could not start, because what it
    /// starts from could not be read; the standing of `key` and of each copy
    /// says why, and identifying one again can start a run. bae's own failure,
    /// so it is logged as one.
    pub(crate) async fn fail_identification_start(
        &self,
        key: &CandidateKey,
        run: IdentifyRunId,
        failure: SaveFailure,
    ) -> Result<(), DbError> {
        tracing::error!("identification: no run of {key} could start: {}", failure.error());
        self.change_identification(key, IdentificationChange::StartFailed { run, failure }).await?;
        Ok(())
    }

    /// bae failed a check of the stored answer of `files` at `key`, which
    /// shows as a failed identification while the check is owed: the one
    /// `check_id` names, or any for `None`.
    pub(crate) async fn fail_picture_check(
        &self,
        key: &CandidateKey,
        files: &CandidateFiles,
        check_id: Option<String>,
        failure: SaveFailure,
    ) -> Result<(), DbError> {
        tracing::error!("identification: the check of {key} failed: {}", failure.error());
        self.tables.fail_picture_check(key, files, check_id, failure).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(())
    }

    /// Ask for the candidate to be imported once the answer being written
    /// stores the release it picks unattended, which is still being read.
    /// `false`, asking nothing, when no answer that picks unattended is held
    /// for the key.
    pub(crate) async fn ask_import_once_stored(&self, key: &CandidateKey) -> Result<bool, DbError> {
        let moved = self.change_identification(key, IdentificationChange::ImportAsked).await?;
        Ok(matches!(
            moved.own.after.as_ref().map(|after| &after.stage),
            Some(IdentificationStage::ReadingPick { .. })
        ))
    }

    /// Record that `import_id` owns this candidate, from the moment its
    /// command is queued rather than when the worker first reports, since
    /// whether identification may still answer the candidate reads it; see
    /// [`ImportTables::claim_scanned_candidate_import`]. Once claimed, the
    /// candidate is not identification's to answer: the claim ends its
    /// identification, whatever it was, in the same write.
    pub(crate) async fn claim_scanned_for_import(
        &self,
        key: &CandidateKey,
        files: &CandidateFiles,
        import_id: &str,
        refuse_identifying: bool,
    ) -> Result<(), crate::ImportError> {
        self.tables
            .claim_scanned_candidate_import(key, files, import_id, refuse_identifying)
            .await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(())
    }

    /// Claim `key` for `import_id` whatever the scan holds at it, for a test.
    /// Refused when an import already owns it. With `ending_identification`
    /// the claim ends the candidate's identification in the same write.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn claim_for_import(
        &self,
        key: &CandidateKey,
        import_id: &str,
        ending_identification: bool,
    ) -> Result<(), crate::ImportError> {
        let claim = self
            .tables
            .claim_candidate_import(
                key,
                import_id,
                ending_identification.then_some(IdentificationChange::Ended),
            )
            .await?;
        match claim {
            ImportClaim::Refused => Err(crate::ImportError::CandidateImportInProgress),
            ImportClaim::Claimed { .. } => {
                self.tell_every_change(std::iter::once(key)).await;
                Ok(())
            }
        }
    }

    /// The step `import_id`, which owns `key`, is at now, written before the
    /// import starts it. Refused when that import does not own the key, as
    /// one that a person cancelled does not.
    pub(crate) async fn move_import(
        &self,
        key: &CandidateKey,
        import_id: &str,
        step: ImportStep,
    ) -> Result<(), crate::ImportError> {
        self.tables.move_candidate_import(key, import_id, step).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(())
    }

    /// `import_id` of `key` is over, with nothing else to store; `false` when
    /// it does not own the key, so its end is stored already.
    pub(crate) async fn end_import(
        &self,
        key: &CandidateKey,
        import_id: &str,
    ) -> Result<bool, DbError> {
        let ended = self.tables.end_candidate_import(key, import_id).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(ended)
    }

    /// Cancel the import that owns `key`, unless it is writing its release.
    pub(crate) async fn cancel_import(&self, key: &CandidateKey) -> Result<ImportCancel, DbError> {
        let cancelled = self.tables.cancel_candidate_import(key).await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(std::iter::once(key)).await;
        Ok(cancelled)
    }

    /// Cancel each import that is not writing its release, and return their
    /// candidates and ids.
    pub(crate) async fn cancel_every_import(&self) -> Result<Vec<(CandidateKey, String)>, DbError> {
        let cancelled = self.tables.cancel_every_import().await?;
        #[cfg(any(test, feature = "test-utils"))]
        self.tell_every_change(cancelled.iter().map(|(key, _)| key)).await;
        Ok(cancelled)
    }

    /// Whether an import owns `key`, read from its claim, for a test.
    #[cfg(test)]
    pub(crate) async fn import_claimed(&self, key: &CandidateKey) -> Result<bool, DbError> {
        Ok(self.tables.load_candidate_standing(key).await?.import.is_some())
    }

    /// Where `key` stands, as its row reads it, for a test.
    #[cfg(test)]
    pub(crate) async fn standing_facts(
        &self,
        key: &CandidateKey,
    ) -> Result<TriageRuntimeFacts, DbError> {
        Ok(self.tables.load_candidate_standing(key).await?.facts())
    }
}

#[cfg(test)]
#[path = "standing_writes_tests.rs"]
mod tests;
