//! The tasks an owner runs on its runtime until they end or it closes, each
//! one's panic reported, and the close that ends them and waits for each to
//! be gone.

use std::future::Future;
use std::sync::{Arc, Mutex};

use bae_util::task_failure::{caught, Bug};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::Diagnostics;

/// Work asked of an owner after it closed; nothing of it started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} cannot start: the library is closed")]
pub struct TasksClosed(pub &'static str);

/// An owner's tasks, and the signal that ends them and the reads it made
/// cancellable. Clones share the tasks.
#[derive(Clone)]
pub struct OwnedTasks {
    tracker: TaskTracker,
    closing: CancellationToken,
    closed: Arc<Mutex<bool>>,
    diagnostics: Diagnostics,
    runtime: tokio::runtime::Handle,
}

impl OwnedTasks {
    /// Tasks on `runtime`, each panic reported to `diagnostics`, that
    /// `closing` ends with the reads they made.
    pub fn new(
        diagnostics: Diagnostics,
        runtime: tokio::runtime::Handle,
        closing: CancellationToken,
    ) -> Self {
        Self {
            tracker: TaskTracker::new(),
            closing,
            closed: Default::default(),
            diagnostics,
            runtime,
        }
    }

    /// The signal closing sends, which a read that ends with the owner
    /// takes a child of.
    pub fn closing(&self) -> &CancellationToken {
        &self.closing
    }

    /// Run `task` until it ends or the owner closes. Nothing awaits it, so a
    /// panic in it is reported as a bug here, and `on_panic` then ends what
    /// the task served, so its reader sees it end. An owner that has closed
    /// starts nothing and says so to the caller.
    pub fn spawn_supervised<F>(
        &self,
        task_name: &'static str,
        task: F,
        on_panic: impl FnOnce(Bug) + Send + 'static,
    ) -> Result<(), TasksClosed>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let closed = self.closed.lock().unwrap();
        if *closed {
            return Err(TasksClosed(task_name));
        }
        let closing = self.closing.clone();
        let task = self.diagnostics.spawn_reported(
            &self.runtime,
            task_name,
            async move {
                tokio::select! {
                    () = closing.cancelled() => {}
                    () = task => {}
                }
            },
            on_panic,
        );
        #[expect(
            clippy::disallowed_methods,
            reason = "the tracked work is a reported task's end, and closing waits for the tracker"
        )]
        self.tracker.spawn_on(task.ended(), &self.runtime);
        Ok(())
    }

    /// Start the work `operation` makes, handed a token of its own that
    /// closing cancels, and run it to its end even when its caller stops
    /// waiting; `end` takes how it ended, on the same task: its value, or
    /// the panic caught in it, which the panic hook reported. The caller awaits the returned join for what
    /// `end` gave. An owner that has closed starts nothing and says so.
    pub fn spawn_tracked<T, U, Fut>(
        &self,
        name: &'static str,
        operation: impl FnOnce(CancellationToken) -> Fut,
        end: impl FnOnce(Result<T, Bug>) -> U + Send + 'static,
    ) -> Result<tokio::task::JoinHandle<U>, TasksClosed>
    where
        T: Send + 'static,
        U: Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let closed = self.closed.lock().unwrap();
        if *closed {
            return Err(TasksClosed(name));
        }
        let stop = CancellationToken::new();
        let work = operation(stop.clone());
        let closing = self.closing.clone();
        let diagnostics = self.diagnostics.clone();
        #[expect(
            clippy::disallowed_methods,
            reason = "the work runs under caught and the caller awaits its join, and closing waits for the tracker"
        )]
        Ok(self.tracker.spawn_on(
            async move {
                let work = caught(name, work);
                tokio::pin!(work);
                let caught = tokio::select! {
                    biased;
                    caught = &mut work => caught,
                    () = closing.cancelled() => {
                        stop.cancel();
                        work.await
                    }
                };
                end(caught.map_err(|bug| diagnostics.panicked(bug)))
            },
            &self.runtime,
        ))
    }

    /// End every task and wait for each to be gone, with whatever it held.
    pub async fn close(&self) {
        {
            let mut closed = self.closed.lock().unwrap();
            *closed = true;
            self.closing.cancel();
            self.tracker.close();
        }
        self.tracker.wait().await;
    }
}

#[cfg(test)]
#[path = "owned_tasks_tests.rs"]
mod tests;
