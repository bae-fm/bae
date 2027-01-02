//! Dropping the work of the import that the worker runs.
//!
//! An import writes nothing durable until its last step, which writes the
//! whole release in one transaction, and with it clears the failure an
//! earlier attempt left. So the work before that step can be dropped and
//! leaves the library as it was, and that step, once begun, is not
//! interrupted.
//!
//! Which imports wait, run and write is in their rows
//! ([`crate::tables::import_state::import_claim_rows`]), and a cancel ends an
//! import there. What is kept here is the one thing a row can't be: the handle
//! that drops the work running now, for a cancel whose write ended that import
//! and for a stop of the worker, which ends the import itself once its work is
//! dropped.
//!
//! Dropping the work is not quite the end of it. Tracks being measured decode
//! on blocking threads that nothing aborts; the streams they read stop when
//! the dropped work lets go of them, so each ends at its next read, and what
//! one reports on its way out names an import that no longer holds the
//! candidate, which the candidate's runtime does not record. The next import
//! starts from the queue.

#[cfg(test)]
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

/// How an import's work stopped short of its end.
#[derive(Debug)]
pub(crate) enum ImportStop {
    /// It was dropped before it began writing its release.
    Dropped,
    Failed(crate::ImportError),
}

impl<E> From<E> for ImportStop
where
    crate::ImportError: From<E>,
{
    fn from(error: E) -> Self {
        Self::Failed(error.into())
    }
}

/// The import whose work the worker runs and may drop.
struct RunningImport {
    import_id: String,
    /// Drops its work.
    token: CancellationToken,
}

/// The handle of the worker's running import. Clones share it.
#[derive(Clone)]
pub(crate) struct ImportCancels {
    /// `None` while the worker runs none, and once the one it runs began
    /// writing its release, whose work nothing drops.
    running: Arc<Mutex<Option<RunningImport>>>,
    /// Cancelled when the worker is told to stop, under the lock of `running`,
    /// so no import runs after that.
    stopping: CancellationToken,
    /// Where a test holds every import that reaches a point of its run, until
    /// it lets them through.
    #[cfg(test)]
    holds: Arc<Mutex<HashMap<HoldPoint, Hold>>>,
}

impl ImportCancels {
    pub(crate) fn new() -> Self {
        Self {
            running: Arc::new(Mutex::new(None)),
            stopping: CancellationToken::new(),
            #[cfg(test)]
            holds: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn running(&self) -> std::sync::MutexGuard<'_, Option<RunningImport>> {
        self.running.lock().expect("running import lock poisoned")
    }

    /// Run the worker's `work` for the import `import_id`, which a cancel or a
    /// stop drops before it begins writing. Work that a stop came before never
    /// starts.
    pub(crate) async fn run<T>(
        &self,
        import_id: &str,
        work: impl std::future::Future<Output = Result<T, ImportStop>>,
    ) -> Result<T, ImportStop> {
        let token = CancellationToken::new();
        {
            let mut running = self.running();
            if self.stopping.is_cancelled() {
                return Err(ImportStop::Dropped);
            }
            *running =
                Some(RunningImport { import_id: import_id.to_string(), token: token.clone() });
        }
        #[cfg(test)]
        let work = async move {
            self.pass(HoldPoint::Run).await;
            work.await
        };
        let end = tokio::select! {
            biased;
            _ = token.cancelled() => Err(ImportStop::Dropped),
            result = work => result,
        };
        *self.running() = None;
        end
    }

    /// The running import is about to write its release, and nothing drops its
    /// work from here on. Refused when something dropped it first.
    pub(crate) fn begin_writing(&self) -> Result<(), ImportStop> {
        match self.running().take() {
            Some(running) if running.token.is_cancelled() => Err(ImportStop::Dropped),
            _ => Ok(()),
        }
    }

    /// Drop the work of the import `import_id`, which a cancel ended in its
    /// row, where the worker runs it. One that waits for the worker finds its
    /// end in the row.
    pub(crate) fn drop_work(&self, import_id: &str) {
        if let Some(running) = self.running().as_ref().filter(|run| run.import_id == import_id) {
            running.token.cancel();
        }
    }

    /// Drop the work of the running import, unless it is writing its release,
    /// and run no import from now on, for a stop of the worker. The worker
    /// ends the running import and each one whose command it still takes.
    pub(crate) fn cancel_for_stop(&self) {
        let running = self.running();
        self.stopping.cancel();
        if let Some(running) = running.as_ref() {
            running.token.cancel();
        }
    }

    /// Store the end of an import, as [`crate::stored_end::store_end`] does,
    /// until the worker is told to stop.
    pub(crate) async fn store_end<T, Written>(
        &self,
        diagnostics: &bae_diagnostics::Diagnostics,
        operation: &'static str,
        work: &(dyn std::fmt::Display + Sync),
        write: impl FnMut() -> Written,
    ) -> Option<T>
    where
        Written: std::future::Future<Output = Result<T, bae_store::DbError>>,
    {
        crate::stored_end::store_end(diagnostics, operation, work, &self.stopping, write).await
    }

    /// Hold every import that reaches `point` from now on, until the returned
    /// hold is released.
    #[cfg(test)]
    pub(crate) fn hold(&self, point: HoldPoint) -> HeldImports {
        let hold = Hold {
            gate: Arc::new(tokio::sync::Semaphore::new(0)),
            reached: tokio::sync::watch::Sender::new(false),
        };
        self.holds.lock().expect("holds lock poisoned").insert(point, hold.clone());
        HeldImports(hold)
    }

    /// Wait at `point` while a test holds imports there.
    #[cfg(test)]
    pub(crate) async fn pass(&self, point: HoldPoint) {
        let hold = self.holds.lock().expect("holds lock poisoned").get(&point).cloned();
        if let Some(hold) = hold {
            hold.reached.send_replace(true);
            #[expect(
                clippy::let_underscore_must_use,
                reason = "the gate opens by closing, which ends this wait without a permit"
            )]
            let _ = hold.gate.acquire().await;
        }
    }
}

/// A point in an import's run where a test can hold it.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum HoldPoint {
    /// The import's claim is stored, and its command is not yet on its way to
    /// the worker.
    Claimed,
    /// The worker has taken the import up and done none of its work, so a
    /// cancel finds it running.
    Run,
    /// The import has checked its files against their scan and read its
    /// preparation, and has read none of the files it commits.
    Prepared,
    /// The import has done every step but its release's write, and its
    /// standing says it is finalizing.
    Write,
}

/// One point's gate, and whether an import has reached it.
#[cfg(test)]
#[derive(Clone)]
struct Hold {
    gate: Arc<tokio::sync::Semaphore>,
    reached: tokio::sync::watch::Sender<bool>,
}

/// Every import held at one point. Dropping it lets them through, so a test
/// that fails first never leaves the worker held.
#[cfg(test)]
pub(crate) struct HeldImports(Hold);

#[cfg(test)]
impl HeldImports {
    /// Wait until an import reaches the point.
    pub(crate) async fn reached(&self) {
        self.0
            .reached
            .subscribe()
            .wait_for(|reached| *reached)
            .await
            .expect("the hold keeps its sender");
    }

    /// Let every import held at the point through, and each that reaches it
    /// later.
    pub(crate) fn release(self) {
        drop(self);
    }
}

#[cfg(test)]
impl Drop for HeldImports {
    fn drop(&mut self) {
        self.0.gate.close();
    }
}

#[cfg(test)]
#[path = "import_cancel_tests.rs"]
mod tests;
