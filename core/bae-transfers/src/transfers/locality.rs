//! Release file transitions: unpinning, and cancelling whichever transition
//! runs.

use super::*;
use bae_diagnostics::{LocalId, TelemetryEvent};

impl Transfers {
    /// Fail where `action` doesn't apply because a computer keeps the library:
    /// a move to this device on each device, and the others on that computer.
    /// Asked before the work reads which releases offer the action, so that
    /// the caller hears why none does.
    pub async fn refuse_where_a_computer_keeps(
        &self,
        action: ReleaseStorageAction,
    ) -> Result<(), TransferError> {
        let keeper = bae_store::network::library_keeper(&self.store).await?;
        let refused = match action {
            ReleaseStorageAction::MoveToThisDevice => keeper.is_a_computer(),
            ReleaseStorageAction::Upload
            | ReleaseStorageAction::Pin
            | ReleaseStorageAction::Unpin => keeper.is_this_computer(),
        };
        if refused {
            return Err(TransferError::KeptByAComputer { action });
        }
        Ok(())
    }

    /// Unpin the releases of a selection that still offer Unpin, every one in
    /// one write, and return them: their files leave this device in that
    /// write, and play from the cloud again. No release shows a transition on
    /// the way. On the computer that keeps the library nothing is pinned, and
    /// the call fails.
    pub async fn unpin_releases(
        &self,
        release_ids: &[String],
    ) -> Result<Vec<String>, TransferError> {
        self.refuse_where_a_computer_keeps(ReleaseStorageAction::Unpin).await?;
        let store = self.store.clone();
        let selection = release_ids.to_vec();
        let unpinned = self
            .tasks
            .run_tracked(
                "unpin releases",
                move |_closing| async move {
                    Ok(crate::storage_moves::unpin_releases(&store, selection).await?)
                },
                file_operation_end("unpin releases"),
            )
            .await??;
        let mut ran = Vec::with_capacity(unpinned.len());
        for (release_id, file_count) in unpinned {
            tracing::info!(%release_id, "release unpinned");
            self.record_telemetry(TelemetryEvent::StorageTransferCompleted {
                action: ReleaseStorageAction::Unpin,
                release_id: LocalId(release_id.clone()),
                file_count,
            });
            ran.push(release_id);
        }
        for release_id in release_ids.iter().filter(|id| !ran.contains(id)) {
            tracing::info!(%release_id, "release no longer offers Unpin");
        }
        Ok(ran)
    }

    /// Cancel the in-progress transition for a release, whatever it is. The
    /// UI calls this from the storage row and the queue pane without knowing
    /// which is running — a release is in at most one transition at a time.
    /// A no-op if nothing is in progress.
    ///
    /// A pin or a move to this device is a download of coven's, which a cancel
    /// takes out whether or not it has started. Cancelling an upload cancels
    /// the release's move to the cloud, and its files stay on this device only,
    /// as does ending a failed move. An unpin can't be stopped.
    pub async fn cancel_release_transition(&self, release_id: &str) -> Result<(), TransferError> {
        self.cancel_download(release_id).await?;
        self.cancel_release_upload(release_id).await
    }
}
