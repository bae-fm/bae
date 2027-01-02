//! The wait on a busy MusicBrainz that a screen shows from a row of the
//! library: the link of a candidate to its album, for the releases it
//! reads.

use super::undeleted_row::UndeletedRow;
use super::ReleaseReads;
use crate::CandidateKey;
use bae_catalogs::rate_limiter::CallWork;
use bae_store::DbError;
use std::future::Future;

impl ReleaseReads {
    /// Run `reads`, whose catalog calls are part of `work`, for a link of
    /// `candidate_key` to its album. While MusicBrainz keeps the link waiting
    /// by turning everyone away, a row of its own says so.
    ///
    /// A failed write of the row gives `reads` up with its error. A task
    /// deletes the row of a link that leaves it undeleted: one whose delete
    /// failed, or one whose caller dropped this.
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
                async move {
                    tables.set_album_link_waiting(&candidate_key, work.number(), waiting).await
                }
            }
        };
        let delete = {
            let write = write.clone();
            move || write(false)
        };
        // The guard exists before the first write, so a drop during a write
        // deletes the row after that write commits.
        let task = "delete an album link's wait";
        let mut row = UndeletedRow::new(self, task, candidate_key.to_string(), delete);
        let answered: Result<(Result<T, E>, bool), DbError> =
            self.catalogs.saying_musicbrainz_waits(work, reads, &write).await;
        write(false).await?;
        row.forget_delete();
        answered?.0
    }
}

#[cfg(test)]
#[path = "wait_writes_tests.rs"]
mod tests;
