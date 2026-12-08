use super::*;
use tracing::warn;

impl LibraryManager {
    /// Create the library manager over the library's opened store, with the
    /// services it drives, after the store's opening steps. `closing` ends
    /// its tasks when it closes, and closing the manager closes `transfers`.
    pub(crate) fn new(
        store: Store,
        preferences: bae_preferences::PreferencesRow,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        membership: bae_members::Membership,
        sync_status: SyncStatus,
        app_dir: bae_app_dir::AppDir,
        clock: ClockRef,
        ids: IdSourceRef,
        files: coven::FileBudget,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        tiles: bae_pictures::tile_cache::PictureTiles,
        remote_images: bae_catalogs::remote_image::RemoteImageCache,
        transfers: bae_transfers::Transfers,
        closing: tokio_util::sync::CancellationToken,
    ) -> Self {
        LibraryManager {
            tasks: bae_diagnostics::OwnedTasks::new(
                diagnostics.clone(),
                runtime_handle.clone(),
                closing.clone(),
            ),
            closing,
            store,
            preferences,
            records,
            profiles,
            membership,
            sync_status,
            app_dir,
            tiles,
            remote_images,
            clock,
            ids,
            files,
            diagnostics,
            runtime_handle,
            transfers,
        }
    }

    /// Run `task` on the manager's runtime until it ends or the manager closes.
    /// Nothing awaits it, so a panic in it is reported as a bug here, and
    /// `on_panic` then ends what the task served, so its reader sees it end.
    /// A library that has closed starts nothing and says so to the caller.
    pub(crate) fn spawn_supervised_task<F>(
        &self,
        task_name: &'static str,
        task: F,
        on_panic: impl FnOnce(Bug) + Send + 'static,
    ) -> Result<(), LibraryError>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.tasks
            .spawn_supervised(task_name, task, on_panic)
            .map_err(|closed| LibraryError::Closed(closed.0))
    }

    /// `spawn_supervised_task` for a task its owner stops too: it
    /// runs until it ends, `stop` is cancelled, or the manager closes.
    pub fn spawn_stoppable_task<F>(
        &self,
        task_name: &'static str,
        stop: crate::CancellationToken,
        task: F,
        on_panic: impl FnOnce(Bug) + Send + 'static,
    ) -> Result<(), LibraryError>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.spawn_supervised_task(
            task_name,
            async move {
                stop.run_until_cancelled(task).await;
            },
            on_panic,
        )
    }

    /// `query` as a subscription a surface reads by pulling its values,
    /// which closing the library ends before the store closes: a read waiting
    /// on it then answers that it was cancelled, and it takes no more
    /// requests. One opened while the library closes is cancelled from the
    /// start.
    pub fn until_closed<Request, Projection, E>(
        &self,
        query: coven::ReconfigurableLiveQuery<Request, Projection, E>,
    ) -> bae_store::live_query::CancellableLiveQuery<Request, Projection, E>
    where
        Request: Clone + PartialEq + Send + Sync + 'static,
        Projection: Clone + PartialEq + Send + 'static,
        E: From<coven::DbError> + coven::task::CarriesBug + Send + 'static,
    {
        bae_store::live_query::CancellableLiveQuery::new(
            query,
            self.closing.child_token(),
            self.bugs(),
            self.store.unreturned_results(),
        )
    }

    /// `query`'s values for a surface to pull, which closing the library ends
    /// before the store closes: a pull waiting on it then answers that it was
    /// cancelled. One opened while the library closes is cancelled from the
    /// start.
    pub fn values_until_closed<T: Clone + PartialEq + Send + 'static>(
        &self,
        query: impl bae_store::live_query::IntoLiveSource<T>,
    ) -> bae_store::live_query::LiveValues<T> {
        bae_store::live_query::LiveValues::new(
            query,
            self.closing.child_token(),
            self.bugs(),
            self.store.unreturned_results(),
        )
    }

    /// Close the library: stop the sync loop, end every background task the
    /// manager runs, every subscription `until_closed` made, and the
    /// transfers' workers and file operations, then close
    /// the store, so when this returns nothing of the manager holds a file in
    /// the library directory and nothing reads the closed store. The services
    /// built on the manager (playback, import) end their own work when they
    /// are dropped.
    pub async fn close(&self) -> Result<(), LibraryError> {
        self.close_reporting(&|_| ()).await
    }

    /// [`Self::close`], telling `steps` as each step starts.
    pub async fn close_reporting(
        &self,
        steps: &(dyn Fn(crate::ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryError> {
        steps(crate::ClosingStep::StoppingSync);
        if let Err(error) = self.store.stop_sync().await {
            warn!(%error, "stopping sync as the library closes failed");
        }
        steps(crate::ClosingStep::FinishingWork);
        self.tasks.close().await;
        self.transfers.close().await;
        steps(crate::ClosingStep::ClosingStore);
        self.store.close().await?;
        Ok(())
    }

    /// Where a bug a coven call or live query carries goes as it arrives:
    /// the crash reporter.
    pub(crate) fn bugs(&self) -> coven::task::BugSinkRef {
        self.diagnostics.bug_sink()
    }

    /// Report a bug to the log and the platform's crash reporter.
    pub fn report_bug(&self, operation: &str, error: &dyn std::fmt::Display) {
        self.diagnostics.report_bug(operation, error);
    }

    /// Report work that panicked apart from its caller as a bug, and hand the
    /// failure back for the caller's own error.
    pub fn bug(
        &self,
        failed: bae_util::task_failure::TaskFailed,
    ) -> bae_util::task_failure::TaskFailed {
        self.diagnostics.bug(failed)
    }

    /// Run `work`, named `operation`, on the blocking pool, its panic
    /// reported as a bug whether or not its caller still waits
    /// ([`Diagnostics::blocking`]).
    pub async fn blocking<T: Send + 'static>(
        &self,
        operation: &'static str,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, bae_util::task_failure::TaskFailed> {
        self.diagnostics.blocking(operation, work).await
    }

    /// Report `bug`, work that panicked, and hand it back for the caller's
    /// own error, as [`Self::bug`] does for a join.
    pub fn panicked(&self, bug: Bug) -> Bug {
        self.diagnostics.panicked(bug)
    }

    /// Follow the sync status to log its failure and report a failed pass,
    /// each once, as it appears or changes. Call once after construction,
    /// with a tokio runtime available.
    pub fn start(&self) -> Result<(), LibraryError> {
        let mut statuses = self.subscribe_sync_status();
        let lm = self.clone();
        self.spawn_supervised_task(
            "sync status follower",
            async move {
                let mut last: Option<bae_sync_status::SyncStatusSnapshot> = None;
                while let Some(read) = statuses.next().await {
                    let snapshot = match read {
                        Ok(snapshot) => snapshot,
                        Err(error) => {
                            warn!(%error, "could not read the sync status");
                            continue;
                        }
                    };
                    lm.follow_sync_status(last.as_ref(), &snapshot);
                    last = Some(snapshot);
                }
            },
            |failed| {
                tracing::error!(error = %failed, "the sync status follower ended");
            },
        )
    }

    /// Log a failure coven doesn't log itself, and report a failed pass to
    /// diagnostics, when `snapshot` brings it after `last`.
    fn follow_sync_status(
        &self,
        last: Option<&bae_sync_status::SyncStatusSnapshot>,
        snapshot: &bae_sync_status::SyncStatusSnapshot,
    ) {
        if let Some(bae_diagnostics::UiError::Diagnostic { category, detail }) =
            snapshot.failure_to_log(last)
        {
            tracing::warn!(?category, "sync failure: {detail}");
        }
        let failed = |snapshot: &bae_sync_status::SyncStatusSnapshot| match snapshot.shown_pass() {
            Some(coven::LastPass::Failed { error, .. }) => Some(error.clone()),
            _ => None,
        };
        if failed(snapshot).is_some() && last.and_then(failed) != failed(snapshot) {
            if let Some(provider) = snapshot.provider() {
                self.diagnostics.event(TelemetryEvent::SyncFailed {
                    provider,
                    operation: SyncOperation::Cycle,
                });
            }
        }
    }

    /// Follow the sync status: one live query that joins coven's sync state
    /// to the library's rows.
    pub fn subscribe_sync_status(
        &self,
    ) -> bae_store::live_results::LiveResults<
        coven::LiveQuery<bae_sync_status::SyncStatusSnapshot, bae_store::DbError>,
    > {
        self.store.results(bae_sync_status::subscribe_sync_status(&self.store))
    }

    /// How far and how fast each release with files being sent goes, and
    /// the files being sent together, told as each one moves.
    pub fn watch_outbox_transfers(&self) -> crate::OutboxTransfersWatch {
        crate::OutboxTransfersWatch::of(
            bae_store::live_results::LiveResults::new(
                self.records.subscribe_sending_uploads(),
                self.bugs(),
                self.store.unreturned_results(),
            ),
            self.store.subscribe_upload_transfers(),
            self.clock.clone(),
            self.diagnostics.clone(),
        )
    }

    /// A watch of every Activity transfer line's bar, each from its own watch.
    pub fn watch_activity_bars(&self) -> crate::ActivityBarsWatch {
        crate::ActivityBarsWatch::of(
            self.watch_upload_bar(),
            self.watch_download_bar(bae_transfers::DownloadKind::Pin),
            self.watch_download_bar(bae_transfers::DownloadKind::MoveToThisDevice),
        )
    }

    /// A watch that computes the Uploading line's bar again whenever its
    /// rows' live query reruns or a file's upload moves.
    pub fn watch_upload_bar(&self) -> crate::UploadBarWatch {
        crate::UploadBarWatch::of(
            bae_store::live_results::LiveResults::new(
                bae_views::subscribe_upload_bar(&self.store),
                self.bugs(),
                self.store.unreturned_results(),
            ),
            self.store.subscribe_upload_transfers(),
        )
    }

    /// A watch that computes the bar of the download line of `kind` again
    /// whenever its rows' live query reruns or the progress of a release
    /// downloading as `kind` moves.
    pub fn watch_download_bar(&self, kind: bae_transfers::DownloadKind) -> crate::DownloadBarWatch {
        crate::DownloadBarWatch::of(
            kind,
            bae_store::live_results::LiveResults::new(
                bae_views::subscribe_download_bar(&self.store, kind),
                self.bugs(),
                self.store.unreturned_results(),
            ),
            self.transfers.watch_download_transfers(),
        )
    }

    /// How far each file being sent has got, by file, told as each one
    /// moves.
    pub fn watch_upload_file_transfers(&self) -> crate::FileTransfersWatch {
        crate::FileTransfersWatch::of(self.store.subscribe_upload_transfers())
    }

    /// How far each file being downloaded to keep whole has got, by file,
    /// told as each one moves.
    pub fn watch_pin_file_transfers(&self) -> crate::FileTransfersWatch {
        crate::FileTransfersWatch::of(self.store.subscribe_download_file_transfers())
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
