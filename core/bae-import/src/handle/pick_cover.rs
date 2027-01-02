//! The cover of the pressing identification picked, fetched after the match is
//! stored, and what its end decides: whether the candidate is imported.

use super::*;
use crate::stored_end::store_end;
use crate::tables::{EndedPickCover, PickCoverEnd, PickCoverFetch, PickCoverFetched, PickPicture};
use bae_store::database_failure::{DatabaseFailure, FailedDatabaseCall as _};
use bae_store::DbError;
use tokio_util::sync::CancellationToken;

/// The fetch's download, as the report of its panic names it.
const FETCH_PICK_COVER: &str = "fetch the cover of an identification's pick";

/// The write of the fetch's end, as the report of its panic names it.
const STORE_PICK_COVER: &str = "store the cover of an identification's pick";

impl ImportServiceHandle {
    /// Fetch the cover of `fetch` from its catalog, write it into the
    /// candidate's draft, or the failure into its row, and import the candidate
    /// when that was asked or is automatic. An import waits for the row, so the
    /// fetch goes on until its end is stored. A decision about the candidate
    /// made meanwhile ends the fetch: nothing is written. `stop` gives the
    /// fetch up and leaves the cover to fetch.
    pub(crate) async fn fetch_pick_cover(&self, fetch: PickCoverFetch, stop: &CancellationToken) {
        let download =
            bae_util::task_failure::caught(FETCH_PICK_COVER, self.download_pick_cover(&fetch));
        let Some(downloaded) = stop.run_until_cancelled(download).await else {
            return;
        };
        let fetched = downloaded.unwrap_or_else(|panicked| self.panicked_fetch(panicked));
        let store = bae_util::task_failure::caught(
            STORE_PICK_COVER,
            self.store_pick_cover_end(&fetch, fetched, stop),
        );
        let ended = match store.await {
            Ok(ended) => ended,
            Err(panicked) => {
                let failed = self.panicked_fetch(panicked);
                self.store_pick_cover_end(&fetch, failed, stop).await
            }
        };
        self.services.pick_cover_stops.send_replace(());
        if let Some(ended) = ended {
            self.import_after_pick_cover(ended).await;
        }
    }

    /// Report the panic of a fetch, which is how the fetch ended.
    fn panicked_fetch(&self, panicked: bae_util::task_failure::Bug) -> PickCoverFetched {
        let panicked = self.services.diagnostics.panicked(panicked);
        PickCoverFetched::Failed {
            error: crate::ImportError::Internal { detail: panicked.to_string() }.ui_error(),
        }
    }

    async fn download_pick_cover(&self, fetch: &PickCoverFetch) -> PickCoverFetched {
        let steps = crate::CatalogApplySteps::unread();
        match self.first_picture(&fetch.pick.covers, &steps).await {
            Ok(Some((entry, fetched))) => {
                PickCoverFetched::Image(PickPicture { entry: entry.clone(), fetched })
            }
            Ok(None) => PickCoverFetched::Nothing,
            Err(error) => {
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
                PickCoverFetched::Failed { error: error.ui_error() }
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

    /// Store how `fetch` ended, once each fetch it replaced has ended, and
    /// return what that leaves to decide. `None` when a decision about the
    /// candidate ended the fetch or another replaced it, when its row can't be
    /// read, and when bae closes first.
    async fn store_pick_cover_end(
        &self,
        fetch: &PickCoverFetch,
        fetched: PickCoverFetched,
        stop: &CancellationToken,
    ) -> Option<EndedPickCover> {
        let mut stops = self.services.pick_cover_stops.subscribe();
        loop {
            stops.mark_unchanged();
            let end = store_end(
                &self.services.diagnostics,
                "Store how the fetch of a pick's cover ended",
                &fetch.pick.candidate_key,
                stop,
                || self.write_pick_cover_end(fetch, &fetched),
            )
            .await?;
            let PickCoverEnd::Stored { ended, dropped } = end else {
                #[cfg(test)]
                self.services.pick_cover_waits.send_modify(|waits| *waits += 1);
                stop.run_until_cancelled(stops.changed())
                    .await?
                    .expect("this holds the sender of the stops");
                continue;
            };
            if let Some(entry) = dropped {
                debug!(
                    "identification: the list of {}'s pick does not have the cover {entry:?} that \
                     a replaced fetch brought",
                    fetch.content_hash
                );
            }
            return ended;
        }
    }

    /// End the fetch `fetch_id` of a cover whose row can't be read, which no
    /// wait repairs: the candidate offers Import again, with the cover its
    /// draft has.
    pub(crate) async fn end_damaged_pick_cover(
        &self,
        content_hash: &str,
        fetch_id: &str,
        candidate_key: &crate::CandidateKey,
        stop: &CancellationToken,
    ) {
        store_end(
            &self.services.diagnostics,
            "End the fetch of a cover that can't be read",
            candidate_key,
            stop,
            || self.services.tables.end_damaged_pick_cover(content_hash, fetch_id),
        )
        .await;
    }

    /// Write how `fetch` ended, or end the fetch alone when its row can't be
    /// read, which no wait repairs.
    async fn write_pick_cover_end(
        &self,
        fetch: &PickCoverFetch,
        fetched: &PickCoverFetched,
    ) -> Result<PickCoverEnd, DbError> {
        let error = match self.write_fetched_pick_cover(fetch, fetched).await {
            Err(error) if error.database_failure() == DatabaseFailure::Damaged => error,
            end => return end,
        };
        let (content_hash, fetch_id) = (&fetch.content_hash, &fetch.pick.fetch_id);
        self.services.tables.end_damaged_pick_cover(content_hash, fetch_id).await?;
        self.report_cover_failure(fetch, &error.into());
        Ok(PickCoverEnd::Stored { ended: None, dropped: None })
    }

    /// Write what `fetch` brought. A picture that can't be written is stored as
    /// the fetch's failure.
    async fn write_fetched_pick_cover(
        &self,
        fetch: &PickCoverFetch,
        fetched: &PickCoverFetched,
    ) -> Result<PickCoverEnd, DbError> {
        let _commit = self.services.folder_state_commit.lock("store a pick's cover").await;
        let tables = &self.services.tables;
        let (content_hash, fetch_id) = (&fetch.content_hash, &fetch.pick.fetch_id);
        let error = match tables.end_pick_cover_fetch(content_hash, fetch_id, fetched.clone()).await
        {
            Err(error) if matches!(fetched, PickCoverFetched::Image(_)) => {
                crate::ImportError::from(error)
            }
            end => return end,
        };
        let failed = PickCoverFetched::Failed { error: error.ui_error() };
        let end = tables.end_pick_cover_fetch(content_hash, fetch_id, failed).await?;
        self.report_cover_failure(fetch, &error);
        Ok(end)
    }

    /// Ask for the candidate at `candidate_key` to be imported once the fetch
    /// of its pick's cover ends; `false`, asking nothing, when none is to fetch.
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

    /// Store that the candidate's failed cover is to fetch again, for the queue
    /// to fetch; `false` when it has no failed cover. Refused for a candidate
    /// an import has claimed or imported.
    pub(crate) async fn retry_pick_cover(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<bool, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            let _commit = this.services.folder_state_commit.lock("retry a pick's cover").await;
            let candidate = this.editable_candidate(&candidate_key).await?.candidate;
            let retried = this
                .services
                .tables
                .retry_pick_cover(
                    &candidate.files.content_hash(),
                    &candidate_key,
                    this.services.ids.new_id().to_string(),
                )
                .await?;
            Ok(retried.is_some())
        })
        .await
    }

    /// Decide on the import of a candidate whose pick's cover fetch ended. A
    /// fetch that may start no automatic import imports only when a person
    /// asked for the import while it ran.
    pub(crate) async fn import_after_pick_cover(&self, ended: EndedPickCover) {
        self.import_when_identified(
            &ended.candidate_key,
            ended.import_asked,
            ended.automatic_import,
        )
        .await;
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
