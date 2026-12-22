use std::sync::Arc;

use crate::AddDeviceCalls;
use crate::RestoreCodeCalls;
use bae_gpui_bae_kit::BridgeRestoreCodeShare;
use bae_gpui_bae_kit::{BridgeAddDevice, BridgeAddDeviceRequest, BridgeAddDeviceStatus};
use bae_gpui_bae_kit::{
    BridgeAdminChangePlace, BridgeAdminChanges, BridgeCloudProvider, BridgeDeviceCutOff,
    BridgeDeviceRemoval, BridgeError, BridgeErrorCategory, BridgeHistorySharing, BridgeInvite,
    BridgeInviteAccess, BridgeInviteEntry, BridgeInviteLifetime, BridgeInviteScreenHold,
    BridgeJoinRequest, BridgeLibraryMember, BridgeMemberRole, BridgeSettings, BridgeStorageFailure,
    BridgeStorageLocation,
};
use bae_gpui_bae_kit_store::PulledValues;

#[derive(Clone)]
pub struct Membership(Arc<BridgeSettings>);

impl Membership {
    pub(crate) fn bridge(settings: Arc<BridgeSettings>) -> Self {
        Self(settings)
    }

    pub async fn invite_member(
        &self,
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ) -> Result<String, BridgeError> {
        self.0.clone().invite_member(role, access, lifetime).await
    }

    pub async fn cancel_invite(&self, id: String) -> Result<(), BridgeError> {
        self.0.clone().cancel_invite(id).await
    }

    pub async fn approve_join_request(
        &self,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.0.clone().approve_join_request(request).await
    }

    pub async fn decline_join_request(
        &self,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.0.clone().decline_join_request(request).await
    }

    pub async fn dismiss_refused_invite(&self, operation: i64) -> Result<(), BridgeError> {
        self.0.clone().dismiss_refused_invite(operation).await
    }

    pub async fn acknowledge_admin_change(&self, operation: i64) -> Result<(), BridgeError> {
        self.0.clone().acknowledge_admin_change(operation).await
    }

    pub async fn set_member_role(
        &self,
        member: String,
        role: BridgeMemberRole,
    ) -> Result<(), BridgeError> {
        self.0.clone().set_member_role(member, role).await
    }

    pub async fn remove_member(&self, member: String) -> Result<(), BridgeError> {
        self.0.clone().remove_member(member).await
    }

    pub async fn remove_device(&self, device: u64) -> Result<BridgeDeviceRemoval, BridgeError> {
        self.0.clone().remove_device(device).await
    }

    pub async fn confirm_device_cut_off(
        &self,
        device: u64,
    ) -> Result<BridgeDeviceCutOff, BridgeError> {
        self.0.clone().confirm_device_cut_off(device).await
    }

    pub async fn rename_profile(&self, name: String) -> Result<(), BridgeError> {
        self.0.clone().rename_profile(name).await
    }

    pub async fn avatar(&self, member: String) -> Result<Option<Vec<u8>>, BridgeError> {
        self.0.clone().avatar(member).await
    }

    pub async fn set_avatar(&self, bytes: Option<Vec<u8>>) -> Result<(), BridgeError> {
        self.0.clone().set_avatar(bytes).await
    }

    pub async fn set_history_sharing(
        &self,
        sharing: BridgeHistorySharing,
    ) -> Result<(), BridgeError> {
        self.0.clone().set_history_sharing(sharing).await
    }
}

pub trait MembershipReads {
    type InviteHold;

    fn invites(&self) -> Arc<PulledValues<Vec<BridgeInviteEntry>>>;
    fn invite(&self, id: String) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError>;
    fn waiting_join_request(
        &self,
        closed: Vec<String>,
    ) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError>;
    fn member(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeLibraryMember>>>, BridgeError>;
    fn admin_changes(
        &self,
        place: BridgeAdminChangePlace,
    ) -> Result<Arc<PulledValues<BridgeAdminChanges>>, BridgeError>;
    fn hold_invite_screen_sync(&self) -> Self::InviteHold;
}

impl MembershipReads for Membership {
    type InviteHold = InviteScreenSync;

    fn invites(&self) -> Arc<PulledValues<Vec<BridgeInviteEntry>>> {
        let read = self.0.subscribe_invites();
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    fn invite(&self, id: String) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        let read = self.0.subscribe_invite(id)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn waiting_join_request(
        &self,
        closed: Vec<String>,
    ) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        let read = self.0.subscribe_waiting_join_request(closed)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn member(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeLibraryMember>>>, BridgeError> {
        let read = self.0.subscribe_member(id)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn admin_changes(
        &self,
        place: BridgeAdminChangePlace,
    ) -> Result<Arc<PulledValues<BridgeAdminChanges>>, BridgeError> {
        let read = self.0.subscribe_admin_changes(place)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn hold_invite_screen_sync(&self) -> Self::InviteHold {
        InviteScreenSync(self.0.hold_invite_screen_sync())
    }
}

pub struct InviteScreenSync(Arc<BridgeInviteScreenHold>);

impl Drop for InviteScreenSync {
    fn drop(&mut self) {
        self.0.release();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InviteStorage {
    Dropbox,
    OneDrive,
    S3,
}

impl TryFrom<&BridgeStorageLocation> for InviteStorage {
    type Error = BridgeError;

    fn try_from(location: &BridgeStorageLocation) -> Result<Self, Self::Error> {
        match location {
            BridgeStorageLocation::Dropbox { .. } => Ok(Self::Dropbox),
            BridgeStorageLocation::OneDrive { .. } => Ok(Self::OneDrive),
            BridgeStorageLocation::S3 { .. } => Ok(Self::S3),
            BridgeStorageLocation::CloudKit { .. } => Err(BridgeError::diagnostic(
                BridgeErrorCategory::Storage { failure: BridgeStorageFailure::ProviderUnavailable },
                format!("{:?} is unavailable in this app", BridgeCloudProvider::CloudKit),
            )),
        }
    }
}

impl InviteStorage {
    pub fn access(
        self,
        email: &str,
        access_key_id: &str,
        secret_access_key: &str,
        use_held_key: bool,
    ) -> Option<BridgeInviteAccess> {
        match self {
            Self::Dropbox | Self::OneDrive => {
                let email = email.trim();
                (!email.is_empty())
                    .then(|| BridgeInviteAccess::ProviderAccount { email: email.into() })
            }
            Self::S3 if use_held_key => Some(BridgeInviteAccess::HeldS3AccessKey),
            Self::S3 => (!access_key_id.is_empty() && !secret_access_key.is_empty()).then(|| {
                BridgeInviteAccess::S3AccessKey {
                    access_key_id: access_key_id.into(),
                    secret_access_key: secret_access_key.into(),
                }
            }),
        }
    }
}

impl AddDeviceCalls for Membership {
    async fn add_device(self: Arc<Self>) -> Result<BridgeAddDevice, BridgeError> {
        self.0.clone().add_device().await
    }

    fn follow_add_device(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError> {
        let read = self.0.follow_add_device(id)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    async fn end_add_device(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.0.clone().end_add_device(id).await
    }

    async fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> Result<(), BridgeError> {
        if approve {
            self.0.clone().approve_add_device(request).await
        } else {
            self.0.clone().decline_add_device(request).await
        }
    }
}

impl RestoreCodeCalls for Membership {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        self.0.clone().generate_restore_code().await
    }
}
