//! The waits on a busy MusicBrainz that a screen shows from a row of the
//! library: a release editor's save, for the people it creates, and the link
//! of a candidate to its album, for the releases it reads.

use super::undeleted_row::UndeletedRow;
use super::ReleaseReads;
use crate::{CandidateKey, ReleaseSaveWait};
use bae_catalogs::rate_limiter::CallWork;
use bae_import_tables::album_link_waits::AlbumLinkWaitId;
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

    /// Run `reads`, whose catalog calls are part of `work`, for the link `link`
    /// of `candidate_key` to its album. While MusicBrainz keeps one of them
    /// waiting by turning everyone away, the link's row says so.
    pub(crate) async fn during_album_link<T, E: From<DbError>>(
        &self,
        link: AlbumLinkWaitId,
        candidate_key: &CandidateKey,
        work: CallWork,
        reads: impl Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let write = {
            let (tables, candidate_key) = (self.tables.clone(), candidate_key.clone());
            move |waiting| {
                let (tables, link, candidate_key) =
                    (tables.clone(), link.clone(), candidate_key.clone());
                async move { tables.set_album_link_waiting(&link, &candidate_key, waiting).await }
            }
        };
        self.in_wait_row::<_, E, _>("delete a dropped album link's wait", work, write, reads)
            .await?
    }

    /// Run `asking`, whose catalog calls are part of `work`. While MusicBrainz
    /// keeps one of them waiting by turning everyone away, the row that
    /// `write(true)` writes says so, and `write(false)` deletes it.
    ///
    /// A failed write of the row gives `asking` up with its error. A task
    /// deletes a row that the call leaves: one whose delete failed, or one
    /// written before the caller dropped this, reported under `task` if the
    /// delete fails.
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
        // deletes the row after that write commits.
        let mut row = UndeletedRow::new(self, task, write(false));
        let answered: Result<(T, bool), DbError> =
            self.catalogs.saying_musicbrainz_waits(work, asking, &write).await;
        // The row is there when `asking` answered while it waited, or a write
        // of it failed.
        if !matches!(answered, Ok((_, false))) {
            write(false).await?;
        }
        row.forget_delete();
        Ok(answered?.0)
    }
}
