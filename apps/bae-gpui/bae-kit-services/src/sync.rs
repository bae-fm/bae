use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAccessKeyOutcome, BridgeAddDevice, BridgeAddDeviceRequest, BridgeCancellation,
    BridgeCopyReset, BridgeDeviceCutOff, BridgeDeviceRemoval, BridgeError, BridgeHistorySharing,
    BridgeInviteAccess, BridgeInviteLifetime, BridgeJoinRequest, BridgeMemberRole,
    BridgeRestoreCodeShare, BridgeSaveSyncConfig, BridgeSettings, BridgeSetupCancellation,
    BridgeStorageSetup, BridgeStorageSetupRun, BridgeSync, BridgeSyncRetryOutcome,
};

use crate::{AddDeviceCalls, RestoreCodeCalls, S3KeyCalls, StorageSetupRun};

/// The open library's sync, storage setup, membership, invite, profile and library name calls.
///
/// A caller can take some of them without the rest: the requests to sync now ([`SyncNudges`]),
/// and the calls that Add Device's pairing, the restore code and the S3 key replacement make
/// ([`AddDeviceCalls`], [`RestoreCodeCalls`] and [`S3KeyCalls`]).
pub trait Sync:
    SyncNudges + AddDeviceCalls + RestoreCodeCalls + S3KeyCalls + Send + std::marker::Sync + 'static
{
    /// One storage setup, which the view that shows it follows.
    type Run: StorageSetupRun;

    /// Connect an S3 bucket as this library's storage, registering this device under its name,
    /// each step written into the setup's stream.
    fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<Self::Run>,
    ) -> impl Future<Output = Result<BridgeStorageSetup, BridgeError>> + Send + 'static;
    /// A new storage setup to follow, for the view that shows the setup.
    fn follow_storage_setup(&self) -> Arc<Self::Run>;
    /// Cancel the running storage setup. Before its point of no return it is undone and its call
    /// answers `BridgeError::Cancelled`; past it, it finishes, and Cancel no longer applies.
    fn cancel_storage_setup(&self) -> BridgeSetupCancellation;
    /// Returns once, when core decides that this copy is behind another installation of its
    /// device and must reset. Fails as cancelled when the library closes first.
    fn copy_reset(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeCopyReset, BridgeError>> + Send + 'static;
    /// Dismiss the storage setup the sync status shows ended undone, by its operation.
    fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn remove_member(
        self: Arc<Self>,
        member: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn remove_device(
        self: Arc<Self>,
        device: u64,
    ) -> impl Future<Output = Result<BridgeDeviceRemoval, BridgeError>> + Send + 'static;
    /// The person did the provider step for a device they removed: nothing it sent can land any
    /// more.
    fn confirm_device_cut_off(
        self: Arc<Self>,
        device: u64,
    ) -> impl Future<Output = Result<BridgeDeviceCutOff, BridgeError>> + Send + 'static;
    fn set_member_role(
        self: Arc<Self>,
        member: String,
        role: BridgeMemberRole,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Dismiss a finished admin change by its operation.
    fn acknowledge_admin_change(
        self: Arc<Self>,
        operation: i64,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Dismiss an invite a sharing refusal ended, by its operation.
    fn dismiss_refused_invite(
        self: Arc<Self>,
        operation: i64,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Invite a person in the role chosen, with the access they reach storage with, for the
    /// lifetime chosen; answers the new invite's id, which the open invites list from its write
    /// on. The person types their own name when they join.
    fn invite_member(
        self: Arc<Self>,
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
    fn approve_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn decline_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn cancel_invite(
        self: Arc<Self>,
        invite: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_history_sharing(
        self: Arc<Self>,
        sharing: BridgeHistorySharing,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Rename this device's person's profile, which everyone in the library sees.
    fn rename_profile(
        self: Arc<Self>,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set this device's person's avatar to the image in the bytes, or clear it with `None`.
    /// Everyone in the library sees the new avatar.
    fn set_avatar(
        self: Arc<Self>,
        bytes: Option<Vec<u8>>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn retry_outbox(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn rename_library(
        self: Arc<Self>,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn cancel_release_transition(
        self: Arc<Self>,
        release_id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_sync_paused(
        self: Arc<Self>,
        paused: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn reconnect_sync(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    fn set_max_concurrent_uploads(
        self: Arc<Self>,
        count: u32,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

/// The requests that ask sync to run now. Only the person's retry waits for the pass it asks
/// for; the sync status reports what the others did.
pub trait SyncNudges: Send + std::marker::Sync + 'static {
    /// Ask for a pass, leaving every backoff in place: bae's own triggers.
    fn trigger_sync(&self);
    /// The person asked to retry everything now: ends every ordinary backoff and syncs. Pulling
    /// to refresh calls it, and returns once the first pass after it ends, with what came of it.
    fn retry_now(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeSyncRetryOutcome, BridgeError>> + Send + 'static;
}

/// [`Sync`] on the open library: a facet of its handle, over the calls of its sync and its
/// settings.
pub struct AppHandleSync {
    sync: Arc<BridgeSync>,
    settings: Arc<BridgeSettings>,
}

impl AppHandleSync {
    pub(crate) fn new(sync: Arc<BridgeSync>, settings: Arc<BridgeSettings>) -> Self {
        Self { sync, settings }
    }
}

impl Sync for AppHandleSync {
    type Run = BridgeStorageSetupRun;

    async fn save_sync_config(
        self: Arc<Self>,
        config: BridgeSaveSyncConfig,
        run: Arc<BridgeStorageSetupRun>,
    ) -> Result<BridgeStorageSetup, BridgeError> {
        self.sync.clone().save_sync_config(config, Some(run)).await
    }

    fn follow_storage_setup(&self) -> Arc<BridgeStorageSetupRun> {
        self.sync.new_storage_setup_run()
    }

    fn cancel_storage_setup(&self) -> BridgeSetupCancellation {
        self.sync.cancel_storage_setup()
    }

    async fn copy_reset(self: Arc<Self>) -> Result<BridgeCopyReset, BridgeError> {
        self.sync.clone().copy_reset().await
    }

    async fn dismiss_undone_storage_setup(
        self: Arc<Self>,
        operation: i64,
    ) -> Result<(), BridgeError> {
        self.sync.clone().dismiss_undone_storage_setup(operation).await
    }

    async fn remove_member(self: Arc<Self>, member: String) -> Result<(), BridgeError> {
        self.settings.clone().remove_member(member).await
    }

    async fn remove_device(
        self: Arc<Self>,
        device: u64,
    ) -> Result<BridgeDeviceRemoval, BridgeError> {
        self.settings.clone().remove_device(device).await
    }

    async fn confirm_device_cut_off(
        self: Arc<Self>,
        device: u64,
    ) -> Result<BridgeDeviceCutOff, BridgeError> {
        self.settings.clone().confirm_device_cut_off(device).await
    }

    async fn set_member_role(
        self: Arc<Self>,
        member: String,
        role: BridgeMemberRole,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_member_role(member, role).await
    }

    async fn acknowledge_admin_change(self: Arc<Self>, operation: i64) -> Result<(), BridgeError> {
        self.settings.clone().acknowledge_admin_change(operation).await
    }

    async fn dismiss_refused_invite(self: Arc<Self>, operation: i64) -> Result<(), BridgeError> {
        self.settings.clone().dismiss_refused_invite(operation).await
    }

    async fn invite_member(
        self: Arc<Self>,
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ) -> Result<String, BridgeError> {
        self.settings.clone().invite_member(role, access, lifetime).await
    }

    async fn approve_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().approve_join_request(request).await
    }

    async fn decline_join_request(
        self: Arc<Self>,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().decline_join_request(request).await
    }

    async fn cancel_invite(self: Arc<Self>, invite: String) -> Result<(), BridgeError> {
        self.settings.clone().cancel_invite(invite).await
    }

    async fn set_history_sharing(
        self: Arc<Self>,
        sharing: BridgeHistorySharing,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_history_sharing(sharing).await
    }

    async fn rename_profile(self: Arc<Self>, name: String) -> Result<(), BridgeError> {
        self.settings.clone().rename_profile(name).await
    }

    async fn set_avatar(self: Arc<Self>, bytes: Option<Vec<u8>>) -> Result<(), BridgeError> {
        self.settings.clone().set_avatar(bytes).await
    }

    async fn retry_outbox(self: Arc<Self>) -> Result<(), BridgeError> {
        self.sync.clone().retry_outbox().await
    }

    async fn rename_library(self: Arc<Self>, name: String) -> Result<(), BridgeError> {
        self.settings.clone().rename_library(name).await
    }

    async fn cancel_release_transition(
        self: Arc<Self>,
        release_id: String,
    ) -> Result<(), BridgeError> {
        self.sync.clone().cancel_release_transition(release_id).await
    }

    async fn set_sync_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.sync.clone().set_sync_paused(paused).await
    }

    async fn reconnect_sync(self: Arc<Self>) -> Result<(), BridgeError> {
        self.sync.clone().reconnect_sync().await
    }

    async fn set_max_concurrent_uploads(self: Arc<Self>, count: u32) -> Result<(), BridgeError> {
        self.settings.clone().set_max_concurrent_uploads(count).await
    }
}

impl SyncNudges for AppHandleSync {
    fn trigger_sync(&self) {
        self.sync.trigger_sync()
    }

    async fn retry_now(self: Arc<Self>) -> Result<BridgeSyncRetryOutcome, BridgeError> {
        self.sync.clone().retry_now().await
    }
}

impl AddDeviceCalls for AppHandleSync {
    async fn add_device(self: Arc<Self>) -> Result<BridgeAddDevice, BridgeError> {
        self.settings.clone().add_device().await
    }

    async fn end_add_device(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.settings.clone().end_add_device(id).await
    }

    async fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> Result<(), BridgeError> {
        if approve {
            self.settings.clone().approve_add_device(request).await
        } else {
            self.settings.clone().decline_add_device(request).await
        }
    }
}

impl RestoreCodeCalls for AppHandleSync {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        self.settings.clone().generate_restore_code().await
    }
}

impl S3KeyCalls for AppHandleSync {
    async fn use_access_key(
        self: Arc<Self>,
        access_key: String,
        secret_key: String,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<BridgeAccessKeyOutcome, BridgeError> {
        self.sync.clone().use_access_key(access_key, secret_key, cancellation).await
    }
}
