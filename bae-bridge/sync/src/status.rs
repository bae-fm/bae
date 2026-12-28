//! What sync is doing and what it waits on: the loop's status and the
//! operations it left waiting, and the upload outbox's controls.

use std::sync::Arc;

use bae_bridge_shared::BridgeError;
use bae_store::live_query::LiveValues;
use bae_store::DbError;
use bae_transfers::DownloadKind;

use crate::{reads, screens, BridgeDownloadQueueActivity, BridgeSync};

#[uniffi::export]
impl BridgeSync {
    /// What sync is doing and what it waits on, now and after each change.
    pub fn subscribe_sync_status(&self) -> Arc<crate::SyncStatusSubscription> {
        let query = reads::sync_status::subscribe_sync_status(self.library.store());
        screens::sync_status(self.values(query), self.runtime.clone())
    }

    /// What the activity indicator shows, now and after each change.
    pub fn subscribe_sync_indicator(&self) -> Arc<crate::SyncIndicatorSubscription> {
        let query = reads::sync_activity::subscribe_sync_indicator(self.library.store());
        screens::sync_indicator(self.values(query), self.runtime.clone())
    }

    /// Whether the Syncing changes line shows, now and each time that changes.
    pub fn subscribe_syncing(&self) -> Arc<crate::SyncingSubscription> {
        let query = reads::sync_activity::subscribe_syncing(self.library.store());
        screens::syncing(self.values(query), self.runtime.clone())
    }

    /// The Activity panel's Uploading line, now and after each change.
    pub fn subscribe_uploading_line(&self) -> Arc<crate::UploadingLineSubscription> {
        let query = reads::sync_activity::subscribe_uploading_line(self.library.store());
        screens::uploading_line(self.values(query), self.runtime.clone())
    }

    /// The Activity panel's Pinning line, now and after each change.
    pub fn subscribe_pinning_line(&self) -> Arc<crate::PinningLineSubscription> {
        screens::pinning_line(self.download_line(DownloadKind::Pin), self.runtime.clone())
    }

    /// The Activity panel's Moving to this device line, now and after each
    /// change.
    pub fn subscribe_moving_to_this_device_line(
        &self,
    ) -> Arc<crate::MovingToThisDeviceLineSubscription> {
        screens::moving_to_this_device_line(
            self.download_line(DownloadKind::MoveToThisDevice),
            self.runtime.clone(),
        )
    }

    /// The Activity panel's Downloading metadata line, now and after each
    /// change.
    pub fn subscribe_downloading_metadata_line(
        &self,
    ) -> Arc<crate::DownloadingMetadataLineSubscription> {
        let query = reads::sync_activity::subscribe_downloading_metadata_line(self.library.store());
        screens::downloading_metadata_line(self.values(query), self.runtime.clone())
    }

    /// Whether the person paused uploads now, then each time that changes.
    pub fn subscribe_uploads_paused(&self) -> Arc<crate::UploadsPausedSubscription> {
        let query = self.library.store().subscribe_uploads_paused();
        screens::uploads_paused(self.values(query), self.runtime.clone())
    }

    /// Whether files move only on unmetered networks now, then each time
    /// that changes.
    pub fn subscribe_unmetered_only(&self) -> Arc<crate::UnmeteredOnlySubscription> {
        let query = self.library.store().subscribe_unmetered_only();
        screens::unmetered_only(self.values(query), self.runtime.clone())
    }
}

impl BridgeSync {
    /// `query`'s values until the library closes.
    fn values<T: Clone + PartialEq + Send + 'static>(
        &self,
        query: coven::LiveQuery<T, DbError>,
    ) -> LiveValues<T> {
        self.library.manager().values_until_closed(query)
    }

    /// The Pinning or the Moving to this device line, by `kind`.
    fn download_line(&self, kind: DownloadKind) -> LiveValues<Option<BridgeDownloadQueueActivity>> {
        self.values(reads::sync_activity::subscribe_download_line(self.library.store(), kind))
    }
}

forward! { BridgeSync: sync this => {
    fn trigger_sync() {
        this.library.store().sync_now();
    }

    /// Cancel the storage setup running on this library. Before its point
    /// of no return it is undone, and its call fails as cancelled; past it,
    /// from its `CreatingStore` or `RecordingAccess` step on, it finishes,
    /// and Cancel no longer applies. Leaving a setup's screen while it runs
    /// cancels it this way: dropping the call alone leaves it running to
    /// its end.
    fn cancel_storage_setup() -> crate::BridgeSetupCancellation {
        crate::BridgeSetupCancellation::from_core(this.library.store().cancel_storage_setup())
    }
} }

/// Not forwarded: the call waits for something that may never happen, so it
/// counts as no change on its way.
#[uniffi::export(async_runtime = "tokio")]
impl BridgeSync {
    /// Returns once, when sync finds that another installation uses this
    /// device's id and this copy is the one behind. The app then resets this
    /// copy at once, without asking: the app closes the library, runs the
    /// device reset with no warning, and shows the notice once the library
    /// opens again. The call fails as cancelled when the library closes
    /// first.
    pub async fn copy_reset(self: Arc<Self>) -> Result<crate::BridgeCopyReset, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("BridgeSync.copy_reset", move || async move {
                Ok(crate::BridgeCopyReset::from_core(self.library.manager().copy_behind().await?))
            })
            .await
    }
}

forward! { BridgeSync: save this => {
    /// The person asked to retry everything now: pulling to refresh, or
    /// Retry now on the Sync page and the status line.
    /// Ends every ordinary backoff, answered or not, and runs a pass;
    /// provider cooldowns and failures that need the person's action hold. Automatic triggers call `trigger_sync`.
    /// Returns when the first pass after the request ends, with what came of
    /// it; a pass held by a cooldown or such a failure answers at once.
    fn retry_now() -> crate::BridgeSyncRetryOutcome {
        Ok(crate::BridgeSyncRetryOutcome::from_core(
            this.library.manager().retry_now().await?.await,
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
    ) -> crate::BridgeAccessKeyOutcome {
        let (cancel, _cancel_on_drop) = cancellation.watched();
        Ok(crate::BridgeAccessKeyOutcome::from_core(
            this.library
                .sync_status()
                .use_access_key(access_key_id, coven::SecretText::new(secret_access_key), &cancel)
                .await,
        ))
    }

    /// Retry sync with the provider this library already has configured: start
    /// sync, which also tries again a failure it holds until the person has
    /// fixed its cause, then run a pass now. A failed start reaches the caller
    /// and is recorded as the sync-status error the failure banner reads.
    fn reconnect_sync() -> () {
        this.library
            .manager()
            .reconnect_sync()
            .await
            .map_err(BridgeError::from)
    }

    /// Dismiss `BridgeSyncStatusSnapshot::undone_setup`, the storage setup
    /// `operation` that ended undone: the status no longer shows it.
    fn dismiss_undone_storage_setup(operation: i64) -> () {
        this.library
            .sync_status()
            .acknowledge_undone_storage_setup(coven::OperationId(operation))
            .await
            .map_err(|error| BridgeError::from(bae_app_base::LibraryError::from(error)))
    }

    /// Retry failed uploads now: drain coven's upload queue immediately instead
    /// of waiting for the next sync cycle.
    fn retry_outbox() -> () {
        this.library
            .transfers()
            .retry_outbox_now()
            .await
            .map_err(BridgeError::from)
    }

    /// Cancel whatever transition a release is mid-flight — a pin (download), a
    /// remote upload, or an audio detachment — leaving it in its prior state. The UI
    /// calls this from the storage row and the queue pane without knowing which
    /// is running; a no-op if nothing is in progress.
    fn cancel_release_transition(release_id: String) -> () {
        this.library
            .transfers()
            .cancel_release_transition(&release_id)
            .await
            .map_err(BridgeError::from)
    }

    /// Set coven's persistent upload pause state. New files remain queued
    /// while paused; metadata sync continues.
    fn set_sync_paused(paused: bool) -> () {
        this.library.store().set_uploads_paused(paused).await.map_err(bae_app_base::LibraryError::from)?;
        Ok(())
    }

    /// Have uploads and downloads of release files wait on a metered network,
    /// or move on any. Saved by coven, so it lasts across restarts.
    fn set_unmetered_only(unmetered_only: bool) -> () {
        this.library.store().set_unmetered_only(unmetered_only).await.map_err(bae_app_base::LibraryError::from)?;
        Ok(())
    }
} }

forward! { BridgeSync: read this => {
    /// Whether the person paused uploads, as it stands now.
    fn get_uploads_paused() -> bool {
        Ok(this.library.store().uploads_paused().await.map_err(bae_app_base::LibraryError::from)?)
    }
} }
