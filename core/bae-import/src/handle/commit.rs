//! The gates a command on a candidate refuses early by, and the task each
//! durable write runs to completion on. The write itself reads the
//! candidate's entry and standing again inside its transaction, and refuses
//! by them; [`crate::FolderStateCommit`] says which writes also take the
//! commit lock.

use super::*;

impl ImportServiceHandle {
    /// The release at `key` when it may be worked on and its preparation may
    /// still be changed.
    pub(super) async fn editable_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<crate::tables::CandidateEntry, crate::ImportError> {
        let entry = self.services.tables.require_workable(key).await?;
        entry.standing().editable()?;
        Ok(entry)
    }

    /// The candidate at `key` as an identification can still answer it: a
    /// stored, actionable release that is not set aside, imported or claimed
    /// by an import.
    #[cfg(test)]
    pub(crate) async fn answerable_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<Option<crate::folder_scanner::FolderCandidate>, crate::ImportError> {
        Ok(self
            .services
            .tables
            .load_candidate_entry(key)
            .await?
            .filter(crate::tables::CandidateEntry::identifiable)
            .map(|entry| entry.candidate))
    }

    /// Run a durable write to completion once it has been asked for.
    ///
    /// The write runs as a task of the service's set and this only waits on
    /// it, so dropping the caller's future ends the wait and nothing else.
    /// Coven commits a write whether or not the future that asked survives, so
    /// the bookkeeping and lock release after it must run too. The service's
    /// stop waits for the write, so what a write waits on before it stores
    /// anything, such as a catalog's answer, it waits on through
    /// [`Self::unless_stopped`]. Fails with [`crate::ImportError::Stopped`]
    /// once the service has stopped, and as an internal error when the task
    /// panicked, which is reported as a bug, or the runtime is gone.
    ///
    /// The write is boxed before the returned future exists. An async function
    /// holds the futures it awaits, and a debug build's poll frames hold them
    /// again, several times each: a write kept by value, up to 30 KB, would
    /// take that much of the stack in each function above it.
    pub(crate) fn committed<V>(
        &self,
        write: impl std::future::Future<Output = Result<V, crate::ImportError>> + Send + 'static,
    ) -> impl std::future::Future<Output = Result<V, crate::ImportError>> + Send + '_
    where
        V: Send + 'static,
    {
        let write = Box::pin(write);
        async move {
            let ran =
                self.tasks.run_tracked("a candidate write", |_stop| write, |ended| ended).await;
            match ran {
                Ok(Ok(written)) => written,
                Ok(Err(bug)) => Err(bae_util::task_failure::TaskFailed::Panicked(bug).into()),
                Err(bae_diagnostics::TrackedRunError::Closed(_)) => {
                    Err(crate::ImportError::Stopped)
                }
                Err(bae_diagnostics::TrackedRunError::Unfinished(failed)) => Err(failed.into()),
            }
        }
    }

    /// `wait`, given up once the service stops: for what a write waits on
    /// before it stores anything, and that its stop need not wait for.
    pub(super) async fn unless_stopped<T>(
        &self,
        wait: impl std::future::Future<Output = T>,
    ) -> Result<T, crate::ImportError> {
        self.tasks.stop_token().run_until_cancelled(wait).await.ok_or(crate::ImportError::Stopped)
    }
}

#[cfg(test)]
#[path = "commit_tests.rs"]
mod tests;
