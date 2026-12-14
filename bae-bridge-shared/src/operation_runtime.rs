use std::future::Future;

use bae_diagnostics::Diagnostics;
use bae_store::live_query::{ReadCount, UndeliveredChanges};
use bae_util::task_failure::{caught, joined, Bug, TaskFailed};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::BridgeError;

/// Schedule an operation builder, named `operation`, on its owning runtime.
/// The outer async block is constructed on the caller, but `build` is not
/// invoked until a runtime worker polls it. The operation runs under a catch
/// of its panic, so the join hands the panic back as a `Bug` naming where it
/// began (`joined`).
pub(crate) fn spawn<T, Build, Fut>(
    runtime: &Handle,
    operation: &'static str,
    build: Build,
) -> JoinHandle<Result<T, Bug>>
where
    T: Send + 'static,
    Build: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    #[expect(
        clippy::disallowed_methods,
        reason = "its callers join the task at once and hand its panic to Diagnostics::bug"
    )]
    runtime.spawn(caught(operation, async move { build().await }))
}

/// The runtime the bridge's operations run on, and where a panic in one is
/// reported. A panicked operation is a bug: it is reported to the crash
/// reporter and fails with an internal error, the "Something went wrong" its
/// caller shows.
#[derive(Clone)]
pub struct OperationRuntime {
    runtime: Handle,
    diagnostics: Diagnostics,
    /// The open library's count of changes on their way, which its
    /// [`Self::call`]s are part of; `None` while no library is open.
    calls: Option<UndeliveredChanges>,
}

impl OperationRuntime {
    pub fn new(runtime: Handle, diagnostics: Diagnostics) -> Self {
        Self { runtime, diagnostics, calls: None }
    }

    /// This runtime with each [`Self::call`] counted in `changes`.
    pub fn counting_calls(mut self, changes: UndeliveredChanges) -> Self {
        self.calls = Some(changes);
        self
    }

    /// The share of the open library's count of a stream whose values the
    /// app pulls; `None` while no library is open.
    pub(crate) fn screen_read(&self) -> Option<ReadCount> {
        self.calls.as_ref().map(|changes| {
            let read = changes.read(None);
            read.hand_to_app();
            read
        })
    }

    /// [`Self::run`] for one call of the app's that returns once its work is
    /// done, as a save or a single read does, and not one that waits for
    /// something to happen, such as a read's next value. In debug builds it
    /// counts as a change on its way from now until it returns: a write's
    /// rows reach no live query before it commits.
    pub async fn call<T, Build, Fut>(
        self,
        operation: &'static str,
        build: Build,
    ) -> Result<T, BridgeError>
    where
        T: Send + 'static,
        Build: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, BridgeError>> + Send + 'static,
    {
        let _counted = self.calls.as_ref().map(UndeliveredChanges::start);
        self.run(operation, build).await
    }

    /// Run a fallible operation on its owning runtime. Dropping the returned
    /// future aborts the runtime task, which makes UniFFI cancellation own the
    /// work it started instead of detaching it.
    pub async fn run<T, Build, Fut>(
        self,
        operation: &'static str,
        build: Build,
    ) -> Result<T, BridgeError>
    where
        T: Send + 'static,
        Build: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, BridgeError>> + Send + 'static,
    {
        let task = spawn(&self.runtime, operation, build);
        let _abort = AbortOnDrop(task.abort_handle());
        joined(operation, task).await.map_err(|failed| self.failed(failed))?
    }

    /// Run an operation whose explicit domain cancellation must finish even if
    /// the foreign caller disappears. Dropping this outer future detaches the
    /// owned runtime task; the operation itself remains responsible for
    /// reaching its durable terminal state. Retain the runtime owner through
    /// result delivery, including when the operation consumes its last
    /// reference to that owner. A panic is reported whether or not the caller
    /// is still there to hear it.
    pub async fn run_to_completion<T, Owner, Build, Fut>(
        self,
        owner: Owner,
        operation: &'static str,
        build: Build,
    ) -> Result<T, BridgeError>
    where
        T: Send + 'static,
        Owner: Send + 'static,
        Build: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, BridgeError>> + Send + 'static,
    {
        let (result_tx, result_rx) = tokio::sync::oneshot::channel();
        drop(self.diagnostics.spawn_ending(
            &self.runtime,
            operation,
            async move { build().await },
            move |ended| {
                let _owner = owner;
                // A panic was reported as it happened.
                let result = ended.unwrap_or_else(|bug| {
                    Err(BridgeError::unfinished(TaskFailed::Panicked(bug)))
                });
                if let Err(Err(error)) = result_tx.send(result) {
                    tracing::error!(operation, error = ?error, "persistent runtime operation failed after its caller disappeared");
                }
            },
        ));
        result_rx.await.map_err(|error| {
            BridgeError::internal(format!(
                "persistent runtime operation ended without a result: {operation}: {error}"
            ))
        })?
    }

    /// Run `future` to its end on the runtime, for a test driving the
    /// bridge from outside it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }

    /// The error an operation that did not finish fails with: a panic is
    /// reported as the bug it is; a runtime shutting down under it is not.
    fn failed(&self, failed: TaskFailed) -> BridgeError {
        BridgeError::unfinished(self.diagnostics.bug(failed))
    }
}

/// Aborts its task when dropped: a finished task ignores it.
struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
#[path = "operation_runtime_tests.rs"]
mod tests;
