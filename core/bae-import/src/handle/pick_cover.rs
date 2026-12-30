//! The cover of the pressing identification picked, fetched after the match is
//! stored, and what its end decides: whether the candidate is imported.

use super::*;
use crate::cover_art::PreparedCover;
use crate::tables::{EndedPickCover, PickCoverFetch, PickCoverFetched};
use tokio_util::sync::CancellationToken;

/// The fetch's download, as the report of its panic names it.
const FETCH_PICK_COVER: &str = "fetch the cover of an identification's pick";

impl ImportServiceHandle {
    /// Fetch `fetch`'s cover from its catalog, write it into the candidate's
    /// draft, or the failure into its record, and import the candidate when
    /// that was asked or is automatic. A decision about the candidate made
    /// meanwhile ends the fetch: nothing is written. `stop` gives the download
    /// up and leaves the cover to fetch.
    pub(crate) async fn fetch_pick_cover(&self, fetch: PickCoverFetch, stop: &CancellationToken) {
        let download =
            bae_util::task_failure::caught(FETCH_PICK_COVER, self.download_pick_cover(&fetch));
        let Some(downloaded) = stop.run_until_cancelled(download).await else {
            return;
        };
        let fetched = downloaded.unwrap_or_else(|panicked| {
            let panicked = self.services.diagnostics.panicked(panicked);
            PickCoverFetched::Failed(
                crate::ImportError::Internal { detail: panicked.to_string() }.ui_error(),
            )
        });
        self.end_pick_cover_fetch(&fetch, fetched).await;
    }

    async fn download_pick_cover(&self, fetch: &PickCoverFetch) -> PickCoverFetched {
        let cover = &fetch.pick.cover;
        match self.services.remote_images.fetch(&cover.image.url).await {
            Ok(Some(fetched)) => PickCoverFetched::Image(PreparedCover::Remote {
                image: cover.image.clone(),
                source: cover.source.catalog(),
                fetched,
            }),
            Ok(None) => PickCoverFetched::Nothing,
            Err(error) => {
                let error = crate::ImportError::from(error);
                warn!(
                    "identification: could not fetch the cover of {}: {error}",
                    fetch.pick.candidate_key
                );
                self.report_own_cover_failure(fetch, &error);
                PickCoverFetched::Failed(error.ui_error())
            }
        }
    }

    /// Report `error` as a bug unless it is the catalog's: no answer, or one
    /// that is not a usable image.
    fn report_own_cover_failure(&self, fetch: &PickCoverFetch, error: &crate::ImportError) {
        use bae_diagnostics::UiErrorCategory as Category;
        match error.category() {
            Category::CatalogLookupFailed { .. } | Category::CatalogAnswerUnreadable { .. } => {}
            _ => self.services.diagnostics.report_failure_as(
                "Keep the cover of an identification's pick",
                error,
                &format_args!(
                    "{}: {}",
                    fetch.pick.candidate_key,
                    bae_util::error_text::CauseChain(error)
                ),
            ),
        }
    }

    /// Store how `fetch` ended and decide on the import. A picture that cannot
    /// be written is stored as the fetch's failure.
    async fn end_pick_cover_fetch(&self, fetch: &PickCoverFetch, fetched: PickCoverFetched) {
        let ended = {
            let _commit = self.services.folder_state_commit.lock("store a pick's cover").await;
            match self.write_pick_cover_end(fetch, fetched).await {
                Ok(ended) => Ok(ended),
                Err(error) => {
                    self.report_own_cover_failure(fetch, &error);
                    self.write_pick_cover_end(fetch, PickCoverFetched::Failed(error.ui_error()))
                        .await
                }
            }
        };
        match ended {
            Ok(Some(ended)) => self.import_after_pick_cover(ended).await,
            // A decision about the candidate ended the fetch.
            Ok(None) => {}
            // The record stays to fetch, and the next library to open fetches
            // it again.
            Err(error) => self.report_own_cover_failure(fetch, &error),
        }
    }

    async fn write_pick_cover_end(
        &self,
        fetch: &PickCoverFetch,
        fetched: PickCoverFetched,
    ) -> Result<Option<EndedPickCover>, crate::ImportError> {
        Ok(self
            .services
            .tables
            .end_pick_cover_fetch(&fetch.content_hash, &fetch.pick.fetch_id, fetched)
            .await?)
    }

    /// Store that the candidate's failed cover is to fetch again, and return
    /// the fetch; `None` when it has no failed cover.
    pub(crate) async fn retry_pick_cover(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<Option<PickCoverFetch>, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            let candidate = this.require_release_candidate(&candidate_key).await?;
            let _commit = this.services.folder_state_commit.lock("retry a pick's cover").await;
            Ok(this
                .services
                .tables
                .retry_pick_cover(
                    &candidate.files.content_hash(),
                    &candidate_key,
                    this.services.ids.new_id().to_string(),
                )
                .await?)
        })
        .await
    }

    /// Decide on the import of a candidate whose pick's cover fetch ended. A
    /// retried fetch imports only when a person asked for the import while it
    /// ran.
    pub(crate) async fn import_after_pick_cover(&self, ended: EndedPickCover) {
        self.import_when_identified(&ended.candidate_key, ended.import_asked, !ended.retried).await;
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
