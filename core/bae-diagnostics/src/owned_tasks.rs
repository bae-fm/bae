//! The tasks an owner runs on its runtime until they end or it closes, each
//! one's panic reported, and the close that ends them and waits for each to
//! be gone.

use std::future::Future;
use std::sync::{Arc, Mutex};

use bae_util::task_failure::{caught, Bug, TaskFailed};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::Diagnostics;

/// Work asked of an owner after it closed; nothing of it started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} cannot start: the library is closed")]
pub struct TasksClosed(pub &'static str);

crate::kind_only_error!(name TasksClosed);

/// Why tracked work gave its caller nothing: the owner had closed, so it
/// never started, or its runtime ended it before it finished.
#[derive(Debug, thiserror::Error)]
pub enum TrackedRunError {
    #[error(transparent)]
    Closed(#[from] TasksClosed),
    #[error(transparent)]
    Unfinished(#[from] TaskFailed),
}

/// An owner's tasks, and the signal that ends them. Clones share the tasks.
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
    /// `closing` ends.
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

    /// A token that closing the owner cancels, for work of the owner's that
    /// gives up one of its waits then. A caller may cancel it sooner.
    pub fn stop_token(&self) -> CancellationToken {
        self.closing.child_token()
    }

    /// Resolves once [`Self::close`] has cancelled every token of the set, for
    /// a test that holds a task's work until the owner's close has reached it.
    /// A [`Self::stop_token`] can be cancelled while others are still to be.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn cancelled(&self) {
        self.closing.cancelled().await;
    }

    /// Run `task` until it ends or the owner closes, which drops it where it
    /// stands. Nothing awaits it, so a panic in it is reported as a bug here,
    /// and `on_panic` then ends what the task served, so its reader sees it
    /// end. An owner that has closed starts nothing and says so to the caller.
    pub fn spawn_supervised<F>(
        &self,
        task_name: &'static str,
        task: F,
        on_panic: impl FnOnce(Bug) + Send + 'static,
    ) -> Result<(), TasksClosed>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let closing = self.closing.clone();
        self.spawn_to_end(
            task_name,
            async move {
                tokio::select! {
                    () = closing.cancelled() => {}
                    () = task => {}
                }
            },
            on_panic,
        )
    }

    /// [`Self::spawn_supervised`] for work that writes: closing waits for
    /// `task` to end and never drops it. The task takes a
    /// [`Self::stop_token`] to give up each of its waits that is not a write.
    pub fn spawn_to_end<F>(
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
        let task = self.diagnostics.spawn_reported(&self.runtime, task_name, task, on_panic);
        #[expect(
            clippy::disallowed_methods,
            reason = "the tracked work is a reported task's end, and closing waits for the tracker"
        )]
        self.tracker.spawn_on(task.ended(), &self.runtime);
        Ok(())
    }

    /// Run the work `operation` makes, handed a token of its own that
    /// closing cancels, to its end even when its caller stops waiting, and
    /// give the caller what `end` made of how it ended: its value, or the
    /// panic caught in it, which the panic hook reported. `end` runs on the
    /// work's task. An owner that has closed starts nothing and says so.
    pub async fn run_tracked<T, U, Fut>(
        &self,
        name: &'static str,
        operation: impl FnOnce(CancellationToken) -> Fut,
        end: impl FnOnce(Result<T, Bug>) -> U + Send + 'static,
    ) -> Result<U, TrackedRunError>
    where
        T: Send + 'static,
        U: Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
    {
        let task = {
            let closed = self.closed.lock().unwrap();
            if *closed {
                return Err(TasksClosed(name).into());
            }
            let stop = CancellationToken::new();
            let work = operation(stop.clone());
            let closing = self.closing.clone();
            let diagnostics = self.diagnostics.clone();
            #[expect(
                clippy::disallowed_methods,
                reason = "the work runs under caught and this call awaits its join, and closing waits for the tracker"
            )]
            self.tracker.spawn_on(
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
            )
        };
        // The task catches its work's panic and hands it to `end`, so its
        // join fails only as its runtime ends it.
        task.await.map_err(|error| self.diagnostics.bug(TaskFailed::of_join(name, error)).into())
    }

    /// [`Self::close`] without the wait, for an owner with more to stop before
    /// it waits: start nothing from here on, and cancel every task's waits.
    pub fn stop(&self) {
        let mut closed = self.closed.lock().unwrap();
        *closed = true;
        self.closing.cancel();
        self.tracker.close();
    }

    /// Cancel every task's waits and wait for each task to be gone, with
    /// whatever it held.
    pub async fn close(&self) {
        self.stop();
        self.tracker.wait().await;
    }
}

#[cfg(test)]
#[path = "owned_tasks_tests.rs"]
mod tests;
