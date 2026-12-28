//! The wait a release editor's save makes on the catalogs for the people it
//! creates: the row that says MusicBrainz is busy, and the person's stop.

use super::ReleaseReads;
use crate::{ReleaseSaveId, ReleaseSaveWait};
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
        let mut row = SaveWaitRow { reads: self, save, ended: false };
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
        row.ended = true;
        if may_stand {
            self.tables.set_release_save_waiting(save, false).await?;
        }
        Ok(answered.transpose()?.map(|(looked_up, _)| looked_up))
    }
}

/// A save's row that its save has not deleted yet.
struct SaveWaitRow<'a> {
    reads: &'a ReleaseReads,
    save: &'a ReleaseSaveId,
    ended: bool,
}

impl Drop for SaveWaitRow<'_> {
    fn drop(&mut self) {
        if self.ended {
            return;
        }
        let tables = self.reads.tables.clone();
        let diagnostics = self.reads.diagnostics.clone();
        let save = self.save.clone();
        // No caller waits on the delete, so the panic callback has no
        // waiter to fail and does nothing; the panic hook reports the panic.
        let started = self.reads.tasks.spawn_to_end(
            "delete a dropped save's wait",
            async move {
                if let Err(error) = tables.set_release_save_waiting(&save, false).await {
                    diagnostics.report_bug("delete a dropped save's wait", &error);
                }
            },
            |_panic| {},
        );
        // The service stopped, so the library is closing: the next open
        // empties every save's wait.
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
    }
}
