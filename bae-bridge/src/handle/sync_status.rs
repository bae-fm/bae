//! The `AppHandle` surface for cloud sync: the loop's status and the operations
//! it left waiting, everything sync is doing, and the upload outbox.

use super::*;

#[uniffi::export]
impl AppHandle {
    /// What sync is doing and what it waits on, now and after each change.
    pub fn subscribe_sync_status(&self) -> std::sync::Arc<crate::SyncStatusSubscription> {
        crate::screens::sync_status(self.services.subscribe_sync_status(), self.runtime.clone())
    }

    /// What the activity indicator shows, now and after each change.
    pub fn subscribe_sync_indicator(&self) -> std::sync::Arc<crate::SyncIndicatorSubscription> {
        crate::screens::sync_indicator(
            self.services.subscribe_sync_indicator(),
            self.runtime.clone(),
        )
    }

    /// Whether coven's sync state is syncing, now and each time that changes.
    pub fn subscribe_syncing(&self) -> std::sync::Arc<crate::SyncingSubscription> {
        crate::screens::syncing(self.services.subscribe_syncing(), self.runtime.clone())
    }

    /// The Activity panel's Uploading line, now and after each change.
    pub fn subscribe_uploading_line(&self) -> std::sync::Arc<crate::UploadingLineSubscription> {
        crate::screens::uploading_line(
            self.services.subscribe_uploading_line(),
            self.runtime.clone(),
        )
    }

    /// The Activity panel's Pinning line, now and after each change.
    pub fn subscribe_pinning_line(&self) -> std::sync::Arc<crate::PinningLineSubscription> {
        crate::screens::pinning_line(self.services.subscribe_pinning_line(), self.runtime.clone())
    }

    /// The Activity panel's Moving to this device line, now and after each
    /// change.
    pub fn subscribe_moving_to_this_device_line(
        &self,
    ) -> std::sync::Arc<crate::MovingToThisDeviceLineSubscription> {
        crate::screens::moving_to_this_device_line(
            self.services.subscribe_moving_to_this_device_line(),
            self.runtime.clone(),
        )
    }

    /// Whether the person paused uploads now, then each time that changes.
    pub fn subscribe_uploads_paused(&self) -> std::sync::Arc<crate::UploadsPausedSubscription> {
        crate::screens::uploads_paused(
            self.services.subscribe_uploads_paused(),
            self.runtime.clone(),
        )
    }

    /// Whether files move only on unmetered networks now, then each time
    /// that changes.
    pub fn subscribe_unmetered_only(&self) -> std::sync::Arc<crate::UnmeteredOnlySubscription> {
        crate::screens::unmetered_only(
            self.services.subscribe_unmetered_only(),
            self.runtime.clone(),
        )
    }
}

forward! { AppHandle: sync this => {
    fn trigger_sync() {
        this.services.trigger_sync();
    }

    /// Cancel the storage setup running on this library. Before its point
    /// of no return it is undone, and its call fails as cancelled; past it,
    /// from its `CreatingStore` or `RecordingAccess` step on, it finishes,
    /// and Cancel no longer applies. Leaving a setup's screen while it runs
    /// cancels it this way: dropping the call alone leaves it running to
    /// its end.
    fn cancel_storage_setup() -> crate::types::BridgeSetupCancellation {
        crate::types::BridgeSetupCancellation::from_core(this.services.cancel_storage_setup())
    }
} }

forward! { AppHandle: async this => {
    /// Returns once, when sync finds that another installation uses this
    /// device's id and this copy is the one behind. The app then resets this
    /// copy at once, without asking: the app closes the library, runs the
    /// device reset with no warning, and shows the notice once the library
    /// opens again. The call fails as cancelled when the library closes
    /// first.
    fn copy_reset() -> crate::types::BridgeCopyReset {
        Ok(crate::types::BridgeCopyReset::from_core(this.services.copy_behind().await?))
    }

    /// The person asked to retry everything now: pulling to refresh, or
    /// Retry now on the Sync page and the status line.
    /// Ends every ordinary backoff, answered or not, and runs a pass;
    /// provider cooldowns and failures that need the person's action hold. Automatic triggers call `trigger_sync`.
    /// Returns when the first pass after the request ends, with what came of
    /// it; a pass held by a cooldown or such a failure answers at once.
    fn retry_now() -> crate::types::BridgeSyncRetryOutcome {
        Ok(crate::types::BridgeSyncRetryOutcome::from_core(
            this.services.retry_now().await?.await,
        ))
    }

    /// Check a new S3 key with the library's S3 storage and, once it passes,
    /// use it in place of the one the library records for this person.
    /// `cancellation` stops the check; once the check passed, the call
    /// finishes. It throws only when the library closed.
    fn use_access_key(
        access_key_id: String,
        secret_access_key: String,
        cancellation: std::sync::Arc<bae_bridge_shared::BridgeCancellation>,
    ) -> crate::types::BridgeAccessKeyOutcome {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        Ok(crate::types::BridgeAccessKeyOutcome::from_core(
            this.services
                .use_access_key(access_key_id, coven::SecretText::new(secret_access_key), &cancel)
                .await,
        ))
    }

    /// Retry sync with the provider this library already has configured: connect
    /// if a failed startup left no connection, then run a cycle now. The failure
    /// reaches the caller and is recorded as the sync-status error the failure
    /// banner reads.
    fn reconnect_sync() -> () {
        this.services
            .reconnect_sync()
            .await
            .map_err(BridgeError::from)
    }

    /// Dismiss `BridgeSyncStatusSnapshot::undone_setup`, the storage setup
    /// `operation` that ended undone: the status no longer shows it.
    fn dismiss_undone_storage_setup(operation: i64) -> () {
        this.services
            .dismiss_undone_storage_setup(coven::OperationId(operation))
            .await
            .map_err(BridgeError::from)
    }

    /// Whether the person paused uploads, as it stands now.
    fn get_uploads_paused() -> bool {
        Ok(this.services.is_sync_paused().await?)
    }

    /// Retry failed uploads now: drain coven's upload queue immediately instead
    /// of waiting for the next sync cycle.
    fn retry_outbox() -> () {
        this.services
            .retry_outbox_now()
            .await
            .map_err(BridgeError::from)
    }

    /// Cancel whatever transition a release is mid-flight — a pin (download), a
    /// remote upload, or an audio detachment — leaving it in its prior state. The UI
    /// calls this from the storage row and the queue pane without knowing which
    /// is running; a no-op if nothing is in progress.
    fn cancel_release_transition(release_id: String) -> () {
        this.services
            .cancel_release_transition(&release_id)
            .await
            .map_err(BridgeError::from)
    }

    /// Set coven's persistent upload pause state. New files remain queued
    /// while paused; metadata sync continues.
    fn set_sync_paused(paused: bool) -> () {
        this.services.set_sync_paused(paused).await?;
        Ok(())
    }

    /// Have uploads and downloads of release files wait on a metered network,
    /// or move on any. Saved by coven, so it lasts across restarts.
    fn set_unmetered_only(unmetered_only: bool) -> () {
        this.services.set_unmetered_only(unmetered_only).await?;
        Ok(())
    }
} }
