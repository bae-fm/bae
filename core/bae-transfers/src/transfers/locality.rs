//! Release file transitions: making uploaded releases local through the
//! download queue, unpinning, and cancelling whichever transition runs.

use super::*;
use bae_diagnostics::{LocalId, TelemetryEvent};

impl Transfers {
    /// Queue the releases of a selection that still offer Move to This Device
    /// to be moved into `folder`, a folder the person picked, each in a folder
    /// of its own below it named for the release, in one write, and return the
    /// releases it queued. Coven refuses a release
    /// whose files are not in the cloud when its move runs, and the entry
    /// fails with coven's reason. Coven
    /// downloads each release's files there, then one write switches them to
    /// this device only, each copy becoming the original it records, and
    /// takes the release out of the queue. A
    /// failure or a cancel before that write removes every copy and folder the
    /// call made, and the release stays in the cloud. Wakes the parked
    /// worker. In a library that a computer keeps the call fails and queues
    /// nothing: the move would take the release from every other device, and
    /// this one can't tell the person's own files on that computer from ones
    /// that a computer sent there.
    #[cfg(desktop)]
    pub async fn move_releases_to_this_device(
        &self,
        release_ids: Vec<String>,
        folder: &std::path::Path,
    ) -> Result<Vec<String>, TransferError> {
        use bae_util::timestamp::StoredTimestamp as _;

        self.refuse_where_a_computer_keeps(ReleaseStorageAction::MoveToThisDevice).await?;
        let enqueued_at = bae_store::utc_now(self.clock.as_ref()).unix_timestamp_millis();
        let queued = self
            .downloads
            .enqueue_moves_to_this_device(release_ids.clone(), folder.to_path_buf(), enqueued_at)
            .await
            .map_err(|error| {
                self.diagnostics.report_failure("queue releases to move to this device", &error);
                TransferError::from(error)
            })?;
        for release_id in release_ids.iter().filter(|id| !queued.contains(id)) {
            tracing::info!(%release_id, "release no longer offers a move to this device");
        }
        Ok(queued)
    }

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

    /// Start the move-to-this-device the download queue took up: list the copies it
    /// downloads, and run the download and the write that switches the files
    /// on a task of its own, which a cancel or a pause aborts. The abort drops
    /// coven's download, which removes every copy and folder it made.
    #[cfg(desktop)]
    pub(super) async fn start_move_to_this_device(
        &self,
        release_id: String,
        folder: std::path::PathBuf,
        entry: crate::ActiveEntry<crate::DownloadRequest>,
    ) -> Result<
        (
            crate::DownloadTransfer,
            crate::RunningOp<
                std::pin::Pin<
                    Box<
                        dyn std::future::Future<Output = Result<crate::Finished, TransferError>>
                            + Send,
                    >,
                >,
            >,
        ),
        TransferError,
    > {
        let release =
            self.records.find_release_with_files(&release_id).await?.ok_or_else(|| {
                TransferError::release_missing(&release_id, TransferWork::Transfer)
            })?;
        let total = super::pin::total_bytes(&release_id, &release.files)?;
        let files = local_copy_paths(&release_id, release)?;
        let owner = self.clone();
        let file_count = u32::try_from(files.len()).expect("a release's files fit a u32");
        let local_release_id = release_id.clone();
        let running = self.spawn_ending(
            "make a release local",
            async move { owner.move_to_this_device_into(&local_release_id, &folder, files, entry).await },
            {
                let owner = self.clone();
                move |made| {
                    let made = made.unwrap_or_else(|bug| Err(bug.into()));
                    match &made {
                        Ok(_) => {
                            tracing::info!(%release_id, "release moved to this device");
                            owner.record_telemetry(TelemetryEvent::StorageTransferCompleted {
                                action: ReleaseStorageAction::MoveToThisDevice,
                                release_id: LocalId(release_id),
                                file_count,
                            });
                        }
                        Err(error) => {
                            tracing::error!(%release_id, failure = %error, "making a release local failed");
                            owner.record_telemetry(TelemetryEvent::StorageTransferFailed {
                                action: ReleaseStorageAction::MoveToThisDevice,
                                release_id: LocalId(release_id),
                            });
                        }
                    }
                    made
                }
            },
        );
        let running = running.then(|ended| async move {
            match ended.await {
                Ok(made) => made,
                Err(bae_diagnostics::Unfinished::Stopped) => Err(TransferError::Storage(
                    "making the release local was cancelled".to_string(),
                )),
                // A panic recording how the release ended, reported as it
                // happened.
                Err(bae_diagnostics::Unfinished::Panicked(bug)) => Err(bug.into()),
            }
        });
        Ok((
            crate::DownloadTransfer::MoveToThisDevice(
                crate::MoveToThisDeviceTransferProgress::begin(total),
            ),
            running.boxed(),
        ))
    }

    /// Download `files` into `folder`, then switch every file of the release
    /// to this device only and take its queue entry out, in one write.
    #[cfg(desktop)]
    async fn move_to_this_device_into(
        &self,
        release_id: &str,
        folder: &std::path::Path,
        files: Vec<(coven::FileId, coven::RelativePath)>,
        entry: crate::ActiveEntry<crate::DownloadRequest>,
    ) -> Result<crate::Finished, TransferError> {
        // Only dropping the call stops it: the entry's cancel aborts the task.
        let (_stop, stopped) = tokio::sync::watch::channel(false);
        let prepared = self
            .store
            .prepare_device_only(folder, files, &stopped, |progress| {
                self.downloads.set_active_progress(
                    release_id,
                    crate::DownloadTransfer::MoveToThisDevice(
                        crate::MoveToThisDeviceTransferProgress::of(progress),
                    ),
                );
            })
            .await
            .map_err(|error| TransferError::MoveToThisDevice(Box::new(error)))?;
        Ok(self
            .store
            .call(move |sql| {
                sql.make_device_only(prepared)?;
                entry.finish_on(sql)
            })
            .await?)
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
    /// A pin or a move-to-this-device is stopped through the download queue, which
    /// also holds the ones not yet started. Cancelling an upload cancels the
    /// release's move to the cloud, and its files stay on this device only,
    /// as does ending a failed move. An unpin can't be stopped.
    pub async fn cancel_release_transition(&self, release_id: &str) -> Result<(), TransferError> {
        self.cancel_download(release_id).await?;
        self.cancel_release_upload(release_id).await
    }

    /// Drain a pin's progress channel until it says how the pin ended,
    /// handing its progress to the download queue. On `Failed` the pin's
    /// error is surfaced to the caller. The pin runs on a task of its own,
    /// which writes and ends its queue entry, so dropping this drain stops
    /// neither.
    pub(super) async fn drive_pin(
        &self,
        release_id: &str,
        mut rx: super::pin_transfer::TransferProgressFeed,
    ) -> Result<(), TransferError> {
        use super::pin_transfer::TransferProgress;

        let outcome = loop {
            let Some(progress) = rx.recv().await else {
                break Err(TransferError::Storage(
                    "Pin ended without completion or failure".to_string(),
                ));
            };
            match progress {
                TransferProgress::Progress { progress } => {
                    if !self
                        .downloads
                        .set_active_progress(release_id, crate::DownloadTransfer::Pin(progress))
                    {
                        tracing::warn!(
                            release_id,
                            "ignored download progress for missing active queue row"
                        );
                    }
                }
                TransferProgress::Complete { .. } => break Ok(()),
                TransferProgress::Failed { error, .. } => break Err(error),
            }
        };

        outcome
    }
}

/// Each release file's coven file with the path below the person's folder its
/// copy goes to: the release's folder, then the file's names. Covers keep
/// their coven files: they are bae's own, and every device shows them.
///
/// `original_filename` and `source_folder_name` are synced columns another
/// device may have written, so each path is its names, and coven writes each
/// name through the rule it uses for its own copies (see
/// [`bae_records::stored_name`]): every name is one name inside the person's
/// folder. A release with no folder name makes no file local.
#[cfg(desktop)]
fn local_copy_paths(
    release_id: &str,
    release: bae_records::ReleaseWithFiles,
) -> Result<Vec<(coven::FileId, coven::RelativePath)>, TransferError> {
    let folder = release.source_folder_name.ok_or_else(|| {
        TransferError::Storage(format!(
            "release {release_id} has no source folder name; cannot place its folder"
        ))
    })?;
    if release.files.is_empty() {
        return Err(TransferError::Storage("Release has no files".to_string()));
    }
    Ok(release
        .files
        .iter()
        .map(|file| {
            (file.file, bae_records::stored_name::copy_path(&folder, &file.original_filename))
        })
        .collect())
}
