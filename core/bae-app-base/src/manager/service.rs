use super::*;
use tracing::warn;

impl LibraryManager {
    /// Create the library manager over the library's opened store, with the
    /// services it drives, after the store's opening steps. `closing` ends
    /// its tasks when it closes, and closing the manager closes `transfers`.
    pub(crate) fn new(
        store: Store,
        records: bae_records::Records,
        #[cfg(any(test, feature = "test-utils", debug_assertions))] profiles: bae_members::Profiles,
        sync_status: SyncStatus,
        full_disk: std::sync::Arc<bae_sync_status::FullDiskWriter>,
        app_dir: bae_app_dir::AppDir,
        #[cfg(any(test, feature = "test-utils", debug_assertions))] clock: ClockRef,
        #[cfg(any(test, feature = "test-utils", debug_assertions))] ids: IdSourceRef,
        files: coven::FileBudget,
        diagnostics: Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        tiles: bae_local_cache::tiles::PictureTiles,
        #[cfg(desktop)] remote_images: bae_local_cache::images::RemoteImageCache,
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
            records,
            #[cfg(any(test, feature = "test-utils", debug_assertions))]
            profiles,
            sync_status,
            full_disk,
            app_dir,
            tiles,
            before_reset_deletion: tokio::sync::watch::channel(None).0,
            #[cfg(desktop)]
            remote_images,
            #[cfg(any(test, feature = "test-utils", debug_assertions))]
            clock,
            #[cfg(any(test, feature = "test-utils", debug_assertions))]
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
            self.store.undelivered_changes(),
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
            self.store.undelivered_changes(),
        )
    }

    /// The count of the store's changes on their way, for a list view, which
    /// counts what it sends its screen beside its reads.
    pub fn undelivered_changes(&self) -> bae_store::live_query::UndeliveredChanges {
        self.store.undelivered_changes()
    }

    /// Close the library: end every background task the manager runs, every
    /// subscription `until_closed` made, and the transfers' workers and file
    /// operations, then close the store, so when this returns nothing of the
    /// manager holds a file in the library directory and nothing reads the
    /// closed store. The services built on the manager (playback, import) end
    /// their own work when they are dropped.
    ///
    /// Closing the store stops sync and drops every call of coven's that
    /// waits on the provider, so the close waits for no answer from it.
    pub async fn close(&self) -> Result<(), LibraryError> {
        self.close_reporting(&|_| ()).await
    }

    /// [`Self::close`], telling `steps` as each step starts.
    pub async fn close_reporting(
        &self,
        steps: &(dyn Fn(crate::ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryError> {
        steps(crate::ClosingStep::FinishingWork);
        self.end_work().await;
        steps(crate::ClosingStep::ClosingStore);
        self.store.close().await?;
        Ok(())
    }

    /// End the manager's tasks, the transfers and the full disk's writer, which
    /// a close and a removal each do before they end the store.
    pub(super) async fn end_work(&self) {
        self.tasks.close().await;
        self.transfers.close().await;
        // Each of the above can hear of a full disk, so this comes after them.
        self.full_disk.close().await;
    }

    /// Where a bug a coven call or live query carries goes as it arrives:
    /// the crash reporter.
    pub(crate) fn bugs(&self) -> coven::task::BugSinkRef {
        self.diagnostics.bug_sink()
    }

    /// Report a bug to the log and the platform's crash reporter.
    pub fn report_bug(&self, operation: &'static str, error: &dyn bae_diagnostics::TypedError) {
        self.diagnostics.report_bug(operation, error);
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
        if let Some(bae_diagnostics::UiError::Diagnostic { category, detail, .. }) =
            snapshot.failure_to_log(last)
        {
            tracing::warn!(?category, "sync failure: {detail}");
        }
        let failed = |snapshot: &bae_sync_status::SyncStatusSnapshot| match snapshot.shown_pass() {
            Some(coven::LastPass::Failed { error, .. }) => Some(error.clone()),
            _ => None,
        };
        if failed(snapshot).is_some() && last.and_then(failed) != failed(snapshot) {
            match snapshot.provider() {
                Some(provider) => self.diagnostics.event(TelemetryEvent::SyncFailed {
                    provider,
                    operation: SyncOperation::Cycle,
                }),
                None => tracing::warn!(
                    "a sync pass failed with no recorded storage location, \
                     so diagnostics gets no report"
                ),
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

    /// A watch of every Activity line's bar, each from its own watch.
    pub fn watch_activity_bars(&self) -> crate::ActivityBarsWatch {
        crate::ActivityBarsWatch::of(
            self.watch_upload_bar(),
            self.watch_download_bar(bae_transfers::DownloadKind::Pin),
            self.watch_download_bar(bae_transfers::DownloadKind::MoveToThisDevice),
            self.watch_syncing_bar(),
        )
    }

    /// A watch that computes the Syncing changes line's bar again whenever its
    /// picture batch's live query reruns, or a file's upload or the pass's
    /// progress moves it.
    pub fn watch_syncing_bar(&self) -> crate::SyncingBarWatch {
        crate::SyncingBarWatch::of(
            bae_store::live_results::LiveResults::new(
                bae_views::subscribe_picture_bar(&self.store),
                self.bugs(),
                self.store.undelivered_changes(),
            ),
            self.store.subscribe_upload_transfers(),
            self.store.subscribe_pass_progress(),
        )
    }

    /// A watch that computes the Uploading line's bar again whenever its
    /// rows' live query reruns or a file's upload moves.
    pub fn watch_upload_bar(&self) -> crate::UploadBarWatch {
        crate::UploadBarWatch::of(
            bae_store::live_results::LiveResults::new(
                bae_views::subscribe_upload_bar(&self.store),
                self.bugs(),
                self.store.undelivered_changes(),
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
                self.store.undelivered_changes(),
            ),
            self.transfers.watch_download_transfers(),
        )
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
