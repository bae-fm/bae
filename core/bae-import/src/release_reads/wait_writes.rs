//! The waits on a busy MusicBrainz that a screen shows from a row of the
//! library: a release editor's save, for the people it creates, and the link
//! of a candidate to its album, for the releases it reads.

use super::undeleted_row::UndeletedRow;
use super::ReleaseReads;
use crate::{CandidateKey, ReleaseSaveWait};
use bae_catalogs::rate_limiter::CallWork;
use bae_store::DbError;
use std::future::Future;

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
        self.in_wait_row("delete a dropped save's wait", work, write, wait.stopped(), lookup).await
    }

    /// Run `reads`, whose catalog calls are part of `work`, for the link of
    /// `candidate_key` to its album. While MusicBrainz keeps one of them
    /// waiting by turning everyone away, the candidate's row says so.
    pub(crate) async fn during_album_link<T, E: From<DbError>>(
        &self,
        candidate_key: &CandidateKey,
        work: CallWork,
        reads: impl Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let write = {
            let (tables, candidate_key) = (self.tables.clone(), candidate_key.clone());
            move |waiting| {
                let (tables, candidate_key) = (tables.clone(), candidate_key.clone());
                async move { tables.set_album_link_waiting(&candidate_key, waiting).await }
            }
        };
        let never = std::future::pending();
        let read = self
            .in_wait_row("delete a dropped album link's wait", work, write, never, reads)
            .await?;
        read.expect("a link's reads are never stopped")
    }

    /// Run `asking`, whose catalog calls are part of `work`, until `stopped`
    /// resolves, which gives it up and returns `None`. While MusicBrainz keeps
    /// one of its calls waiting by turning everyone away, the row that
    /// `write(true)` writes says so, and `write(false)` deletes it.
    ///
    /// A failed write of the row gives `asking` up with its error. When the
    /// caller drops this mid-wait, a task deletes the row, reported under
    /// `task` if that fails.
    async fn in_wait_row<T, E: From<DbError>, Written>(
        &self,
        task: &'static str,
        work: CallWork,
        write: impl Fn(bool) -> Written,
        stopped: impl Future<Output = ()>,
        asking: impl Future<Output = T>,
    ) -> Result<Option<T>, E>
    where
        Written: Future<Output = Result<(), DbError>> + Send + 'static,
    {
        // The guard exists before the first write, so a drop during a write
        // deletes the row after that write commits.
        let mut row = UndeletedRow::new(self, task, write(false));
        let asking = self.catalogs.saying_musicbrainz_waits(work, asking, &write);
        let answered = tokio::select! {
            biased;
            () = stopped => None,
            answered = asking => Some(answered),
        };
        // The row is there when `asking` was given up or answered while it
        // waited.
        let may_stand = !matches!(answered, Some(Ok((_, false))));
        row.forget_delete();
        if may_stand {
            write(false).await?;
        }
        Ok(answered.transpose()?.map(|(answer, _)| answer))
    }
}
