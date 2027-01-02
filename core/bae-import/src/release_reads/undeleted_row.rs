//! A row that says what running work waits on, until the work deletes it.

use super::ReleaseReads;
use crate::stored_end::store_end;
use bae_store::DbError;
use std::future::Future;
use std::pin::Pin;

/// Deletes a row, each time it is called.
type Delete = Box<dyn FnMut() -> Pin<Box<dyn Future<Output = Result<(), DbError>> + Send>> + Send>;

/// A row that its work has not deleted yet. When the work is dropped first, or
/// could not delete the row, a task deletes it, and tries again until the store
/// takes that.
pub(super) struct UndeletedRow<'a> {
    reads: &'a ReleaseReads,
    /// The task's name, which a failed delete is reported under.
    task: &'static str,
    /// What the row is of, as the report names it.
    of: String,
    /// `None` once the work has deleted the row itself.
    delete: Option<Delete>,
}

impl<'a> UndeletedRow<'a> {
    /// Guard the row of `of` that `delete` deletes; `delete` runs only if this
    /// drops before [`Self::forget_delete`].
    pub(super) fn new<Deleted>(
        reads: &'a ReleaseReads,
        task: &'static str,
        of: String,
        mut delete: impl FnMut() -> Deleted + Send + 'static,
    ) -> Self
    where
        Deleted: Future<Output = Result<(), DbError>> + Send + 'static,
    {
        Self { reads, task, of, delete: Some(Box::new(move || Box::pin(delete()))) }
    }

    /// The work deleted the row itself, or the row was never written: nothing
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
        let (task, of) = (self.task, std::mem::take(&mut self.of));
        let closing = self.reads.tasks.stop_token();
        // No caller waits on the delete, so the panic callback has no
        // waiter to fail and does nothing; the panic hook reports the panic.
        let started = self.reads.tasks.spawn_to_end(
            task,
            async move {
                store_end(&diagnostics, task, &of, &closing, delete).await;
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
