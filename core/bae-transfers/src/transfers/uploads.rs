//! Moving a release's files to the cloud: the move's admission, a failed
//! move ended, and the upload queue the moves wait in.

use super::*;
use bae_diagnostics::{LocalId, TelemetryEvent};
use tracing::{error, info};

/// A release one upload command refused to move, and why.
#[derive(Debug)]
pub struct RefusedUpload {
    pub release_id: String,
    /// The title of the release's album; `None` when the library no longer has
    /// the release.
    pub album_title: Option<String>,
    pub error: bae_diagnostics::UiError,
}

/// What one upload command did with a selection. A release of it that no
/// longer offers Upload is in neither list, and both are empty when none did.
#[derive(Debug)]
pub struct UploadReleasesOutcome {
    /// The releases whose files now move, in the selection's order.
    pub release_ids: Vec<String>,
    /// The releases that could not move, in the selection's order.
    pub refusals: Vec<RefusedUpload>,
}

impl Transfers {
    /// Move the releases of the selection that still offer Upload to the cloud,
    /// each in a write of its own, as one move of its own: no release shows a
    /// transition on the way. Empty and duplicate selections are invalid
    /// commands. A release that cannot move changes nothing, and the method
    /// returns it with its album's title and the reason, beside the releases
    /// that moved. On the computer that keeps the library no release moves,
    /// and the method fails. When coven refused the move, the reason is
    /// coven's. Once a move finishes, coven no longer reads the user's
    /// original; the source file itself remains untouched.
    pub async fn upload_releases(
        &self,
        release_ids: &[String],
    ) -> Result<UploadReleasesOutcome, TransferError> {
        self.refuse_where_a_computer_keeps(ReleaseStorageAction::Upload).await?;
        if release_ids.is_empty() {
            return Err(TransferError::Validation("upload batch has no releases".to_string()));
        }

        let mut selected = std::collections::HashSet::with_capacity(release_ids.len());
        for release_id in release_ids {
            if !selected.insert(release_id) {
                return Err(TransferError::Validation(format!(
                    "release {release_id} appears more than once in the storage batch"
                )));
            }
        }

        let mut failures = Vec::new();
        let mut admitted_release_ids = Vec::with_capacity(release_ids.len());
        for (release_id, moved) in self.move_releases(release_ids).await? {
            match moved {
                Ok(None) => info!(%release_id, "release no longer offers a move to the cloud"),
                Ok(Some(file_count)) => {
                    info!(%release_id, "release move to the cloud queued");
                    self.record_telemetry(TelemetryEvent::StorageTransferCompleted {
                        action: ReleaseStorageAction::Upload,
                        release_id: LocalId(release_id.clone()),
                        file_count,
                    });
                    admitted_release_ids.push(release_id);
                }
                Err(error) => {
                    error!(%release_id, failure = %error, "release move to the cloud refused");
                    self.record_telemetry(TelemetryEvent::StorageTransferFailed {
                        action: ReleaseStorageAction::Upload,
                        release_id: LocalId(release_id.clone()),
                    });
                    failures.push((release_id, error));
                }
            }
        }

        if failures.is_empty() {
            return Ok(UploadReleasesOutcome {
                release_ids: admitted_release_ids,
                refusals: Vec::new(),
            });
        }
        let refused_ids: Vec<&str> =
            failures.iter().map(|(release_id, _)| release_id.as_str()).collect();
        let mut titles = self.records.album_titles_of_releases(&refused_ids).await?;
        let refusals = failures
            .into_iter()
            .map(|(release_id, error)| RefusedUpload {
                album_title: titles.remove(&release_id),
                release_id,
                error: bae_diagnostics::UiError::of(error.category(), &error),
            })
            .collect();
        Ok(UploadReleasesOutcome { release_ids: admitted_release_ids, refusals })
    }

    /// Move each release of `release_ids` to the cloud in a write of its own,
    /// in the selection's order, and return each release with how many files
    /// it moved, none when it no longer offers Upload, or why it did not move. The writes run to their end on a task
    /// of their own, so a dismissed view leaves no release of the selection
    /// unmoved. Once the library starts closing, the releases not yet moved
    /// fail as closed.
    async fn move_releases(
        &self,
        release_ids: &[String],
    ) -> Result<Vec<(String, Result<Option<u32>, TransferError>)>, TransferError> {
        const OPERATION: &str = "move releases to the cloud";
        let store = self.store.clone();
        let release_ids = release_ids.to_vec();
        self.tasks
            .run_tracked(
                OPERATION,
                move |closing| async move {
                    let mut moves = Vec::with_capacity(release_ids.len());
                    for release_id in release_ids {
                        let moved = if closing.is_cancelled() {
                            Err(bae_diagnostics::TasksClosed(OPERATION).into())
                        } else {
                            crate::storage_moves::move_offered_release_to_cloud(
                                &store,
                                release_id.clone(),
                            )
                            .await
                            .map_err(TransferError::from)
                        };
                        moves.push((release_id, moved));
                    }
                    Ok(moves)
                },
                file_operation_end(OPERATION),
            )
            .await?
    }

    /// Move one release's files to the cloud for a test that sets one up, with
    /// storage connected or not.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn upload_release(&self, release_id: &str) -> Result<(), TransferError> {
        crate::storage_moves::move_release_to_cloud(&self.store, release_id.to_string()).await?;
        Ok(())
    }

    /// Test-only observability: how many upload entries a release's files still have
    /// queued (zero means every cloud copy is confirmed durable).
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn count_pending_uploads_for_release(
        &self,
        release_id: &str,
    ) -> Result<i64, TransferError> {
        Ok(self.records.count_pending_uploads_for_release(release_id).await?)
    }

    /// Retry failed uploads now: clear coven's durable retry delay and run its
    /// upload drain immediately. Connection, queue-state, and provider failures
    /// are returned to the caller instead of reporting that a retry ran.
    pub async fn retry_outbox_now(&self) -> Result<(), TransferError> {
        let result = match self.store.retry_uploads_now().await? {
            // coven refuses the retry while the person has paused uploads
            // and tries nothing, so no pass runs for it either.
            coven::DrainOutcome::Paused => {
                return Err(TransferError::Storage(
                    "upload retry cannot run while cloud sync is paused".to_string(),
                ))
            }
            // coven holds trailing uploads on a metered network only while
            // the app asks it to move files on unmetered ones.
            coven::DrainOutcome::Metered => Err(TransferError::Storage(
                "cloud uploads wait for an unmetered network".to_string(),
            )),
            // The device has no network, so coven tries nothing until it has
            // one, and then goes on by itself.
            coven::DrainOutcome::Offline => {
                Err(TransferError::Storage("cloud uploads wait for a network".to_string()))
            }
            // Sync is not running, so the retry did not finish: because no
            // storage is set up, or, with storage set up, because a start of
            // sync failed.
            coven::DrainOutcome::NotSyncing => Err(match self.store.storage_config().await? {
                None => coven::SyncError::NoStorage.into(),
                Some(_) => TransferError::Storage(
                    "upload retry cannot run while cloud sync is not running".to_string(),
                ),
            }),
            coven::DrainOutcome::Drained { .. } | coven::DrainOutcome::QueueEmpty => Ok(()),
        };
        self.store.sync_now();
        result
    }

    /// Cancel the release's move to the cloud: its files stay on this device
    /// only, as they were, and no row changes.
    pub async fn cancel_release_upload(&self, release_id: &str) -> Result<(), TransferError> {
        self.cancel_release_uploads(vec![release_id.to_string()]).await
    }

    async fn cancel_release_uploads(&self, releases: Vec<String>) -> Result<(), TransferError> {
        let records = self.records.clone();
        self.tasks
            .run_tracked(
                "cancel release uploads",
                move |_closing| async move { Ok(records.cancel_release_uploads(releases).await?) },
                file_operation_end("cancel release uploads"),
            )
            .await?
    }

    /// Resume seeded uploads for one drain, then restore the fixture's pause
    /// setting. Coven's background uploader shares the drain lock, so count
    /// the files that left the queue stored, whichever caller drained them.
    /// A file leaves it unstored too, when its move failed.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn drain_uploads_for_test(&self) -> Result<coven::DrainOutcome, String> {
        let before = self.store.uploads().await.map_err(|error| error.to_string())?;
        self.store.set_uploads_paused(false).await.map_err(|error| error.to_string())?;
        let drained = self.store.retry_uploads_now().await;
        let restored = self.store.set_uploads_paused(before.paused).await;
        restored.map_err(|error| {
            format!("restoring the upload pause setting failed: {error}; drain: {drained:?}")
        })?;
        match drained.map_err(|error| error.to_string())? {
            coven::DrainOutcome::Paused => {
                return Err("uploads paused during the fixture drain".into())
            }
            coven::DrainOutcome::NotSyncing => {
                return Err("sync stopped during the fixture drain".into())
            }
            coven::DrainOutcome::Metered => {
                return Err("uploads held for a metered network during the fixture drain".into())
            }
            coven::DrainOutcome::Offline => {
                return Err("uploads held for a network during the fixture drain".into())
            }
            coven::DrainOutcome::Drained { .. } | coven::DrainOutcome::QueueEmpty => {}
        }
        let after = self.store.uploads().await.map_err(|error| error.to_string())?;
        if before.files.is_empty() {
            Ok(coven::DrainOutcome::QueueEmpty)
        } else {
            let mut uploaded = 0;
            for queued in &before.files {
                if after.files.iter().any(|remaining| remaining.file == queued.file) {
                    continue;
                }
                let file =
                    self.store.file_ref(queued.file).await.map_err(|error| error.to_string())?;
                if matches!(file.place(), coven::FilePlace::Cloud { .. }) {
                    uploaded += 1;
                }
            }
            Ok(coven::DrainOutcome::Drained { uploaded })
        }
    }

    /// Drive one drain that is expected to attempt queued work, and report the
    /// cloud objects it wrote.
    ///
    /// A pass that attempted nothing is a failure here rather than a zero count:
    /// the test planted uploads, so an empty queue means something else consumed
    /// them and "nothing to do" must not read as "the work is done".
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn drain_uploads_expecting_work(&self) -> Result<usize, String> {
        match self.drain_uploads_for_test().await? {
            coven::DrainOutcome::Drained { uploaded, .. } => Ok(uploaded),
            other => Err(format!("expected a drain that attempted queued uploads, got {other:?}")),
        }
    }
}
