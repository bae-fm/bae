//! The download queue, of pins and moves-to-this-device.
//!
//! Pinning and making a release local route through a serial queue rather
//! than an ephemeral per-release task: one release downloads at a time, the
//! rest wait, and the user can pause/cancel/retry. The queue is the `download_queue` table, which
//! the library keeps as it opens, with its pause: a release that wasn't fully
//! pinned stays as it was, since a pin flips a release to pinned only once
//! every file lands, and its entry runs again.

use super::*;
use crate::{DownloadRequest, DownloadTransfer};
use bae_util::timestamp::StoredTimestamp as _;

impl Transfers {
    /// Enqueue releases to pin for offline, in one write. The write skips a
    /// release already queued, downloading or pinned, and queues one whose
    /// download failed or waits for an original again in its place. The write passes over a release
    /// the library no longer holds (deleted meanwhile) and queues the rest,
    /// and `enqueue_pins` returns an error for the first such release. coven
    /// says whether it pins a release's files when the pin runs: a release
    /// whose files are not in the cloud fails its entry with coven's
    /// reason. The computer that keeps the library has every release whole,
    /// so there the call fails and queues nothing. When the write fails, it queues nothing,
    /// and `enqueue_pins` reports the failure to diagnostics as a bug: the
    /// library's own rows failed to read. The entry names the release by id
    /// only; the Downloads pane reads its title, file count, and size from
    /// the library as it shows the row. Wakes the parked worker, and has coven
    /// try the computer that keeps the library at once where it doesn't
    /// answer, since the person wants what it has.
    pub async fn enqueue_pins(&self, release_ids: Vec<String>) -> Result<(), TransferError> {
        self.refuse_where_a_computer_keeps(ReleaseStorageAction::Pin).await?;
        let enqueued_at = bae_store::utc_now(self.clock.as_ref()).unix_timestamp_millis();
        let queued = match self.downloads.enqueue_pins(release_ids, enqueued_at).await {
            Ok(queued) => queued,
            Err(error) => {
                self.diagnostics.report_failure("queue releases to pin", &error);
                return Err(error.into());
            }
        };
        if queued.added {
            self.store.computer_needed();
            self.downloads.queued();
        }
        missing_releases_error("pin", queued.missing).map_or(Ok(()), Err)
    }

    /// Wait until the download worker has read the queue as the last wake left
    /// it, so it takes nothing a test starts by hand next.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn settle_download_worker_for_test(&self) {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, self.downloads.settled())
            .await
            .expect("the download worker finds nothing to start and parks");
    }

    /// The queue entry a test's direct pin of `release_id` ends in its write:
    /// the release queued and started as the download worker starts it, with
    /// the queue paused so the worker leaves the entry to the test.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn started_pin_entry_for_test(
        &self,
        release_id: &str,
    ) -> crate::ActiveEntry<DownloadRequest> {
        self.set_downloads_paused(true).await.unwrap();
        self.enqueue_pins(vec![release_id.to_string()]).await.unwrap();
        self.settle_download_worker_for_test().await;
        let started = release_id.to_string();
        let activated = self
            .store
            .call(move |sql| {
                crate::tables::worker_moves::activate_on::<DownloadRequest>(sql, &started)
            })
            .await
            .unwrap();
        assert!(activated, "the pin's release is in the download queue");
        crate::tables::worker_moves::active_entry::<DownloadRequest>(release_id)
    }

    /// Pause or resume the download queue. Pausing stops the running download at
    /// once and leaves its entry queued; while paused the worker parks instead of
    /// starting the next release. Resuming wakes the worker, which continues a
    /// stopped pin from the bytes it kept and starts a stopped move to this
    /// device again from its start.
    pub async fn set_downloads_paused(&self, paused: bool) -> Result<(), TransferError> {
        Ok(self.downloads.set_paused(paused).await?)
    }

    /// Cancel a release's download. Drops a queued or failed entry; cancelling
    /// an active one aborts its work, which pins nothing and makes nothing
    /// local.
    pub async fn cancel_download(&self, release_id: &str) -> Result<(), TransferError> {
        // An active entry needs no follow-up here: the aborted pin task closes its
        // progress channel, and the worker's drain clears the streamed transfer
        // action, finds the entry gone, leaves the queue alone, and re-parks.
        Ok(self.downloads.cancel(release_id).await?)
    }

    /// Flip every download that failed or waits for an original back to queued
    /// and wake the worker to retry them.
    pub async fn retry_downloads(&self) -> Result<(), TransferError> {
        Ok(self.downloads.retry_failed().await?)
    }

    /// Flip one release's download, which failed or waits for an original, back
    /// to queued and wake the worker; the other downloads stay as they are.
    pub async fn retry_download(&self, release_id: &str) -> Result<(), TransferError> {
        Ok(self.downloads.retry_failed_release(release_id).await?)
    }

    /// Have the worker try each pin that waits for an original again, in its
    /// place: the app came to the front, and the person may have put the file
    /// back on the computer that keeps the library, which nothing tells bae.
    /// A pin whose original is as it was goes on waiting.
    pub async fn try_waiting_pins(&self) -> Result<(), TransferError> {
        Ok(self.downloads.try_waiting().await?)
    }

    /// The serial download worker: drains the download queue one release at a
    /// time through [`QueuedReleases::run_serial`], which owns the queue protocol
    /// (the activate/cancel race, cancel-is-not-a-failure, remove vs
    /// mark-failed).
    ///
    /// [`QueuedReleases::run_serial`]: crate::QueuedReleases::run_serial
    ///
    /// All this supplies is how an entry runs by its kind. A pin: ask
    /// [`Transfers::start_pin_transfer`] to compose the pin task with
    /// this worker's progress drain, and yield the progress it starts from
    /// with the resulting operation. The outcome comes from draining the transfer's
    /// progress channel and then joining the pin task, so a panicked pin
    /// reports the panic rather than "the channel closed". A move-to-this-device: list
    /// the copies and run the download and its write on a task of its own
    /// ([`Transfers::start_move_to_this_device`]).
    ///
    /// Success needs no follow-up here: each work ends its queue entry in the
    /// write that changes the release's files (`pin_release_files_with_progress`
    /// pins them, a move-to-this-device switches them to this device only), so the
    /// release subscription updates as the entry leaves. Completion and
    /// failure reach diagnostics from inside the work
    /// (`StorageTransferCompleted` / `StorageTransferFailed`), so there is
    /// nothing to report on the way out.
    pub(super) async fn run_download_worker(&self) {
        self.downloads
            .run_serial(
                "Download",
                |op, entry| async move {
                    let release_id = op.release_id;
                    match op.payload {
                        DownloadRequest::Pin => {
                            let drive_release_id = release_id.clone();
                            let owner = self.clone();
                            let (initial_progress, running) = self
                                .start_pin_transfer(release_id, entry, move |progress| async move {
                                    owner.drive_pin(&drive_release_id, progress).await
                                })
                                .await?;
                            Ok((DownloadTransfer::Pin(initial_progress), running.boxed()))
                        }
                        #[cfg(desktop)]
                        DownloadRequest::MoveToThisDevice { target_dir } => {
                            self.start_move_to_this_device(release_id, target_dir, entry).await
                        }
                    }
                },
                |_release_id, _result| {},
                |label, error| self.report_queue_store_failure(label, error),
                |panic| self.diagnostics.panicked(panic),
            )
            .await
    }
}

/// The error for the releases of a download's selection the library no
/// longer holds. The function logs each and returns the first, or `None`
/// when the library holds every release.
pub(super) fn missing_releases_error(
    download: &str,
    missing: Vec<String>,
) -> Option<TransferError> {
    let mut first = None;
    for release_id in missing {
        let error = TransferError::release_missing(&release_id, TransferWork::Transfer);
        tracing::error!(%release_id, download, failure = %error, "release download refused");
        first.get_or_insert(error);
    }
    first
}
