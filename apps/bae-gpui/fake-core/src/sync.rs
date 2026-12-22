use std::sync::{Arc, Mutex, Weak};

use crate::session_read::SessionRead;
use crate::{FakeAnswers, FakeStorageSetupRun};
use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{CloudSyncSetupCalls, SyncCalls, SyncSubscriptions};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeStream, OwedAnswers, PullQueue};

pub struct FakeSync {
    line: OwedAnswers,
    recorded: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
    uploads_paused: Mutex<SessionRead<bool>>,
    unmetered: Mutex<SessionRead<bool>>,
    current_status: Mutex<BridgeSyncStatusSnapshot>,
    pub replies: Mutex<FakeSyncReplies>,
    setup_run: Mutex<Weak<FakeStorageSetupRun>>,
    pub status: Arc<PullQueue<BridgeSyncStatusSnapshot>>,
    pub indicator: Arc<PullQueue<BridgeSyncIndicator>>,
    pub syncing: Arc<PullQueue<BridgeSyncing>>,
    pub uploading: Arc<PullQueue<Option<BridgeUploadQueueActivity>>>,
    pub pinning: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub moving: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub bars: Arc<FakeStream<BridgeFastValueChange>>,
}

impl FakeSync {
    pub fn open(line: &OwedAnswers) -> Self {
        Self::for_library(
            line,
            Arc::new(Mutex::new(SessionRead::new(Ok(crate::fake_seed().recorded_storage)))),
            Ok(false),
        )
    }

    pub(super) fn for_library(
        line: &OwedAnswers,
        recorded: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
        uploads_paused: Result<bool, BridgeError>,
    ) -> Self {
        let status = PullQueue::new(line, "subscribe_sync_status");
        let current_status = BridgeSyncStatusSnapshot {
            shown: BridgeSyncShown {
                status: BridgeSyncStatusWord::NotSynced,
                status_key: BridgeSyncStatusWord::NotSynced.key().into(),
                short_status_key: BridgeSyncStatusWord::NotSynced.short_key().into(),
                tone: BridgeSyncTone::Neutral,
                cause: None,
                fix: None,
                last_synced: None,
            },
            setup_running: false,
            has_cloud_home: recorded
                .lock()
                .unwrap()
                .get()
                .is_ok_and(|storage| storage.location.is_some()),
            undone_setup: None,
        };
        status.owe(Ok(current_status.clone()));
        let indicator = PullQueue::new(line, "subscribe_sync_indicator");
        indicator.owe(Ok(BridgeSyncIndicator { moving: false, held: false, failure: None }));
        let syncing = PullQueue::new(line, "subscribe_syncing");
        syncing.owe(Ok(BridgeSyncing { syncing: false }));
        let uploading = PullQueue::new(line, "subscribe_uploading_line");
        uploading.owe(Ok(None));
        let pinning = PullQueue::new(line, "subscribe_pinning_line");
        pinning.owe(Ok(None));
        let moving = PullQueue::new(line, "subscribe_moving_to_this_device_line");
        moving.owe(Ok(None));
        let bars = FakeStream::new(line, "feed_activity_bars");
        Self {
            line: line.clone(),
            recorded,
            uploads_paused: Mutex::new(SessionRead::new(uploads_paused)),
            unmetered: Mutex::new(SessionRead::new(Ok(false))),
            current_status: Mutex::new(current_status),
            replies: Mutex::default(),
            setup_run: Mutex::default(),
            status,
            indicator,
            syncing,
            uploading,
            pinning,
            moving,
            bars,
        }
    }

    pub fn subscriptions(&self) -> SyncSubscriptions<FakeStream<BridgeFastValueChange>> {
        SyncSubscriptions {
            status: PulledValues::map(self.status.clone(), std::convert::identity),
            indicator: PulledValues::map(self.indicator.clone(), std::convert::identity),
            syncing: PulledValues::map(self.syncing.clone(), std::convert::identity),
            uploading: PulledValues::map(self.uploading.clone(), std::convert::identity),
            pinning: PulledValues::map(self.pinning.clone(), std::convert::identity),
            moving: PulledValues::map(self.moving.clone(), std::convert::identity),
            bars: self.bars.clone(),
        }
    }
}

pub struct FakeSyncReplies {
    pub setup: Result<(), BridgeError>,
    pub retry: Result<BridgeSyncRetryOutcome, BridgeError>,
    pub reconnect: Result<(), BridgeError>,
    pub outbox: Result<(), BridgeError>,
    pub cancel_transition: Result<(), BridgeError>,
    pub access_key: BridgeAccessKeyOutcome,
    pub sign_in: FakeAnswers<BridgeCloudProvider, ()>,
    pub dropbox_folders: FakeAnswers<(), Vec<BridgeStorageFolder>>,
    pub onedrive_root: FakeAnswers<(), BridgeStorageFolder>,
    pub onedrive_folders: FakeAnswers<BridgeStorageLocation, Vec<BridgeStorageFolder>>,
    pub make_dropbox_folder: FakeAnswers<String, BridgeStorageFolder>,
    pub make_onedrive_folder: FakeAnswers<(BridgeStorageLocation, String), BridgeStorageFolder>,
}

impl Default for FakeSyncReplies {
    fn default() -> Self {
        Self {
            setup: Ok(()),
            retry: Ok(BridgeSyncRetryOutcome::Synced),
            reconnect: Ok(()),
            outbox: Ok(()),
            cancel_transition: Ok(()),
            access_key: BridgeAccessKeyOutcome::Saved { replaced: None },
            sign_in: FakeAnswers::default(),
            dropbox_folders: FakeAnswers::default(),
            onedrive_root: FakeAnswers::default(),
            onedrive_folders: FakeAnswers::default(),
            make_dropbox_folder: FakeAnswers::default(),
            make_onedrive_folder: FakeAnswers::default(),
        }
    }
}

impl FakeSync {
    pub fn set_status(&self, snapshot: BridgeSyncStatusSnapshot) {
        *self.current_status.lock().unwrap() = snapshot.clone();
        self.status.owe(Ok(snapshot));
    }

    pub(super) fn uploads_paused(&self) -> Result<bool, BridgeError> {
        self.uploads_paused.lock().unwrap().get()
    }

    pub async fn get_uploads_paused(&self) -> Result<bool, BridgeError> {
        self.line.call("get_uploads_paused", "", || self.uploads_paused()).await
    }

    pub fn subscribe_uploads_paused(&self) -> Arc<PulledValues<bool>> {
        self.uploads_paused.lock().unwrap().subscribe(&self.line, "subscribe_uploads_paused")
    }

    pub fn subscribe_unmetered_only(&self) -> Arc<PulledValues<bool>> {
        self.unmetered.lock().unwrap().subscribe(&self.line, "subscribe_unmetered_only")
    }

    pub async fn set_sync_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.line
            .write("set_sync_paused", &paused.to_string(), || {
                self.uploads_paused.lock().unwrap().change(|value| {
                    *value = paused;
                    Ok(())
                })
            })
            .await
    }

    pub async fn set_unmetered_only(&self, unmetered: bool) -> Result<(), BridgeError> {
        self.line
            .write("set_unmetered_only", &unmetered.to_string(), || {
                self.unmetered.lock().unwrap().change(|value| {
                    *value = unmetered;
                    Ok(())
                })
            })
            .await
    }

    pub fn trigger_sync(&self) {
        self.line.record_infallible("trigger_sync");
    }

    pub async fn retry_now(&self) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        self.line.call("retry_now", "", || self.replies.lock().unwrap().retry.clone()).await
    }

    pub async fn retry_outbox(&self) -> Result<(), BridgeError> {
        self.line.call("retry_outbox", "", || self.replies.lock().unwrap().outbox.clone()).await
    }

    pub async fn reconnect_sync(&self) -> Result<(), BridgeError> {
        self.line
            .call("reconnect_sync", "", || self.replies.lock().unwrap().reconnect.clone())
            .await
    }

    pub async fn cancel_release_transition(&self, release: String) -> Result<(), BridgeError> {
        self.line
            .call("cancel_release_transition", &release, || {
                self.replies.lock().unwrap().cancel_transition.clone()
            })
            .await
    }

    pub async fn dismiss_undone_storage_setup(&self, operation: i64) -> Result<(), BridgeError> {
        self.line
            .write("dismiss_undone_storage_setup", &operation.to_string(), || {
                let mut snapshot = self.current_status.lock().unwrap();
                if snapshot
                    .undone_setup
                    .as_ref()
                    .is_some_and(|undone| undone.operation == operation)
                {
                    snapshot.undone_setup = None;
                    self.status.owe(Ok(snapshot.clone()));
                }
                Ok(())
            })
            .await
    }

    pub fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        self.line.record_infallible("cancel_storage_setup");
        self.setup_run
            .lock()
            .unwrap()
            .upgrade()
            .map_or(BridgeSetupCancellation::NoSetup, |run| run.cancel())
    }

    pub fn new_storage_setup_run(&self) -> Arc<FakeStorageSetupRun> {
        FakeStorageSetupRun::new(&self.line)
    }

    pub async fn save_sync_config(
        &self,
        config: BridgeSaveSyncConfig,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        let arguments = format!("{}, {}, {}", config.bucket, config.region, config.access_key);
        let location = BridgeStorageLocation::S3 {
            bucket: config.bucket,
            region: config.region,
            endpoint: config.endpoint,
            profile: config.profile,
        };
        self.setup("save_sync_config", &arguments, &run, || {
            Ok((
                location,
                Some(BridgeMemberAccess::S3AccessKey { access_key_id: config.access_key }),
            ))
        })
        .await
    }

    pub async fn setup_oauth_storage(
        &self,
        location: BridgeStorageLocation,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.setup("setup_oauth_storage", &format!("{location:?}"), &run, || {
            if !matches!(
                location,
                BridgeStorageLocation::Dropbox { .. } | BridgeStorageLocation::OneDrive { .. }
            ) {
                return Err(BridgeError::internal(
                    "The fixture needs a Dropbox or OneDrive location",
                ));
            }
            Ok((location, self.recorded.lock().unwrap().get()?.access))
        })
        .await
    }

    pub async fn sign_in_again(
        &self,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.setup("sign_in_again", "", &run, || {
            let storage = self.recorded.lock().unwrap().get()?;
            let location = storage.location.ok_or_else(|| {
                BridgeError::internal("The fixture needs a recorded storage location")
            })?;
            Ok((location, storage.access))
        })
        .await
    }

    fn set_connected(&self, location: BridgeStorageLocation, access: Option<BridgeMemberAccess>) {
        self.recorded
            .lock()
            .unwrap()
            .publish(BridgeRecordedStorage { location: Some(location), access });
        let mut status = self.current_status.lock().unwrap();
        status.has_cloud_home = true;
        status.setup_running = false;
        status.shown.status = BridgeSyncStatusWord::Synced;
        status.shown.status_key = BridgeSyncStatusWord::Synced.key().into();
        status.shown.short_status_key = BridgeSyncStatusWord::Synced.short_key().into();
        self.status.owe(Ok(status.clone()));
    }

    async fn setup(
        &self,
        name: &str,
        arguments: &str,
        run: &Arc<FakeStorageSetupRun>,
        connection: impl FnOnce() -> Result<
            (BridgeStorageLocation, Option<BridgeMemberAccess>),
            BridgeError,
        >,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        {
            let mut active = self.setup_run.lock().unwrap();
            if active.strong_count() != 0 {
                return Err(BridgeError::internal(
                    "The fake already has a storage setup in progress",
                ));
            }
            *active = Arc::downgrade(run);
        }
        let _active = ActiveSetup(&self.setup_run);
        self.line
            .write(name, arguments, || {
                run.complete()?;
                self.replies.lock().unwrap().setup.clone()?;
                let (location, access) = connection()?;
                self.set_connected(location.clone(), access);
                Ok(BridgeStorageSetup { location, restore_code: "SETU-PCOD-E001".into() })
            })
            .await
    }

    pub async fn sign_in(&self, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        self.fixture("sign_in", &provider, |replies| &replies.sign_in).await
    }

    pub async fn dropbox_shared_folders(&self) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        self.fixture("dropbox_shared_folders", &(), |replies| &replies.dropbox_folders).await
    }

    pub async fn onedrive_root(&self) -> Result<BridgeStorageFolder, BridgeError> {
        self.fixture("onedrive_root", &(), |replies| &replies.onedrive_root).await
    }

    pub async fn onedrive_folders(
        &self,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        self.fixture("onedrive_folders", &parent, |replies| &replies.onedrive_folders).await
    }

    pub async fn create_dropbox_shared_folder(
        &self,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        self.fixture("create_dropbox_shared_folder", &name, |replies| &replies.make_dropbox_folder)
            .await
    }

    pub async fn create_onedrive_folder(
        &self,
        parent: BridgeStorageLocation,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        self.fixture("create_onedrive_folder", &(parent, name), |replies| {
            &replies.make_onedrive_folder
        })
        .await
    }

    async fn fixture<K: std::fmt::Debug + PartialEq, T: Clone>(
        &self,
        name: &str,
        key: &K,
        replies: impl FnOnce(&FakeSyncReplies) -> &FakeAnswers<K, T>,
    ) -> Result<T, BridgeError> {
        self.line
            .call(name, &format!("{key:?}"), || {
                replies(&self.replies.lock().unwrap())
                    .get(name, key)?
                    .into_iter()
                    .next()
                    .ok_or_else(|| {
                        BridgeError::internal(format!("The test supplied no answer for {name}"))
                    })?
            })
            .await
    }
}

#[async_trait::async_trait]
impl SyncCalls for FakeSync {
    async fn set_sync_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        FakeSync::set_sync_paused(&self, paused).await
    }

    fn trigger_sync(&self) {
        FakeSync::trigger_sync(self)
    }

    async fn retry_now(self: Arc<Self>) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        FakeSync::retry_now(&self).await
    }

    async fn retry_outbox(self: Arc<Self>) -> Result<(), BridgeError> {
        FakeSync::retry_outbox(&self).await
    }

    async fn cancel_release_transition(
        self: Arc<Self>,
        release: String,
    ) -> Result<(), BridgeError> {
        FakeSync::cancel_release_transition(&self, release).await
    }

    async fn reconnect_sync(self: Arc<Self>) -> Result<(), BridgeError> {
        FakeSync::reconnect_sync(&self).await
    }

    fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        FakeSync::cancel_storage_setup(self)
    }

    async fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> Result<(), BridgeError> {
        FakeSync::dismiss_undone_storage_setup(&self, operation).await
    }

    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        _secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        let (cancelled, _guard) = cancellation.watched();
        self.line
            .write("use_access_key", &access_key, || {
                let outcome = self.replies.lock().unwrap().access_key.clone();
                if matches!(outcome, BridgeAccessKeyOutcome::Cancelled) {
                    assert!(*cancelled.borrow(), "The model cancelled the key check");
                }
                if matches!(outcome, BridgeAccessKeyOutcome::Saved { .. }) {
                    self.recorded.lock().unwrap().change(|storage| {
                        storage.access = Some(BridgeMemberAccess::S3AccessKey {
                            access_key_id: access_key.clone(),
                        });
                        Ok(())
                    })?;
                }
                Ok(outcome)
            })
            .await
    }
}

#[async_trait::async_trait]
impl CloudSyncSetupCalls for FakeSync {
    type Run = FakeStorageSetupRun;

    fn new_storage_setup_run(&self) -> Arc<FakeStorageSetupRun> {
        FakeSync::new_storage_setup_run(self)
    }

    async fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        FakeSync::save_sync_config(&self, config, run).await
    }

    async fn sign_in(self: Arc<Self>, provider: BridgeCloudProvider) -> Result<(), BridgeError> {
        FakeSync::sign_in(&self, provider).await
    }

    async fn sign_in_again(
        self: Arc<Self>,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        FakeSync::sign_in_again(&self, run).await
    }

    async fn setup_oauth_storage(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        FakeSync::setup_oauth_storage(&self, location, run).await
    }

    async fn dropbox_shared_folders(
        self: Arc<Self>,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        FakeSync::dropbox_shared_folders(&self).await
    }

    async fn create_dropbox_shared_folder(
        self: Arc<Self>,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        FakeSync::create_dropbox_shared_folder(&self, name).await
    }

    async fn onedrive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        FakeSync::onedrive_root(&self).await
    }

    async fn onedrive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        FakeSync::onedrive_folders(&self, parent).await
    }

    async fn create_onedrive_folder(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
        name: String,
    ) -> Result<BridgeStorageFolder, BridgeError> {
        FakeSync::create_onedrive_folder(&self, parent, name).await
    }
}

struct ActiveSetup<'a>(&'a Mutex<Weak<FakeStorageSetupRun>>);

impl Drop for ActiveSetup<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap() = Weak::new();
    }
}
