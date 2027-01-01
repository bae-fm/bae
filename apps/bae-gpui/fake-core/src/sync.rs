use std::sync::{Arc, Mutex, Weak};

use crate::session_read::SessionRead;
use crate::{FakeAnswers, FakeStorageSetupRun};
use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    app_cloud_providers, AddDeviceCalls, RestoreCodeCalls, S3KeyCalls, Sync, SyncNudges,
    SyncSources,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::cloud_sync_setup::CloudSyncSetup;

use crate::{FakeKeptLibrary, FakeSettings, FakeStream, OwedAnswers, PullQueue};

/// A sync state worded by core's `status_key`, long and short, drawn in `tone`, with no cause,
/// fix or last sync.
pub fn sync_shown(status_key: &str, tone: BridgeSyncTone) -> BridgeSyncShown {
    BridgeSyncShown {
        status: BridgeMessage::plain(status_key),
        short_status: BridgeMessage::plain(status_key),
        tone,
        cause: None,
        fix: None,
        last_synced: None,
    }
}

/// The status of a library with no storage set up.
pub(crate) fn not_synced() -> BridgeSyncShown {
    sync_shown("core.sync.status.not_synced", BridgeSyncTone::Neutral)
}

/// What the status says of a library recorded at `location`, while sync is stopped by `cause`. A
/// computer that keeps it answers on the local network, unless that is the cause.
fn cloud_home(location: BridgeStorageLocation, cause: Option<&BridgeSyncCause>) -> BridgeCloudHome {
    match location {
        BridgeStorageLocation::OwnComputer { computer: None } => BridgeCloudHome::KeptHere,
        BridgeStorageLocation::OwnComputer { computer: Some(computer) } => {
            let silent = matches!(cause, Some(BridgeSyncCause::ComputerNotReached { .. }));
            let route = (!silent).then_some(BridgeComputerRoute::LocalNetwork);
            BridgeCloudHome::KeptOn { computer, route }
        }
        location => BridgeCloudHome::Recorded { location },
    }
}

type CopyResetSender = async_channel::Sender<Result<BridgeCopyReset, BridgeError>>;

pub struct FakeSync {
    pub(crate) line: OwedAnswers,
    recorded: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
    uploads_paused: Mutex<SessionRead<bool>>,
    /// What the status read says now: a library whose recorded storage can't be read has none.
    current_status: Mutex<Result<BridgeSyncStatusSnapshot, BridgeError>>,
    pub replies: Mutex<FakeSyncReplies>,
    setup_run: Mutex<Weak<FakeStorageSetupRun>>,
    /// Whether this computer keeps the library, which setting it up here makes it do.
    pub(crate) kept: Arc<FakeKeptLibrary>,
    /// Core's decision that this copy is behind, which [`Self::decide_copy_reset`] sends.
    copy_reset: (CopyResetSender, async_channel::Receiver<Result<BridgeCopyReset, BridgeError>>),
    pub status: Arc<PullQueue<BridgeSyncStatusSnapshot>>,
    pub indicator: Arc<PullQueue<BridgeSyncIndicator>>,
    pub syncing: Arc<PullQueue<BridgeSyncing>>,
    pub uploading: Arc<PullQueue<Option<BridgeUploadQueueActivity>>>,
    pub pinning: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub moving: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub metadata: Arc<PullQueue<Option<BridgeMetadataActivity>>>,
    pub bars: Arc<FakeStream<BridgeFastValueChange>>,
}

impl FakeSync {
    pub fn open(line: &OwedAnswers) -> Self {
        Self::for_library(
            line,
            Arc::new(Mutex::new(SessionRead::new(Ok(crate::fake_seed().recorded_storage)))),
            Ok(false),
            not_synced(),
            FakeSyncReplies::default(),
            Arc::default(),
        )
    }

    pub(super) fn for_library(
        line: &OwedAnswers,
        recorded: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
        uploads_paused: Result<bool, BridgeError>,
        shown: BridgeSyncShown,
        replies: FakeSyncReplies,
        kept: Arc<FakeKeptLibrary>,
    ) -> Self {
        let status = PullQueue::new(line, "subscribe_sync_status");
        let current_status = recorded.lock().unwrap().get().map(|recorded| {
            let cloud_home = recorded.location.map_or(BridgeCloudHome::Absent, |location| {
                cloud_home(location, shown.cause.as_ref())
            });
            BridgeSyncStatusSnapshot { shown, setup_running: false, cloud_home, undone_setup: None }
        });
        status.owe(current_status.clone());
        let indicator = PullQueue::new(line, "subscribe_sync_indicator");
        indicator.owe(Ok(BridgeSyncIndicator {
            ring: None,
            held: false,
            metadata_waiting: false,
            failure: None,
            full_disk: None,
        }));
        let syncing = PullQueue::new(line, "subscribe_syncing");
        syncing.owe(Ok(BridgeSyncing { syncing: false }));
        let uploading = PullQueue::new(line, "subscribe_uploading_line");
        uploading.owe(Ok(None));
        let pinning = PullQueue::new(line, "subscribe_pinning_line");
        pinning.owe(Ok(None));
        let moving = PullQueue::new(line, "subscribe_moving_to_this_device_line");
        moving.owe(Ok(None));
        let metadata = PullQueue::new(line, "subscribe_downloading_metadata_line");
        metadata.owe(Ok(None));
        let bars = FakeStream::new(line, "feed_activity_bars");
        Self {
            kept,
            line: line.clone(),
            recorded,
            uploads_paused: Mutex::new(SessionRead::new(uploads_paused)),
            current_status: Mutex::new(current_status),
            replies: Mutex::new(replies),
            setup_run: Mutex::default(),
            copy_reset: async_channel::bounded(1),
            status,
            indicator,
            syncing,
            uploading,
            pinning,
            moving,
            metadata,
            bars,
        }
    }

    /// Has core answer the wait for a copy reset with `decision`.
    pub fn decide_copy_reset(&self, decision: Result<BridgeCopyReset, BridgeError>) {
        self.copy_reset.0.try_send(decision).expect("core decides once");
    }

    /// Waits for core's decision, which may never come, so no settle waits for it.
    async fn copy_reset(&self) -> Result<BridgeCopyReset, BridgeError> {
        self.line.record_infallible("copy_reset");
        self.copy_reset.1.recv().await.expect("the fake keeps its sender")
    }

    pub fn sync_sources(&self) -> SyncSources<FakeStream<BridgeFastValueChange>> {
        SyncSources {
            status: PulledValues::map(self.status.clone(), std::convert::identity),
            indicator: PulledValues::map(self.indicator.clone(), std::convert::identity),
            syncing: PulledValues::map(self.syncing.clone(), std::convert::identity),
            uploading: PulledValues::map(self.uploading.clone(), std::convert::identity),
            pinning: PulledValues::map(self.pinning.clone(), std::convert::identity),
            moving: PulledValues::map(self.moving.clone(), std::convert::identity),
            metadata: PulledValues::map(self.metadata.clone(), std::convert::identity),
            bars: self.bars.clone(),
        }
    }
}

/// What a setup run has reached.
#[derive(Clone)]
pub struct FakeSetupReport {
    /// The step it reports.
    pub progress: BridgeStorageSetupProgress,
    /// Whether it is past its last point to stop.
    pub past_cancel: bool,
}

pub struct FakeSyncReplies {
    /// Where the setup offers to keep a library.
    pub providers: Vec<BridgeCloudProvider>,
    pub setup: Result<(), BridgeError>,
    /// What each setup run reports as it starts, for a run that the test keeps waiting.
    pub setup_report: Option<FakeSetupReport>,
    pub retry: Result<BridgeSyncRetryOutcome, BridgeError>,
    pub reconnect: Result<(), BridgeError>,
    pub outbox: Result<(), BridgeError>,
    /// What pausing or resuming uploads answers.
    pub pause: Result<(), BridgeError>,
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
            providers: app_cloud_providers(),
            setup: Ok(()),
            setup_report: None,
            retry: Ok(BridgeSyncRetryOutcome::Synced),
            reconnect: Ok(()),
            outbox: Ok(()),
            pause: Ok(()),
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
        *self.current_status.lock().unwrap() = Ok(snapshot.clone());
        self.status.owe(Ok(snapshot));
    }

    pub(super) fn uploads_paused(&self) -> Result<bool, BridgeError> {
        self.uploads_paused.lock().unwrap().get()
    }

    pub fn subscribe_uploads_paused(&self) -> Arc<PulledValues<bool>> {
        self.uploads_paused.lock().unwrap().subscribe(&self.line, "subscribe_uploads_paused")
    }

    pub async fn set_sync_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.line
            .write("set_sync_paused", &paused.to_string(), || {
                self.replies.lock().unwrap().pause.clone()?;
                self.uploads_paused.lock().unwrap().change(|value| {
                    *value = paused;
                    Ok(())
                })
            })
            .await
    }

    pub fn trigger_sync(&self) {
        self.line.record_infallible("trigger_sync");
    }

    pub async fn retry_now(&self) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        self.line.write("retry_now", "", || self.replies.lock().unwrap().retry.clone()).await
    }

    pub async fn retry_outbox(&self) -> Result<(), BridgeError> {
        self.line.write("retry_outbox", "", || self.replies.lock().unwrap().outbox.clone()).await
    }

    pub async fn reconnect_sync(&self) -> Result<(), BridgeError> {
        self.line
            .write("reconnect_sync", "", || self.replies.lock().unwrap().reconnect.clone())
            .await
    }

    pub async fn cancel_release_transition(&self, release: String) -> Result<(), BridgeError> {
        self.line
            .write("cancel_release_transition", &release, || {
                self.replies.lock().unwrap().cancel_transition.clone()
            })
            .await
    }

    pub async fn dismiss_undone_storage_setup(&self, operation: i64) -> Result<(), BridgeError> {
        self.line
            .write("dismiss_undone_storage_setup", &operation.to_string(), || {
                let mut current = self.current_status.lock().unwrap();
                let snapshot = current.as_mut().map_err(|error| error.clone())?;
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
        let run = FakeStorageSetupRun::new(&self.line);
        if let Some(report) = self.replies.lock().unwrap().setup_report.clone() {
            run.report(report.progress);
            if report.past_cancel {
                run.finish_setup();
            }
        }
        run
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

    /// Records the storage the library is connected to, as core does once it has it.
    pub fn set_connected(
        &self,
        location: BridgeStorageLocation,
        access: Option<BridgeMemberAccess>,
    ) {
        self.recorded
            .lock()
            .unwrap()
            .publish(BridgeRecordedStorage { location: Some(location.clone()), access });
        let mut current = self.current_status.lock().unwrap();
        let status = current.as_mut().expect("a storage setup runs on a library with a status");
        status.cloud_home = cloud_home(location, None);
        status.setup_running = false;
        status.shown.status = BridgeMessage::plain("core.sync.synced");
        status.shown.short_status = BridgeMessage::plain("core.sync.synced");
        status.shown.cause = None;
        status.shown.fix = None;
        self.status.owe(Ok(status.clone()));
    }

    pub async fn keep_library_here(
        &self,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageLocation, BridgeError> {
        let kept_here = BridgeStorageLocation::OwnComputer { computer: None };
        let setup = self.setup("keep_library_here", "", &run, || Ok((kept_here, None))).await?;
        self.kept.begin();
        Ok(setup.location)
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
        self.line
            .write("sign_in", &format!("{provider:?}"), || {
                self.reply("sign_in", &provider, |replies| &replies.sign_in)
            })
            .await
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
        self.line.call(name, &format!("{key:?}"), || self.reply(name, key, replies)).await
    }

    /// The answer the test supplied to the call `name` with `key`.
    fn reply<K: std::fmt::Debug + PartialEq, T: Clone>(
        &self,
        name: &str,
        key: &K,
        replies: impl FnOnce(&FakeSyncReplies) -> &FakeAnswers<K, T>,
    ) -> Result<T, BridgeError> {
        replies(&self.replies.lock().unwrap()).first(name, key)
    }
}

/// The fake library's [`Sync`]: each call goes to the fake of the bridge object that answers it.
pub struct FakeAppHandleSync {
    settings: Arc<FakeSettings>,
}

impl FakeAppHandleSync {
    pub(super) fn new(settings: Arc<FakeSettings>) -> Self {
        Self { settings }
    }
}

impl Sync for FakeAppHandleSync {
    type Run = FakeStorageSetupRun;

    async fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.settings.sync().save_sync_config(config, run).await
    }

    fn follow_storage_setup(&self) -> Arc<FakeStorageSetupRun> {
        self.settings.sync().new_storage_setup_run()
    }

    fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        self.settings.sync().cancel_storage_setup()
    }

    async fn copy_reset(self: Arc<Self>) -> Result<BridgeCopyReset, BridgeError> {
        self.settings.sync().copy_reset().await
    }

    async fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> Result<(), BridgeError> {
        self.settings.sync().dismiss_undone_storage_setup(operation).await
    }

    async fn remove_member(self: Arc<Self>, member: String) -> Result<(), BridgeError> {
        self.settings.members.remove_member(member).await
    }

    async fn remove_device(
        self: Arc<Self>,
        device: u64,
    ) -> Result<BridgeDeviceRemoval, BridgeError> {
        self.settings.members.remove_device(device).await
    }

    async fn confirm_device_cut_off(
        self: Arc<Self>,
        device: u64,
    ) -> Result<BridgeDeviceCutOff, BridgeError> {
        self.settings.members.confirm_device_cut_off(device).await
    }

    async fn set_member_role(
        self: Arc<Self>,
        member: String,
        role: BridgeMemberRole,
    ) -> Result<(), BridgeError> {
        self.settings.members.set_member_role(member, role).await
    }

    async fn acknowledge_admin_change(self: Arc<Self>, operation: i64) -> Result<(), BridgeError> {
        self.settings.members.acknowledge_admin_change(operation).await
    }

    async fn dismiss_refused_invite(self: Arc<Self>, operation: i64) -> Result<(), BridgeError> {
        self.settings.members.dismiss_refused_invite(operation).await
    }

    async fn invite_member(
        self: Arc<Self>,
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ) -> Result<String, BridgeError> {
        self.settings.members.invite_member(role, access, lifetime).await
    }

    async fn approve_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.settings.members.approve_join_request(request).await
    }

    async fn decline_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.settings.members.decline_join_request(request).await
    }

    async fn cancel_invite(self: Arc<Self>, invite: String) -> Result<(), BridgeError> {
        self.settings.members.cancel_invite(invite).await
    }

    async fn set_history_sharing(
        self: Arc<Self>,
        sharing: BridgeHistorySharing,
    ) -> Result<(), BridgeError> {
        self.settings.members.set_history_sharing(sharing).await
    }

    async fn rename_profile(self: Arc<Self>, name: String) -> Result<(), BridgeError> {
        self.settings.members.rename_profile(name).await
    }

    async fn set_avatar(self: Arc<Self>, bytes: Option<Vec<u8>>) -> Result<(), BridgeError> {
        self.settings.members.set_avatar(bytes).await
    }

    async fn retry_outbox(self: Arc<Self>) -> Result<(), BridgeError> {
        self.settings.sync().retry_outbox().await
    }

    async fn rename_library(self: Arc<Self>, name: String) -> Result<(), BridgeError> {
        self.settings.library_name.rename_library(name).await
    }

    async fn cancel_release_transition(
        self: Arc<Self>,
        release_id: String,
    ) -> Result<(), BridgeError> {
        self.settings.sync().cancel_release_transition(release_id).await
    }

    async fn set_sync_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.settings.sync().set_sync_paused(paused).await
    }

    async fn reconnect_sync(self: Arc<Self>) -> Result<(), BridgeError> {
        self.settings.sync().reconnect_sync().await
    }

    async fn set_max_concurrent_uploads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        self.settings.config.set_max_concurrent_uploads(count).await
    }
}

impl SyncNudges for FakeAppHandleSync {
    fn trigger_sync(&self) {
        self.settings.sync().trigger_sync()
    }

    async fn retry_now(self: Arc<Self>) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        self.settings.sync().retry_now().await
    }
}

impl AddDeviceCalls for FakeAppHandleSync {
    async fn add_device(self: Arc<Self>) -> Result<BridgeAddDevice, BridgeError> {
        self.settings.pairing.clone().add_device().await
    }

    async fn end_add_device(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.settings.pairing.clone().end_add_device(id).await
    }

    async fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> Result<(), BridgeError> {
        self.settings.pairing.clone().decide_add_device(request, approve).await
    }
}

impl RestoreCodeCalls for FakeAppHandleSync {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        self.settings.restore.clone().generate_restore_code().await
    }
}

impl S3KeyCalls for FakeAppHandleSync {
    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        self.settings.sync().use_access_key(access_key, secret_key, cancellation).await
    }
}

impl S3KeyCalls for FakeSync {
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

impl CloudSyncSetup for FakeSync {
    type Run = FakeStorageSetupRun;

    fn providers(&self) -> Vec<BridgeCloudProvider> {
        self.replies.lock().unwrap().providers.clone()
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

    async fn connect(
        self: Arc<Self>,
        location: BridgeStorageLocation,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        FakeSync::setup_oauth_storage(&self, location, run).await
    }

    async fn keep_library_here(
        self: Arc<Self>,
        run: Arc<FakeStorageSetupRun>,
    ) -> Result<BridgeStorageLocation, BridgeError> {
        FakeSync::keep_library_here(&self, run).await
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

    async fn one_drive_root(self: Arc<Self>) -> Result<BridgeStorageFolder, BridgeError> {
        FakeSync::onedrive_root(&self).await
    }

    async fn one_drive_folders(
        self: Arc<Self>,
        parent: BridgeStorageLocation,
    ) -> Result<Vec<BridgeStorageFolder>, BridgeError> {
        FakeSync::onedrive_folders(&self, parent).await
    }

    async fn create_one_drive_folder(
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
