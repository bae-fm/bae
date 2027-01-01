use crate::folder_scanner::{FolderReleaseDecision, FolderReleaseDecisionKey};
use crate::types::{ImportCommand, ImportProgress};
use crate::watched_folder::WatchedFolder;
use bae_catalogs::catalog::LookupCatalog;
use bae_util::worker_thread::WorkerThread;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, info, warn};

mod cancel;
mod combinations;
mod commit;
mod cover_list;
mod covers;
mod discogs_key;
mod documents;
mod draft_source;
mod edits;
mod events;
mod file_decisions;
mod file_tags;
mod identification;
mod import;
mod list;
mod lookup_choices;
mod pane_commands;
mod pick_cover;
mod picks;
mod pictures;
mod release_file_tags;
mod release_identification;
mod runtime;
mod search;
mod session;
mod shared_album;
mod skip;
mod verdict_write;
mod watch;

pub use import::ImportStart;
pub(crate) use picks::external_metadata_with_cover;
#[cfg(any(test, feature = "test-utils"))]
pub use runtime::ImportCandidateSnapshot;
pub use search::GroupedSearchResults;
pub(crate) use verdict_write::{CheckWrite, VerdictWrite};

use super::candidate_runtime::CandidateRuntime;
use crate::watching::WatcherCommand;
#[cfg(any(test, feature = "test-utils"))]
use crate::CandidateRuntimeSnapshot;
use crate::{ImportEvent, ImportEvents, ScanEvent};
#[cfg(any(test, feature = "test-utils"))]
use crate::{ImportProgressFeed, ScanEvents};

#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;

/// Handle for sending import requests and subscribing to progress updates.
#[derive(Clone)]
pub struct ImportServiceHandle {
    /// The import worker. Its clone of the store holds coven's store-open
    /// lock, so teardown must not return before it is joined.
    worker: WorkerThread<crate::service::ImportWorkerMessage>,
    /// The import's shared dependencies, the same the folder scans hold.
    services: crate::ImportServices,
    /// Where a catalog release is read from storage or fetched.
    release_reads: crate::ReleaseReads,
    /// What the bus's events have said about every candidate.
    runtime: CandidateRuntime,
    /// The identify driver and the extraction feeding it, held here because
    /// the commands that decide a candidate end its identification as part of
    /// their own write.
    identify: crate::IdentifyService,
    extraction: crate::extraction::ExtractionService,
    /// What each library release's re-identify session asks about.
    release_lookup_choices: release_identification::ReleaseLookupChoices,
    /// The jobs that make the import list's pictures.
    pictures: crate::pictures::ImportPictures,
    watcher: WorkerThread<WatcherCommand>,
    /// The work the service runs on the library's runtime, which its stop
    /// ends: the import worker closes the set as it exits.
    tasks: bae_diagnostics::OwnedTasks,
    /// The library's runtime, on which a blocking read of a stored file waits
    /// for coven.
    runtime_handle: tokio::runtime::Handle,
    /// The typed search whose lookups are under way for each candidate.
    searches: search::SearchLookups,
    /// The catalogs whose picked server the live work has not started again
    /// on: starting it has not ended, or failed.
    restarts_owed: Arc<std::sync::Mutex<HashSet<LookupCatalog>>>,
}

impl ImportServiceHandle {
    /// The catalogs whose picked server the live work has not started again
    /// on.
    pub(crate) fn restarts_owed(&self) -> std::sync::MutexGuard<'_, HashSet<LookupCatalog>> {
        self.restarts_owed.lock().expect("owed restarts lock poisoned")
    }

    /// The commit lock, for a test that holds a write back.
    #[cfg(test)]
    pub(crate) fn folder_state_commit(&self) -> &crate::FolderStateCommit {
        &self.services.folder_state_commit
    }

    /// The library's catalog release reads, which the release editor applies
    /// a release through too.
    pub fn release_reads(&self) -> crate::ReleaseReads {
        self.release_reads.clone()
    }

    /// The release stored at `key`, when it may be worked on; a grouping's
    /// release that cannot be fails with why.
    pub async fn get_release_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<Option<crate::folder_scanner::FolderCandidate>, crate::ImportError> {
        self.services
            .tables
            .load_release_candidate(key)
            .await?
            .map_err(|reason| crate::ImportError::GroupingBlocked { reason })
    }

    /// [`Self::get_release_candidate`], refusing a key that names no stored
    /// release.
    pub(super) async fn require_release_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<crate::folder_scanner::FolderCandidate, crate::ImportError> {
        self.get_release_candidate(key).await?.ok_or_else(|| crate::ImportError::Internal {
            detail: format!("{key} is not a scanned candidate"),
        })
    }

    /// The candidate's audio, as a catalog release is read against it, as its
    /// scan stored it.
    pub(super) async fn read_candidate_audio(
        &self,
        candidate: &crate::folder_scanner::FolderCandidate,
    ) -> Result<bae_catalogs::reading::ReadAudio, crate::ImportError> {
        let volume =
            self.services.tables.folder_scan_volume(&candidate.watched_folder_path).await?;
        let inputs = crate::left_out::FolderInputs::new(self.services.diagnostics.clone(), volume);
        crate::audio_layout::read_audio(&candidate.files, &inputs)
    }

    /// The handle over the started workers and the services they share.
    pub(super) fn new(
        worker: WorkerThread<crate::service::ImportWorkerMessage>,
        watcher: WorkerThread<WatcherCommand>,
        services: crate::ImportServices,
        runtime: CandidateRuntime,
        release_reads: crate::ReleaseReads,
        identify: crate::IdentifyService,
        extraction: crate::extraction::ExtractionService,
        pictures: crate::pictures::ImportPictures,
        tasks: bae_diagnostics::OwnedTasks,
        runtime_handle: tokio::runtime::Handle,
    ) -> Self {
        Self {
            tasks,
            runtime_handle,
            searches: search::SearchLookups::new(),
            restarts_owed: Default::default(),
            pictures,
            worker,
            services,
            release_reads,
            runtime,
            identify,
            extraction,
            release_lookup_choices: Default::default(),
            watcher,
        }
    }

    /// Stop and join both worker threads; later calls do nothing. Called from
    /// the open library's drop so the store-open lock is released before
    /// teardown returns. Each is sent `Shutdown` because `self` holds a live
    /// sender, so neither channel closes on its own.
    ///
    /// Every cancel comes before the first join. The imports that have not
    /// begun writing their releases are cancelled, as Cancel all does: the
    /// worker drops the one it runs, ends each one waiting as it takes it up,
    /// and then stops. An import that is writing its release finishes the
    /// write. The service's set is stopped, which gives up the lookups of
    /// each typed search and re-identify run and what each candidate write
    /// reads from a catalog.
    ///
    /// The worker waits for the set's writes under way as it exits. A worker
    /// that panicked did not, so a close also calls [`Self::wait_for_work`].
    pub fn stop_and_join(&self) {
        self.services.import_cancels.cancel_for_stop();
        self.tasks.stop();
        self.watcher.stop_and_join(|watcher_tx| {
            let (completion, receiver) = std::sync::mpsc::channel();
            if watcher_tx.send(WatcherCommand::Shutdown { completion }).is_ok()
                && receiver.recv().is_err()
            {
                tracing::warn!("folder scan coordinator ended without acknowledging shutdown");
            }
        });
        self.worker.stop_and_join(|requests_tx| {
            if requests_tx.send(crate::service::ImportWorkerMessage::Shutdown).is_err() {
                // The worker already exited (its loop only ends on Shutdown or
                // a panic); the join surfaces which.
                tracing::warn!("import command channel closed before shutdown");
            }
        });
    }

    /// Wait for the work [`Self::stop_and_join`] stopped on the library's
    /// runtime to end, which writes to the store until then.
    pub async fn wait_for_work(&self) {
        self.tasks.close().await;
    }
}
