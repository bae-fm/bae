//! Names, removal, keys and memory follow coven's shared store lifecycle.

use super::*;
use tracing::warn;

impl LibraryManager {
    /// What removing this library from this device would lose, for the
    /// person to confirm before [`Self::remove_library`].
    pub async fn unsent_before_removal(&self) -> Result<coven::UnsentWork, LibraryError> {
        Ok(self.store.unsent_before_removal().await?)
    }

    /// The caller stops its playback and import services before removal.
    /// This ends the manager's workers before leaving, and discards what this
    /// device hasn't uploaded. An offline refusal preserves the store; retry
    /// removal on this manager, or reopen it to resume normal use. The
    /// computer that keeps the library may be gone for good, so when it does
    /// not answer this device leaves without telling it, and stays among the
    /// library's devices until someone removes it there. `coven`,
    /// the installation the library was opened from, finishes a deletion
    /// whose close failed after leaving. `steps` hears each step as it
    /// starts, then the files as they are deleted.
    pub async fn remove_library(
        &self,
        coven: &coven::Coven,
        steps: &(dyn Fn(crate::ClosingStep) + Send + Sync),
    ) -> Result<(), crate::LibraryRemovalError> {
        let id = self.store.store_id();
        steps(crate::ClosingStep::FinishingWork);
        self.end_work().await;
        crate::local_lifecycle::remove_recorded(
            &self.app_dir,
            coven,
            &self.diagnostics,
            id,
            steps,
            |count| self.leave(coven, count),
        )
        .await
    }

    /// Delete the store and leave the library, telling its other devices, or
    /// without telling them when the computer that keeps the library does not
    /// answer: coven goes on trying to reach it for as long as that takes.
    async fn leave(
        &self,
        coven: &coven::Coven,
        count: crate::local_lifecycle::RemovalCount<'_>,
    ) -> Result<(), coven::StoreDeletionError> {
        if self.keeping_computer_answers().await {
            let leaving = self.store.delete_store(|progress| count.hear(progress));
            tokio::select! {
                biased;
                () = self.keeping_computer_gone() => {}
                left = leaving => match left {
                    Err(error) if crate::local_lifecycle::keeping_computer_gone(&error) => {}
                    left => return left,
                }
            }
        }
        warn!("leaving without telling the computer that keeps the library, which does not answer");
        // Ends a deletion that waits for the computer, too.
        self.store.close().await.map_err(coven::StoreDeletionError::Closing)?;
        let directory = coven.store_dir(&self.store.store_id());
        coven.discard_store(&directory, |progress| count.hear(progress)).await
    }

    /// `false` when the computer that keeps the library did not answer sync's
    /// last pass and does not answer one now either. A library whose storage
    /// is elsewhere has no such computer.
    async fn keeping_computer_answers(&self) -> bool {
        let mut states = self.store.results(self.store.subscribe_coven_sync_status());
        let Some(Ok(coven::SyncStatus {
            state: coven::SyncState::ComputerNotReached { .. }, ..
        })) = states.next().await
        else {
            return true;
        };
        match self.store.retry_now().await {
            Ok(answer) => matches!(answer.await, coven::RetryOutcome::Synced { .. }),
            Err(error) => {
                warn!("whether the computer answers can't be found out: {error}");
                false
            }
        }
    }

    /// Returns once sync says that the computer that keeps the library does not
    /// answer, and never for a library whose storage is elsewhere, nor once the
    /// store has closed: the deletion answers then.
    async fn keeping_computer_gone(&self) {
        let mut states = self.store.results(self.store.subscribe_coven_sync_status());
        while let Some(Ok(status)) = states.next().await {
            if matches!(status.state, coven::SyncState::ComputerNotReached { .. }) {
                return;
            }
        }
        std::future::pending().await
    }
}

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod tests;
