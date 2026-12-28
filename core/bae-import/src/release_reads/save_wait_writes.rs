//! The wait a release editor's save makes on the catalogs for the people it
//! creates: the row that says MusicBrainz is busy, and the person's stop.

use super::undeleted_row::UndeletedRow;
use super::ReleaseReads;
use crate::ReleaseSaveWait;
use bae_catalogs::rate_limiter::CallWork;
use bae_store::DbError;
use std::future::Future;

impl ReleaseReads {
    /// Run `lookup`, whose catalog calls are part of `work`, for the save
    /// `wait` follows, or one nothing shows. While MusicBrainz keeps one of
    /// them waiting by turning everyone away, the save's row says so. `None`
    /// when `wait` stops the save first, which gives `lookup` up.
    ///
    /// A failed write of the row gives the lookup up with its error. When the
    /// caller drops this mid-wait, a task deletes the row.
    pub(crate) async fn during_save_lookup<T, E: From<DbError>>(
        &self,
        wait: Option<&ReleaseSaveWait>,
        work: CallWork,
        lookup: impl Future<Output = T>,
    ) -> Result<Option<T>, E> {
        let Some(wait) = wait else {
            return Ok(Some(lookup.await));
        };
        let save = wait.id();
        // The guard exists before the first write, so a drop during a write
        // deletes the row after that write commits.
        let delete = {
            let (tables, save) = (self.tables.clone(), save.clone());
            async move { tables.set_release_save_waiting(&save, false).await }
        };
        let mut row = UndeletedRow::new(self, "delete a dropped save's wait", delete);
        let asking = self.catalogs.saying_musicbrainz_waits(work, lookup, |waiting| {
            self.tables.set_release_save_waiting(save, waiting)
        });
        let answered = tokio::select! {
            biased;
            () = wait.stopped() => None,
            answered = asking => Some(answered),
        };
        // The row is there when the lookup was given up or answered while it
        // waited.
        let may_stand = !matches!(answered, Some(Ok((_, false))));
        row.forget_delete();
        if may_stand {
            self.tables.set_release_save_waiting(save, false).await?;
        }
        Ok(answered.transpose()?.map(|(looked_up, _)| looked_up))
    }
}
