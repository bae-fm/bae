//! The waits on a busy MusicBrainz that a screen shows from a row of the
//! library: a release editor's save, for the people it creates, and the link
//! of a candidate to its album, for the releases it reads.

use super::undeleted_row::UndeletedRow;
use super::ReleaseReads;
use crate::{CandidateKey, ReleaseSaveWait};
use bae_catalogs::rate_limiter::CallWork;
use bae_store::DbError;
use std::collections::{BTreeSet, HashMap};
use std::future::Future;
use std::sync::Arc;

/// The links to an album that MusicBrainz keeps waiting now, by candidate,
/// each named by the work its release reads are.
pub(super) type WaitingLinks = Arc<tokio::sync::Mutex<HashMap<CandidateKey, BTreeSet<CallWork>>>>;

impl ReleaseReads {
    /// Run `lookup`, whose catalog calls are part of `work`, for the save
    /// `wait` follows, or one nothing shows. While MusicBrainz keeps one of
    /// them waiting by turning everyone away, the save's row says so. `None`
    /// when `wait` stops the save first, which gives `lookup` up.
    pub(crate) async fn during_save_lookup<T, E: From<DbError>>(
        &self,
        wait: Option<&ReleaseSaveWait>,
        work: CallWork,
        lookup: impl Future<Output = T>,
    ) -> Result<Option<T>, E> {
        let Some(wait) = wait else {
            return Ok(Some(lookup.await));
        };
        let write = {
            let (tables, save) = (self.tables.clone(), wait.id().clone());
            move |waiting| {
                let (tables, save) = (tables.clone(), save.clone());
                async move { tables.set_release_save_waiting(&save, waiting).await }
            }
        };
        // The stop is part of what waits, so that MusicBrainz's wait is said
        // and unsaid around it. The lookup is boxed to keep the poll frames of
        // what wraps it small.
        let lookup = Box::pin(lookup);
        let stoppable = async {
            tokio::select! {
                biased;
                () = wait.stopped() => None,
                looked_up = lookup => Some(looked_up),
            }
        };
        Box::pin(self.in_wait_row("delete a dropped save's wait", work, write, stoppable)).await
    }

    /// Run `reads`, whose catalog calls are part of `work`, for a link of
    /// `candidate_key` to its album. While MusicBrainz keeps a link of the
    /// candidate waiting by turning everyone away, the candidate's row says so.
    pub(crate) async fn during_album_link<T, E: From<DbError>>(
        &self,
        candidate_key: &CandidateKey,
        work: CallWork,
        reads: impl Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let write = {
            let (tables, links) = (self.tables.clone(), self.waiting_links.clone());
            let candidate_key = candidate_key.clone();
            move |waiting| {
                let (tables, links) = (tables.clone(), links.clone());
                let candidate_key = candidate_key.clone();
                async move {
                    // Held over the write, so that the row's writes run in
                    // the order of the changes they state.
                    let mut links = links.lock().await;
                    let waits = links.entry(candidate_key.clone()).or_default();
                    if waiting {
                        waits.insert(work);
                    } else {
                        waits.remove(&work);
                    }
                    let any = !waits.is_empty();
                    if !any {
                        links.remove(&candidate_key);
                    }
                    tables.set_album_link_waiting(&candidate_key, any).await
                }
            }
        };
        self.in_wait_row::<_, E, _>("delete a dropped album link's wait", work, write, reads)
            .await?
    }

    /// Run `asking`, whose catalog calls are part of `work`. While MusicBrainz
    /// keeps one of them waiting by turning everyone away, `write(true)` says
    /// so in a row, and `write(false)` says that it waits no more, also as
    /// `asking` answers: each link's last write then states the row anew.
    ///
    /// A failed write of the row gives `asking` up with its error. A task
    /// makes the last write of a call that leaves it unmade: one that failed,
    /// or one whose caller dropped this, reported under `task` if it fails.
    async fn in_wait_row<T, E: From<DbError>, Written>(
        &self,
        task: &'static str,
        work: CallWork,
        write: impl Fn(bool) -> Written,
        asking: impl Future<Output = T>,
    ) -> Result<T, E>
    where
        Written: Future<Output = Result<(), DbError>> + Send + 'static,
    {
        // The guard exists before the first write, so a drop during a write
        // makes the last one after that write commits.
        let mut row = UndeletedRow::new(self, task, write(false));
        let answered: Result<(T, bool), DbError> =
            self.catalogs.saying_musicbrainz_waits(work, asking, &write).await;
        write(false).await?;
        row.forget_delete();
        Ok(answered?.0)
    }
}
