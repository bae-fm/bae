//! The cover of the pressing identification picked, fetched after the match is
//! stored, and what its end decides: whether the candidate is imported.

use super::cover_list::CoverListFailure;
use super::*;
use crate::pick_cover_fetches::RunningPickCover;
use crate::tables::{
    AutomaticImport, EndedPickCover, PickCoverFetch, PickCoverFetched, PickPicture,
};
use bae_catalogs::rate_limiter::CallClass;
use tokio_util::sync::CancellationToken;

/// The fetch's download, as the report of its panic names it.
const FETCH_PICK_COVER: &str = "fetch the cover of an identification's pick";

/// The write of the fetch's end, as the report of its panic names it.
const STORE_PICK_COVER: &str = "store the cover of an identification's pick";

impl ImportServiceHandle {
    /// Run `running`: fetch its cover from its catalog, write it into the
    /// candidate's draft, or the failure into its record, and import the
    /// candidate when that was asked or is automatic. The end is stored after
    /// that of each fetch this one replaced, so that it is decided over the
    /// pictures they bring. A decision about the candidate made meanwhile ends
    /// the fetch: nothing is written. `stop` gives the download up and leaves
    /// the cover to fetch.
    pub(crate) async fn fetch_pick_cover(
        &self,
        running: RunningPickCover,
        stop: &CancellationToken,
    ) {
        let fetch = running.fetch().clone();
        let download = async {
            let downloaded =
                bae_util::task_failure::caught(FETCH_PICK_COVER, self.download_pick_cover(&fetch))
                    .await;
            let replaced: Vec<&str> =
                fetch.pick.replaced.iter().map(|replaced| replaced.fetch_id.as_str()).collect();
            self.services.pick_cover_fetches.ended(&replaced).await;
            downloaded
        };
        let Some(downloaded) = stop.run_until_cancelled(download).await else {
            return;
        };
        let fetched = downloaded.unwrap_or_else(|panicked| {
            let panicked = self.services.diagnostics.panicked(panicked);
            PickCoverFetched::Failed {
                error: crate::ImportError::Internal { detail: panicked.to_string() }.ui_error(),
                catalog: None,
            }
        });
        let store = bae_util::task_failure::caught(
            STORE_PICK_COVER,
            self.store_pick_cover_end(&fetch, fetched),
        );
        match store.await {
            Ok(Ok(Some(ended))) => {
                self.import_after_pick_cover(ended, running.setting_may_import()).await
            }
            // A decision about the candidate ended the fetch, or another
            // replaced it.
            Ok(Ok(None)) => {}
            // The failure that made it store a failed fetch is reported, and
            // that write failed too.
            Ok(Err(error)) => {
                warn!(
                    "identification: could not store how the fetch of {}'s cover ended: {error}",
                    fetch.pick.candidate_key
                );
                self.give_up_pick_cover(running).await;
            }
            Err(panicked) => {
                self.services.diagnostics.panicked(panicked);
                self.give_up_pick_cover(running).await;
            }
        }
    }

    async fn download_pick_cover(&self, fetch: &PickCoverFetch) -> PickCoverFetched {
        let steps = crate::CatalogApplySteps::unread();
        match self.first_picture(&fetch.pick.covers, &steps, CallClass::REQUESTED).await {
            Ok(Some((entry, cover, fetched))) => PickCoverFetched::Image(PickPicture {
                entry: entry.clone(),
                image: cover.image,
                source: cover.source.catalog(),
                fetched,
            }),
            Ok(None) => PickCoverFetched::Nothing,
            Err(CoverListFailure { catalog, error }) => {
                // The cache reports its own faults as bugs, but for a failure
                // of its table.
                let unreported = matches!(error, crate::ImportError::Database(_));
                warn!(
                    "identification: could not fetch the cover of {}: {error}",
                    fetch.pick.candidate_key
                );
                if unreported {
                    self.report_cover_failure(fetch, &error);
                }
                PickCoverFetched::Failed { error: error.ui_error(), catalog: Some(catalog) }
            }
        }
    }

    /// Report that bae could not keep the cover of `fetch`.
    fn report_cover_failure(&self, fetch: &PickCoverFetch, error: &crate::ImportError) {
        self.services.diagnostics.report_failure_as(
            "Keep the cover of an identification's pick",
            error,
            &format_args!(
                "{}: {}",
                fetch.pick.candidate_key,
                bae_util::error_text::CauseChain(error)
            ),
        );
    }

    /// Store how `fetch` ended. A picture that cannot be written is stored as
    /// the fetch's failure.
    async fn store_pick_cover_end(
        &self,
        fetch: &PickCoverFetch,
        fetched: PickCoverFetched,
    ) -> Result<Option<EndedPickCover>, crate::ImportError> {
        let _commit = self.services.folder_state_commit.lock("store a pick's cover").await;
        match self.write_pick_cover_end(fetch, fetched).await {
            Ok(ended) => Ok(ended),
            Err(error) => {
                self.report_cover_failure(fetch, &error);
                let failed = PickCoverFetched::Failed { error: error.ui_error(), catalog: None };
                self.write_pick_cover_end(fetch, failed).await
            }
        }
    }

    async fn write_pick_cover_end(
        &self,
        fetch: &PickCoverFetch,
        fetched: PickCoverFetched,
    ) -> Result<Option<EndedPickCover>, crate::ImportError> {
        let end = self
            .services
            .tables
            .end_pick_cover_fetch(&fetch.content_hash, &fetch.pick.fetch_id, fetched)
            .await?;
        if let Some(entry) = end.dropped {
            debug!(
                "identification: the list of {}'s pick does not have the cover {entry:?} that a \
                 replaced fetch brought",
                fetch.content_hash
            );
        }
        Ok(end.ended)
    }

    /// The fetch is over though its end could not be stored: the import that
    /// waited for it, asked or automatic, goes ahead with the draft's cover.
    async fn give_up_pick_cover(&self, running: RunningPickCover) {
        let fetch = running.fetch().clone();
        let setting_may_import = running.setting_may_import();
        // An ask made before the fetch stops is read here, and one made after
        // it starts an import at once. The record stays to fetch, and no
        // Import waits for it.
        let left = {
            let _commit = self.services.folder_state_commit.lock("give up a pick's cover").await;
            drop(running);
            let left = self.services.tables.load_pick_cover(&fetch.content_hash).await;
            self.forget_asked_imports(Some(&fetch.content_hash)).await;
            left
        };
        match left {
            Ok(Some(pick)) if pick.fetch_id == fetch.pick.fetch_id => {
                if let Some(ended) = EndedPickCover::of(&pick) {
                    self.import_after_pick_cover(ended, setting_may_import).await;
                }
            }
            // A decision about the candidate ended the fetch.
            Ok(_) => {}
            Err(error) => self.report_cover_failure(&fetch, &error.into()),
        }
    }

    /// Forget that Import was asked of the cover to fetch of `content_hash`,
    /// or of each one for `None`, so that its row offers Import again.
    async fn forget_asked_imports(&self, content_hash: Option<&str>) {
        if let Err(error) =
            self.services.tables.forget_imports_asked_after_pick_covers(content_hash).await
        {
            self.services
                .diagnostics
                .report_failure("Forget an Import asked of a pick's cover", &error);
        }
    }

    /// Ask for the candidate at `candidate_key` to be imported once the fetch
    /// of its pick's cover ends; `false`, asking nothing, when none is running.
    /// The ask ends a later run of identification, and with
    /// `refuse_identifying` it is refused while one is under way. The caller
    /// holds the folder-state commit lock, under which a fetch's end is
    /// stored.
    pub(crate) async fn asked_import_after_pick_cover(
        &self,
        content_hash: &str,
        candidate_key: &crate::CandidateKey,
        refuse_identifying: bool,
    ) -> Result<bool, crate::ImportError> {
        let Some(pick) = self.services.tables.load_pick_cover(content_hash).await? else {
            return Ok(false);
        };
        if !self.services.pick_cover_fetches.is_running(&pick.fetch_id) {
            return Ok(false);
        }
        let Some(candidate_keys) = self
            .services
            .tables
            .ask_import_after_pick_cover(content_hash, candidate_key, refuse_identifying)
            .await?
        else {
            return Ok(false);
        };
        for key in &candidate_keys {
            self.identification_ended(key).await;
        }
        self.services.event_tx.send(ImportEvent::ImportAwaitsPickCover { candidate_keys });
        Ok(true)
    }

    /// The fetches that a closed library left to run, now running. When they
    /// can't be read, none runs and no Import waits for one.
    pub(crate) async fn pick_covers_left_to_fetch(
        &self,
    ) -> Result<Vec<RunningPickCover>, crate::ImportError> {
        match self.services.tables.pick_covers_to_fetch().await {
            Ok(left) => Ok(self.services.pick_cover_fetches.resume(left)),
            Err(error) => {
                self.services.pick_cover_fetches.resume(Vec::new());
                self.forget_asked_imports(None).await;
                Err(error.into())
            }
        }
    }

    /// Store that the candidate's failed cover is to fetch again, and return
    /// the fetch, running; `None` when it has no failed cover. Refused for a
    /// candidate an import has claimed or imported.
    pub(crate) async fn retry_pick_cover(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<Option<RunningPickCover>, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            let _commit = this.services.folder_state_commit.lock("retry a pick's cover").await;
            let candidate = this.editable_candidate(&candidate_key).await?.candidate;
            Ok(this
                .services
                .tables
                .retry_pick_cover(
                    &candidate.files.content_hash(),
                    &candidate_key,
                    this.services.ids.new_id().to_string(),
                )
                .await?
                .map(|fetch| this.services.pick_cover_fetches.run(fetch)))
        })
        .await
    }

    /// Decide on the import of a candidate whose pick's cover fetch ended. A
    /// fetch that may start no automatic import imports only when a person
    /// asked for the import while it ran.
    pub(crate) async fn import_after_pick_cover(
        &self,
        ended: EndedPickCover,
        setting_may_import: bool,
    ) {
        let setting_counts =
            setting_may_import && ended.automatic_import == AutomaticImport::Allowed;
        self.import_when_identified(&ended.candidate_key, ended.import_asked, setting_counts).await;
    }

    /// Import `key`, whose match is stored with all it is going to get, when a
    /// person asked for the import, or, if `setting_counts`, when "Import
    /// automatically when identified" is on. Whether its run started on its
    /// own or a person asked for it does not matter.
    pub(crate) async fn import_when_identified(
        &self,
        key: &crate::CandidateKey,
        import_asked: bool,
        setting_counts: bool,
    ) {
        if !import_asked {
            if !setting_counts {
                return;
            }
            match bae_preferences::preferences(&self.services.store).await {
                Ok(prefs) if prefs.identification.import_when_identified => {}
                Ok(_) => return,
                // Nobody asked for this import, so the setting that decides
                // it failing to read is the candidate's failed import start.
                Err(error) => {
                    self.refused_automatic_start(key, &crate::ImportError::from(error)).await;
                    return;
                }
            }
        }
        match self.import_identified(key).await {
            Ok(crate::ImportStart::Queued { import_id }) => {
                info!("identification: importing {key} as {import_id} now that it is identified")
            }
            Ok(crate::ImportStart::WhenPickReady) => {
                info!(
                    "identification: {key} has another pick under way, which it imports once ready"
                )
            }
            Err(error) => {
                warn!(
                    "identification: the import of {key} once identified could not start: {error}"
                )
            }
        }
    }
}

#[cfg(test)]
#[path = "pick_cover_tests.rs"]
mod tests;
