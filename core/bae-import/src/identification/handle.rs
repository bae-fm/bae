//! The handle the app holds on the running queue.

use super::*;

/// The running identification queue.
#[derive(Clone)]
pub struct IdentificationHandle {
    token: CancellationToken,
    tasks: TaskTracker,
    executor_thread: Arc<Mutex<Option<bae_diagnostics::ReportedThread>>>,
    commands: mpsc::UnboundedSender<Command>,
    /// The covers of picks a person retried, running, for the queue to fetch.
    retried_covers: mpsc::UnboundedSender<crate::pick_cover_fetches::RunningPickCover>,
    /// The import service the queue runs over, for the pane's identification
    /// commands.
    import: ImportServiceHandle,
}

impl IdentificationHandle {
    pub(super) fn new(
        token: CancellationToken,
        tasks: TaskTracker,
        executor_thread: bae_diagnostics::ReportedThread,
        commands: mpsc::UnboundedSender<Command>,
        retried_covers: mpsc::UnboundedSender<crate::pick_cover_fetches::RunningPickCover>,
        import: ImportServiceHandle,
    ) -> Self {
        Self {
            token,
            tasks,
            executor_thread: Arc::new(Mutex::new(Some(executor_thread))),
            commands,
            retried_covers,
            import,
        }
    }

    /// Tell the queue to stop, and return without waiting.
    pub fn shut_down(&self) {
        self.token.cancel();
        self.tasks.close();
    }

    /// Stop the queue and wait for what it has in flight to end.
    pub fn stop(&self) {
        self.shut_down();
        let Some(executor_thread) =
            self.executor_thread.lock().expect("executor thread lock poisoned").take()
        else {
            return;
        };
        executor_thread.join();
    }

    /// Identify this candidate now with a fresh run, whatever is stored or
    /// running: it is on the queue, as a person's request, once this returns.
    /// Fails when the request could not be written, as for a candidate an
    /// import has claimed or this device imported, or when the queue has
    /// stopped. A candidate that is set aside stores no answer, so it is not
    /// queued.
    ///
    /// Dropping the caller does not undo the request.
    pub async fn rerun_identify(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        if self.token.is_cancelled() {
            return Err(crate::ImportError::Stopped);
        }
        let (import, commands) = (self.import.clone(), self.commands.clone());
        self.import
            .committed(async move {
                if import.ask_identification(&candidate_key).await?.is_empty() {
                    warn!(
                        "identification: cannot identify {candidate_key}: no answer can be stored \
                         for it"
                    );
                    return Ok(());
                }
                commands.send(Command::Asked).map_err(|_stopped| crate::ImportError::Stopped)
            })
            .await
    }

    /// Identify again, as a person's request, each candidate whose run has not
    /// answered: what its run asks has changed since it started. A stopped
    /// queue has no run.
    pub(crate) async fn rerun_every_run(&self) -> Result<(), crate::ImportError> {
        if self.token.is_cancelled() {
            return Ok(());
        }
        let (import, commands) = (self.import.clone(), self.commands.clone());
        self.import
            .committed(async move {
                if !import.ask_running_identifications_again().await?.is_empty() {
                    commands
                        .send(Command::Asked)
                        .map_err(|_stopped| crate::ImportError::Stopped)?;
                }
                Ok(())
            })
            .await
    }

    /// Start again the checks against pictures that are running, so that they
    /// ask what is asked now.
    pub(crate) fn restart_checks(&self) {
        if self.commands.send(Command::RestartChecks).is_err() {
            debug!("identification: the queue has stopped; no check is running");
        }
    }

    /// Make one change to what the candidate's identification asks about or
    /// counts, and run it again when what it looks up changed.
    pub async fn pane_edit_lookup_choices(
        &self,
        candidate_key: crate::CandidateKey,
        edit: bae_identify::LookupChoiceEdit,
    ) -> Result<crate::PaneOutcome, crate::ImportError> {
        use bae_identify::LookupChoiceEdit;
        let command = match &edit {
            LookupChoiceEdit::SetDiscIdExcluded { .. }
            | LookupChoiceEdit::SetBarcodeExcluded { .. }
            | LookupChoiceEdit::ChooseCatalog { .. } => crate::PaneCommand::ChangeLookups,
            LookupChoiceEdit::SearchBy { .. } => crate::PaneCommand::ChangeSearchWords,
            LookupChoiceEdit::SetCatalogDiscounted { .. } => crate::PaneCommand::ChangeAgreements,
        };
        let key = candidate_key.clone();
        self.import
            .run_pane_command(
                &key,
                command,
                self.edit_candidate_lookup_choices(candidate_key, edit),
            )
            .await
    }

    /// Show identification's results for the candidate: the stored verdict as
    /// it stood, picked row and all, when there is one, and a run started
    /// when there is none. A stored verdict is not asked again: the person
    /// looks at what it found, and picks from it.
    pub async fn pane_identify_automatically(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        if self.import.automatic_run_owed(&candidate_key).await? {
            self.rerun_identify(candidate_key).await?;
        }
        Ok(())
    }

    /// Fetch again the cover of the candidate's pick, whose fetch failed: the
    /// pane's Retry under the match. The verdict, the link and the draft stay
    /// as they are.
    pub async fn pane_retry_cover(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<crate::PaneOutcome, crate::ImportError> {
        self.import
            .run_pane_command(&candidate_key, crate::PaneCommand::RetryCover, async {
                if let Some(fetch) = self.import.retry_pick_cover(&candidate_key).await? {
                    // A stopped queue leaves it to fetch, for the next
                    // library to open.
                    if self.retried_covers.send(fetch).is_err() {
                        warn!(
                            "identification: the queue has stopped; {candidate_key}'s cover is \
                             fetched when the library opens again"
                        );
                    }
                }
                Ok(())
            })
            .await
    }

    /// Stop identifying the candidate — take it off the identification queue,
    /// ending its run if one started — storing nothing.
    pub async fn pane_cancel_identification(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        self.cancel(vec![candidate_key.clone()]).await
    }

    /// Make one change to what a candidate's identification asks about, and
    /// run it again when what it looks up has changed: a run takes its choices
    /// at its start, so a person changing one is asking for a run that reads
    /// it. One write stores the change and the request, which replaces a run
    /// already going for this candidate. Striking a catalog number out is such
    /// a change: a struck number is searched by nobody.
    ///
    /// Dropping the caller undoes neither.
    async fn edit_candidate_lookup_choices(
        &self,
        candidate_key: crate::CandidateKey,
        edit: bae_identify::LookupChoiceEdit,
    ) -> Result<(), crate::ImportError> {
        if self.token.is_cancelled() {
            return Err(crate::ImportError::Stopped);
        }
        let (import, commands) = (self.import.clone(), self.commands.clone());
        self.import
            .committed(async move {
                if import.edit_candidate_lookup_choices(&candidate_key, edit).await?.is_empty() {
                    return Ok(());
                }
                commands.send(Command::Asked).map_err(|_stopped| crate::ImportError::Stopped)
            })
            .await
    }

    /// Where one pane says which candidate it shows, for as long as the pane
    /// lives.
    pub fn shown_candidate(&self) -> ShownCandidate {
        ShownCandidate { commands: self.commands.clone(), shown: None }
    }

    /// Cancel the identification of these candidates, whatever each is doing,
    /// and of each other candidate with the same files, and store nothing.
    /// Returns once their runs have stopped; fails when the cancel could not be
    /// written or the queue has stopped.
    ///
    /// Dropping the caller does not undo the cancel.
    pub async fn cancel(
        &self,
        candidate_keys: Vec<crate::CandidateKey>,
    ) -> Result<(), crate::ImportError> {
        let (import, commands) = (self.import.clone(), self.commands.clone());
        self.import
            .committed(async move {
                let cancelled = import.cancel_identifications(candidate_keys.clone()).await?;
                tell_cancelled(&commands, candidate_keys, cancelled).await
            })
            .await
    }

    /// [`Self::cancel`] for each candidate being identified.
    pub async fn cancel_all(&self) -> Result<(), crate::ImportError> {
        let (import, commands) = (self.import.clone(), self.commands.clone());
        self.import
            .committed(async move {
                let cancelled = import.cancel_every_identification().await?;
                tell_cancelled(&commands, Vec::new(), cancelled).await
            })
            .await
    }

    /// Wait until every identification that no person asked for has ended.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn automatic_drained_for_test(&self) {
        self.drained(super::Drain::Automatic).await;
    }

    /// Wait until every identification has ended.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn drained_for_test(&self) {
        self.drained(super::Drain::Every).await;
    }

    #[cfg(any(test, feature = "test-utils"))]
    async fn drained(&self, drain: super::Drain) {
        let (drained, wait) = tokio::sync::oneshot::channel();
        if self.commands.send(Command::AwaitDrained { drain, drained }).is_err() {
            return;
        }
        // A stopped queue ends the wait too.
        #[expect(
            clippy::let_underscore_must_use,
            reason = "a stopped queue ends the wait as surely as a drained one"
        )]
        let _ = wait.await;
    }

    /// Wait until the queue has handled every command sent before this call
    /// and started what it has room for.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn commands_taken_for_test(&self) {
        let (taken, wait) = tokio::sync::oneshot::channel();
        if self.commands.send(Command::AwaitCommandsTaken { taken }).is_err() {
            return;
        }
        #[expect(
            clippy::let_underscore_must_use,
            reason = "a stopped queue ends the wait as surely as a taken command"
        )]
        let _ = wait.await;
    }
}

/// Tell the queue's loop what a cancel that `asked` named ended, and wait until
/// its runs have stopped.
async fn tell_cancelled(
    commands: &mpsc::UnboundedSender<Command>,
    asked: Vec<crate::CandidateKey>,
    cancelled: Vec<crate::tables::CancelledIdentification>,
) -> Result<(), crate::ImportError> {
    let (done, stopped) = tokio::sync::oneshot::channel();
    commands
        .send(Command::Cancelled { asked, cancelled, done })
        .map_err(|_stopped| crate::ImportError::Stopped)?;
    stopped.await.map_err(|_stopped| crate::ImportError::Stopped)
}

/// The candidate one pane shows. While a pane shows a candidate, the queue
/// starts that candidate ahead of every other that waits, and its runs' calls
/// are admitted ahead of every other call, those already waiting
/// included. Dropping it says the pane shows nothing.
pub struct ShownCandidate {
    commands: mpsc::UnboundedSender<Command>,
    /// What the queue was last told this pane shows.
    shown: Option<crate::CandidateKey>,
}

impl ShownCandidate {
    /// The pane shows `key` from now on, or nothing.
    pub fn show(&mut self, key: Option<crate::CandidateKey>) {
        if self.shown == key {
            return;
        }
        let was = std::mem::replace(&mut self.shown, key.clone());
        self.tell(was, key);
    }

    fn tell(&self, was: Option<crate::CandidateKey>, now: Option<crate::CandidateKey>) {
        // A stopped queue identifies nothing, so there is nothing to move
        // ahead.
        if self.commands.send(Command::Shown { was, now }).is_err() {
            debug!("identification: the queue has stopped; the pane's candidate goes untold");
        }
    }
}

impl Drop for ShownCandidate {
    fn drop(&mut self) {
        if let Some(was) = self.shown.take() {
            self.tell(Some(was), None);
        }
    }
}
