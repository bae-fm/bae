//! A live library read the run loop keeps pointed at what the service is
//! playing, and wakes on when the library changes what it reads.
//!
//! The loop hands it its request every turn, like the side-pause countdown
//! wait: an unchanged request keeps the query, a new one re-points it. The
//! query runs on a task of its own, so the loop's `select!` dropping the
//! branch never throws away a read in flight; the loop's only branch is a
//! channel receive.

use bae_store::live_results::{Counted, Handed};
use tracing::{debug, warn};

pub(super) struct LibraryFollow<Request, Value> {
    requests: coven::LiveQueryRequests<Request>,
    request: Request,
    reads: tokio::sync::mpsc::UnboundedReceiver<(Request, Counted<Value>)>,
    /// The part of the store's count of the value [`Self::next`] last
    /// returned, until the loop asks again, which it does once it has acted
    /// on the value.
    handed: Handed,
    task: bae_diagnostics::ReportedTask,
}

impl<Request, Value> LibraryFollow<Request, Value>
where
    Request: Clone + PartialEq + Send + Sync + std::fmt::Debug + 'static,
    Value: Clone + PartialEq + Send + 'static,
{
    /// Follow `query` on a task of its own. A read that fails is reported
    /// through `diagnostics` under `operation`, as `failed_read` says: playback
    /// learns that a track it holds was deleted only from these reads. While
    /// the store is open the follow keeps running, and the next change reads
    /// again. A failure because the store closed or because its handle failed
    /// ends the query, and the follow reads nothing more. A follow that panics
    /// is reported through `diagnostics` and reads nothing more either. Each
    /// run's result counts in `undelivered`, the count of the store the query
    /// reads, until the loop has acted on it and asks for the next.
    #[expect(
        clippy::disallowed_methods,
        reason = "the follow runs on the runtime its caller runs on, and the LibraryFollow that holds its task stops it"
    )]
    pub(super) fn new(
        query: coven::ReconfigurableLiveQuery<Request, Value, bae_store::DbError>,
        request: Request,
        operation: &'static str,
        diagnostics: &bae_diagnostics::Diagnostics,
        undelivered: bae_store::live_results::UndeliveredChanges,
    ) -> Self {
        let requests = query.requests();
        let mut query =
            bae_store::live_results::LiveResults::new(query, diagnostics.bug_sink(), undelivered);
        let (tx, reads) = tokio::sync::mpsc::unbounded_channel();
        let bugs = diagnostics.clone();
        let task = diagnostics.spawn_reported(
            &tokio::runtime::Handle::current(),
            "follow a library read for playback",
            async move {
                while let Some(counted) = query.next_counted().await {
                    let (event, count) = counted.into_parts();
                    let request = event.request.clone();
                    match event.result {
                        Ok(value) => {
                            if tx.send((request, Counted::new(value, count))).is_err() {
                                return;
                            }
                        }
                        Err(error) => failed_read(&bugs, operation, &request, &error),
                    }
                }
            },
            // Its sender went with the task, so `next` waits as it does for a
            // closed store: the service plays on without the follow.
            |_| {},
        );
        Self { requests, request, reads, handed: Handed::default(), task }
    }

    /// Point the read at `request`, unless it already reads it. A follow
    /// whose query ended, once its store closed or its handle failed, reads
    /// nothing more, for this request or any later one.
    pub(super) fn follow(&mut self, request: Request) {
        if request != self.request {
            if self.requests.set(request.clone()).is_err() {
                warn!("the follow's query has ended; {request:?} is not read");
            }
            self.request = request;
        }
    }

    /// The next value read for the current request. Reads that answer an
    /// earlier request are skipped.
    pub(super) async fn next(&mut self) -> (Request, Value) {
        self.handed.asks_again();
        loop {
            let Some((request, read)) = self.reads.recv().await else {
                return std::future::pending().await;
            };
            if request == self.request {
                return (request, self.handed.hold(read));
            }
        }
    }
}

/// Say that the read for `request` failed with `error`. A failed
/// read is a bug, reported under `operation`, but for two failures that are
/// not this read's: the store closing, which ends the follow and playback
/// with it, and the store failing on an earlier bug, which coven reported as
/// it happened and now repeats to every call as `StoreFailed`. A run that
/// panicked carries its bug, which is reported as the panic it is.
fn failed_read(
    bugs: &bae_diagnostics::Diagnostics,
    operation: &'static str,
    request: &impl std::fmt::Debug,
    error: &bae_store::DbError,
) {
    let coven_database_error = match error {
        bae_store::DbError::Coven(error) => match error.as_ref() {
            coven::CovenError::Database(error) => Some(error),
            _ => None,
        },
        _ => None,
    };
    match coven_database_error {
        Some(coven::DbError::StoreClosed) => {
            debug!(operation, "The store closed and ended the playback query");
        }
        Some(coven::DbError::StoreFailed(bug)) => {
            warn!(operation, "The store failed and ended the playback query: {bug}");
        }
        _ => match coven::task::CarriesBug::bug(error) {
            Some(bug) => {
                bugs.panicked(bug.clone());
            }
            None => bugs.report_bug_logged_as(
                operation,
                &format_args!("reading for {request:?} failed: {error}"),
                &bae_diagnostics::ErrorFields::of(error),
            ),
        },
    }
}

impl<Request, Value> Drop for LibraryFollow<Request, Value> {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[cfg(test)]
#[path = "library_follow_tests.rs"]
mod tests;
