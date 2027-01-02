//! The identification a handle runs for its candidates: the queue that
//! decides which candidates are identified, starting and ending a run of the
//! identify driver with the extraction feeding it, and the runtime marks the
//! identification queue writes around each run.

use super::*;
use crate::candidate_runtime::KeyWork;

impl ImportServiceHandle {
    /// Start the identification queue over this import service. There is
    /// one per service, since it takes the service's event feed.
    pub fn start_identification_queue(&self) -> crate::IdentificationHandle {
        crate::identification::start(
            self.clone(),
            self.services.tables.clone(),
            self.services.records.clone(),
            self.services.diagnostics.clone(),
            self.services.catalogs.clone(),
        )
    }

    /// The id of a run about to start. Separate from
    /// [`Self::start_identification`] so a consumer can subscribe to this
    /// handle's bus knowing which run it is waiting for before that run's
    /// first state is sent.
    pub fn new_identification_run(&self) -> crate::IdentifyRunId {
        self.identify.new_run()
    }

    /// Identify `key` as `run`: the driver that asks the providers, and the
    /// extraction that feeds it the disc ID, barcodes and text `source`
    /// yields. Fire-and-forget; both report on this handle's event bus.
    ///
    /// One candidate is identified at a time, so this supersedes whatever was
    /// identifying `key` already. Extraction starts first and hands out the
    /// watch the driver reads its snapshots off: the watch holds the latest
    /// snapshot, so nothing the extraction says before the driver is up is
    /// lost, and nothing another extraction says reaches it.
    ///
    /// Reports whether a run started. A candidate with no source to ask gets
    /// none, and nothing will ever report on `run`, so whoever asked for it
    /// has to stop waiting for it — and the extraction started to feed that
    /// run is stopped here, since nothing is left to read it, as it is when
    /// the sources to ask can't be read, which fails.
    pub async fn start_identification(
        &self,
        run: crate::IdentifyRunId,
        key: crate::CandidateKey,
        source: crate::extraction::ExtractionSource,
        class: bae_catalogs::rate_limiter::CallClass,
        choices: bae_identify::LookupChoices,
        title_search: Option<bae_identify::TitleSearch>,
    ) -> Result<bool, crate::ImportError> {
        let subject = match &source {
            crate::extraction::ExtractionSource::Candidate { candidate } => {
                crate::candidate_runtime::RunSubject::Candidate(crate::CandidateFiles::of(
                    candidate,
                ))
            }
            crate::extraction::ExtractionSource::Release { .. } => {
                crate::candidate_runtime::RunSubject::Release
            }
        };
        let pictures = crate::extraction::Pictures::Defer;
        self.start_run(run, key, subject, source, pictures, class, choices, title_search).await
    }

    /// [`Self::start_identification`] for the run that checks `candidate`'s
    /// stored answer against its pictures, which reads them and asks no
    /// catalog what `asked`, that answer's run, asked. `handed_out` is
    /// dropped once each picture has been handed to the platform's reader, or
    /// the reading is over.
    pub(crate) async fn start_picture_check(
        &self,
        run: crate::IdentifyRunId,
        candidate: crate::folder_scanner::FolderCandidate,
        class: bae_catalogs::rate_limiter::CallClass,
        choices: bae_identify::LookupChoices,
        title_search: Option<bae_identify::TitleSearch>,
        asked: bae_identify::RunLookups,
        handed_out: tokio::sync::oneshot::Sender<()>,
    ) -> Result<bool, crate::ImportError> {
        let key = candidate.key();
        let source = crate::extraction::ExtractionSource::Candidate { candidate };
        let pictures = crate::extraction::Pictures::Check { handed_out };
        let subject = crate::candidate_runtime::RunSubject::Check(std::sync::Arc::new(asked));
        self.start_run(run, key, subject, source, pictures, class, choices, title_search).await
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the parts of one run's start, each from a different step of it"
    )]
    async fn start_run(
        &self,
        run: crate::IdentifyRunId,
        key: crate::CandidateKey,
        subject: crate::candidate_runtime::RunSubject,
        source: crate::extraction::ExtractionSource,
        pictures: crate::extraction::Pictures,
        class: bae_catalogs::rate_limiter::CallClass,
        choices: bae_identify::LookupChoices,
        title_search: Option<bae_identify::TitleSearch>,
    ) -> Result<bool, crate::ImportError> {
        let snapshots = self.extraction.start(run, key.clone(), source, pictures);
        let started = self
            .identify
            .start(run, key.clone(), subject, class, choices, title_search, snapshots)
            .await;
        if !matches!(started, Ok(true)) {
            self.runtime.end_work(&key, KeyWork::extraction_of(run));
        }
        Ok(started?)
    }

    /// Stop `run`, which checks `candidate_key`'s stored answer against its
    /// pictures, and delete what it published. The check stays owed for as long
    /// as its mark is stored.
    pub(crate) async fn cancel_picture_check(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
    ) -> Result<(), crate::ImportError> {
        self.stop_run(candidate_key, run);
        Ok(self.services.tables.delete_run(candidate_key, run).await?)
    }

    /// Whether the app has yet to register its picture reader.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) fn picture_reader_awaited(&self) -> bool {
        self.extraction.reader_awaited()
    }

    /// Whether "Import automatically when identified" is on.
    pub(crate) async fn imports_when_identified(&self) -> Result<bool, crate::ImportError> {
        let preferences = bae_preferences::preferences(&self.services.store).await?;
        Ok(preferences.identification.import_when_identified)
    }

    /// Cancel the identification of each of `keys`, whatever it is doing, and
    /// of each copy with it, and what a library release's re-identify session
    /// published, in one write. What runs for them still runs: the caller
    /// stops it.
    ///
    /// A cancel that cannot write where the candidates stand fails, and they
    /// still read as identifying: whoever asked for it is told.
    pub(crate) async fn cancel_identifications(
        &self,
        keys: Vec<crate::CandidateKey>,
    ) -> Result<Vec<crate::tables::CancelledIdentification>, crate::ImportError> {
        Ok(self.runtime.cancel_identifications(keys).await?)
    }

    /// [`Self::cancel_identifications`] for each candidate being identified.
    pub(crate) async fn cancel_every_identification(
        &self,
    ) -> Result<Vec<crate::tables::CancelledIdentification>, crate::ImportError> {
        Ok(self.runtime.cancel_every_identification().await?)
    }

    /// Stop `run` of `candidate_key` and the extraction feeding it. A later run
    /// of the candidate, or the check of its stored answer, may have started
    /// since `run` was over, and goes on.
    pub(crate) fn stop_run(&self, candidate_key: &crate::CandidateKey, run: crate::IdentifyRunId) {
        self.runtime.end_work(candidate_key, KeyWork::of_run(run));
    }

    /// Stop whichever run identifies `candidate_key`, and the extraction
    /// feeding it, for a caller that knows of no run.
    pub(crate) fn stop_identification(&self, candidate_key: &crate::CandidateKey) {
        self.identify.cancel(candidate_key);
        self.extraction.cancel(candidate_key);
    }

    /// A decision about this candidate ended its identification, and what
    /// its run published, inside the decision's own write: the run and the
    /// extraction feeding it stop. Where the candidate has been asked to be
    /// identified again since that write, its run is the later request's or is
    /// ended by it, and goes on here.
    pub(crate) async fn identification_ended(&self, candidate_key: &crate::CandidateKey) {
        // Read first, so that a run that starts after the standing is read is
        // not among them.
        let work = self.runtime.work_in_flight(candidate_key);
        match self.runtime.is_being_identified(candidate_key).await {
            Ok(false) => self.runtime.end_work(candidate_key, work),
            Ok(true) => {
                debug!("identification: {candidate_key} is identified again since it was decided")
            }
            Err(error) => {
                self.services.diagnostics.report_failure(
                    "Read whether a decided candidate is being identified again",
                    &error,
                );
                self.runtime.end_work(candidate_key, work);
            }
        }
        #[cfg(any(test, feature = "test-utils"))]
        self.runtime.tell_every_change(std::iter::once(candidate_key)).await;
    }

    /// Stop only the extraction feeding `run`, which reached its answer and
    /// ends on its own.
    pub(crate) fn stop_extraction_of(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
    ) {
        self.runtime.end_work(candidate_key, KeyWork::extraction_of(run));
    }

    /// Whether a run is in flight for `key`. A run that reached its verdict
    /// and one that was cancelled are both gone: the driver deregisters itself
    /// the moment it stops working.
    ///
    /// Nothing in the app asks: the identification queue is the only thing that
    /// starts a candidate's run, and its own entry says what that run is doing.
    /// A test asks to check that from the outside.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn is_identifying(&self, key: &crate::CandidateKey) -> bool {
        self.identify.is_running(key)
    }

    /// Register the platform's artwork analyzer, which extraction reads
    /// barcodes and text off a candidate's images with. Each app that imports
    /// calls this once at boot.
    pub fn register_artwork_analyzer(&self, analyzer: Arc<dyn crate::extraction::ArtworkAnalyzer>) {
        self.extraction.register_analyzer(analyzer);
    }

    /// Put the release at `candidate_key` on the identification queue as a
    /// person's request. Returns the keys it queued: none for a release that
    /// is set aside.
    pub(crate) async fn ask_identification(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<Vec<crate::CandidateKey>, crate::ImportError> {
        self.runtime.ask_identification(candidate_key).await
    }

    /// Put each candidate whose run has not answered on the identification
    /// queue again, as a person's request. Returns the keys it queued.
    pub(crate) async fn ask_running_identifications_again(
        &self,
    ) -> Result<Vec<crate::CandidateKey>, crate::ImportError> {
        Ok(self.runtime.ask_running_identifications_again().await?)
    }

    /// Take the next candidate off the identification queue for `run`: the one
    /// of `shown`, which the person has open, else the first.
    pub(crate) async fn take_next_identification(
        &self,
        run: crate::IdentifyRunId,
        shown: Vec<crate::CandidateKey>,
    ) -> Result<Option<crate::tables::NextIdentification>, crate::ImportError> {
        Ok(self.runtime.take_next_identification(run, shown).await?)
    }

    /// `run` ended for `candidate_key` with no answer: the copies that waited
    /// for it go to the front of the queue.
    pub(crate) async fn end_identification_run(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
    ) -> Result<(), bae_store::DbError> {
        self.runtime.run_ended(candidate_key, run).await
    }

    /// A terminal result `run` reached for `files` could not be committed, for
    /// `candidate_key` and the copies that waited for it; `false`, recording
    /// nothing, when the run's answer is refused.
    pub(crate) async fn fail_identification(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
        files: &crate::CandidateFiles,
        failure: crate::SaveFailure,
    ) -> Result<bool, bae_store::DbError> {
        self.runtime.fail_identification(candidate_key, run, files, failure).await
    }

    /// `run`, which the queue took `candidate_key` for, could not start: the
    /// standing says why, and the pane's Retry identifies it again.
    pub(crate) async fn fail_identification_start(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
        failure: crate::SaveFailure,
    ) -> Result<(), bae_store::DbError> {
        self.runtime.fail_identification_start(candidate_key, run, failure).await
    }

    /// bae failed a check of the stored answer of `files` at `candidate_key`;
    /// see [`CandidateRuntime::fail_picture_check`].
    pub(crate) async fn fail_picture_check(
        &self,
        candidate_key: &crate::CandidateKey,
        files: &crate::CandidateFiles,
        check_id: &str,
        failure: crate::SaveFailure,
    ) -> Result<(), bae_store::DbError> {
        self.runtime.fail_picture_check(candidate_key, files, check_id, failure).await
    }

    /// `run`'s answer was given up or refused, so nothing of it is stored. An
    /// Import asked for while its pick was read goes with it: no pick is
    /// stored, so nothing imports.
    pub(crate) async fn end_identification_answer(
        &self,
        candidate_key: &crate::CandidateKey,
        run: crate::IdentifyRunId,
    ) -> Result<(), bae_store::DbError> {
        let import_asked = self.runtime.end_identification_answer(candidate_key, run).await?;
        if import_asked {
            info!("identification: {candidate_key}'s answer was given up; the Import asked of it is dropped");
        }
        Ok(())
    }

    /// Whether the answer of `run` is refused: a decision ended its release's
    /// identification, or the run started for a release that no longer waited
    /// for it.
    pub(crate) async fn identification_answer_refused(
        &self,
        run: crate::IdentifyRunId,
    ) -> Result<bool, crate::ImportError> {
        Ok(self.services.tables.run_answer_refused(run).await?)
    }
}

#[cfg(test)]
#[path = "identification_tests.rs"]
mod tests;
