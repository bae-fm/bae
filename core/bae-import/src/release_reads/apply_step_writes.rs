//! The writes of each shown apply's step to the apply's row.

use super::ReleaseReads;
use crate::apply_steps::StepsWritten;
use crate::{CatalogApplyId, CatalogApplyStep, CatalogApplySteps};
use bae_catalogs::rate_limiter::CallWork;
use bae_store::DbError;
#[cfg(any(test, feature = "test-utils"))]
use std::sync::Arc;

impl ReleaseReads {
    /// Run `work` while its apply's row holds `step`, when `steps` names a
    /// row. The row is written before `work` starts, replacing any step it
    /// holds, and deleted once `work` ends. When the caller drops this
    /// mid-step, a task deletes the row.
    ///
    /// A failed write of the row is a failed local write, and fails the
    /// apply with its error: a failed start before `work` runs, a failed
    /// delete in place of what `work` returned.
    ///
    /// `work` is awaited at one place only: each place a future is awaited
    /// holds a copy of it in this future.
    pub(crate) async fn during<T, E: From<DbError>>(
        &self,
        steps: &CatalogApplySteps,
        step: CatalogApplyStep,
        work: impl std::future::Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let started = self.start(steps, step).await?;
        let done = work.await;
        started.end().await?;
        done
    }

    /// [`Self::during`] for a read whose catalog calls are part of `work`.
    /// While MusicBrainz keeps one of them waiting by turning everyone away,
    /// the apply stands at [`CatalogApplyStep::MusicBrainzBusy`], and at
    /// `step` again once it answers. A failed write of either gives the read
    /// up.
    pub(super) async fn during_read<T, E: From<DbError>>(
        &self,
        steps: &CatalogApplySteps,
        step: CatalogApplyStep,
        work: CallWork,
        read: impl std::future::Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        let asking = self.catalogs.saying_musicbrainz_waits(work, read, |busy| {
            self.stand(steps, if busy { CatalogApplyStep::MusicBrainzBusy } else { step })
        });
        let said = async { asking.await.map_err(E::from).and_then(|(read, _)| read) };
        self.during(steps, step, said).await
    }

    /// Tell `step` where `steps` go, in place of the step a running work
    /// stands at.
    async fn stand(
        &self,
        steps: &CatalogApplySteps,
        step: CatalogApplyStep,
    ) -> Result<(), DbError> {
        match &steps.written {
            StepsWritten::Unread => Ok(()),
            StepsWritten::Row(apply) => self.tables.start_catalog_apply_step(apply, step).await,
            #[cfg(any(test, feature = "test-utils"))]
            StepsWritten::Recorded(record) => {
                record(Some(step));
                Ok(())
            }
        }
    }

    /// Tell `step` where `steps` go, as its work starts.
    async fn start<'a>(
        &'a self,
        steps: &'a CatalogApplySteps,
        step: CatalogApplyStep,
    ) -> Result<StartedStep<'a>, DbError> {
        match &steps.written {
            StepsWritten::Unread => Ok(StartedStep::Unread),
            StepsWritten::Row(apply) => {
                // The guard exists before the write starts, so a drop during
                // the write deletes the row after the write commits: coven
                // commits a write whose caller is gone, and runs the
                // library's writes in the order the callers asked for them.
                let mut running = RunningStep { reads: self, apply, ended: false };
                if let Err(error) = self.tables.start_catalog_apply_step(apply, step).await {
                    // The failed write rolled back, so the row holds no step.
                    running.ended = true;
                    return Err(error);
                }
                Ok(StartedStep::Row(running))
            }
            #[cfg(any(test, feature = "test-utils"))]
            StepsWritten::Recorded(record) => {
                record(Some(step));
                Ok(StartedStep::Recorded(record))
            }
        }
    }
}

/// A step [`ReleaseReads::start`] told where the apply's steps go, which its
/// end tells there too.
enum StartedStep<'a> {
    Unread,
    Row(RunningStep<'a>),
    #[cfg(any(test, feature = "test-utils"))]
    Recorded(&'a Arc<dyn Fn(Option<CatalogApplyStep>) + Send + Sync>),
}

impl StartedStep<'_> {
    /// Tell that the step's work ended.
    async fn end(self) -> Result<(), DbError> {
        match self {
            StartedStep::Unread => Ok(()),
            StartedStep::Row(mut running) => {
                // Coven commits the delete even when the caller drops this
                // while it waits, so the guard has nothing left to delete.
                running.ended = true;
                running.reads.tables.end_catalog_apply_step(running.apply).await
            }
            #[cfg(any(test, feature = "test-utils"))]
            StartedStep::Recorded(record) => {
                record(None);
                Ok(())
            }
        }
    }
}

/// A step whose row the apply has not deleted yet.
struct RunningStep<'a> {
    reads: &'a ReleaseReads,
    apply: &'a CatalogApplyId,
    ended: bool,
}

impl Drop for RunningStep<'_> {
    fn drop(&mut self) {
        if self.ended {
            return;
        }
        let tables = self.reads.tables.clone();
        let diagnostics = self.reads.diagnostics.clone();
        let apply = self.apply.clone();
        // No caller waits on the delete, so the panic callback has no
        // waiter to fail and does nothing; the panic hook reports the panic.
        let started = self.reads.tasks.spawn_to_end(
            "delete a dropped apply's step",
            async move {
                if let Err(error) = tables.end_catalog_apply_step(&apply).await {
                    diagnostics.report_bug("delete a dropped apply's step", &error);
                }
            },
            |_panic| {},
        );
        // The service stopped, so the library is closing: the next open
        // empties every apply's step.
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
    }
}

#[cfg(test)]
#[path = "apply_step_writes_tests.rs"]
mod tests;
