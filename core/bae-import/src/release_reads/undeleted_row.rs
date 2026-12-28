//! A row that says what running work waits on, until the work deletes it.

use super::ReleaseReads;
use bae_store::DbError;
use std::future::Future;
use std::pin::Pin;

/// The delete of a row.
type Delete = Pin<Box<dyn Future<Output = Result<(), DbError>> + Send>>;

/// A row that its work has not deleted yet. When the work is dropped first, a
/// task deletes the row.
pub(super) struct UndeletedRow<'a> {
    reads: &'a ReleaseReads,
    /// The task's name, which a failed delete is reported under.
    task: &'static str,
    /// `None` once the work deletes the row itself.
    delete: Option<Delete>,
}

impl<'a> UndeletedRow<'a> {
    /// Guard the row that `delete` deletes; `delete` runs only if this drops
    /// before [`Self::forget_delete`].
    pub(super) fn new(
        reads: &'a ReleaseReads,
        task: &'static str,
        delete: impl Future<Output = Result<(), DbError>> + Send + 'static,
    ) -> Self {
        Self { reads, task, delete: Some(Box::pin(delete)) }
    }

    /// The work deletes the row itself, or the row was never written: nothing
    /// is left for a drop to delete.
    pub(super) fn forget_delete(&mut self) {
        self.delete = None;
    }
}

impl Drop for UndeletedRow<'_> {
    fn drop(&mut self) {
        let Some(delete) = self.delete.take() else {
            return;
        };
        let diagnostics = self.reads.diagnostics.clone();
        let task = self.task;
        // No caller waits on the delete, so the panic callback has no
        // waiter to fail and does nothing; the panic hook reports the panic.
        let started = self.reads.tasks.spawn_to_end(
            task,
            async move {
                if let Err(error) = delete.await {
                    diagnostics.report_bug(task, &error);
                }
            },
            |_panic| {},
        );
        // The service stopped, so the library is closing: the next open
        // empties the rows.
        if let Err(closed) = started {
            tracing::debug!("{closed}");
        }
    }
}
