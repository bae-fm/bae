use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAddDeviceStatus, BridgeAdminChangePlace, BridgeAdminChanges, BridgeCloudProvider,
    BridgeError, BridgeErrorCategory, BridgeInvite, BridgeInviteAccess, BridgeInviteEntry,
    BridgeInviteScreenHold, BridgeLibraryMember, BridgeMembersView, BridgeMembership,
    BridgeSettings, BridgeStorageFailure, BridgeStorageLocation,
};
use bae_gpui_bae_kit_store::PulledValues;

pub trait MembershipReads {
    type InviteHold;

    fn members(&self) -> Arc<PulledValues<BridgeMembership>>;
    fn people(&self) -> Arc<PulledValues<BridgeMembersView>>;
    fn follow_add_device(
        &self,
        pairing: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError>;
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

impl MembershipReads for BridgeSettings {
    type InviteHold = InviteScreenSync;

    fn members(&self) -> Arc<PulledValues<BridgeMembership>> {
        let read = self.subscribe_members();
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    fn people(&self) -> Arc<PulledValues<BridgeMembersView>> {
        PulledValues::map(self.subscribe_members_view(), std::convert::identity)
    }

    fn follow_add_device(
        &self,
        pairing: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError> {
        let read = BridgeSettings::follow_add_device(self, pairing)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn invites(&self) -> Arc<PulledValues<Vec<BridgeInviteEntry>>> {
        let read = self.subscribe_invites();
        let cancel = read.clone();
        PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
    }

    fn invite(&self, id: String) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        let read = self.subscribe_invite(id)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn waiting_join_request(
        &self,
        closed: Vec<String>,
    ) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        let read = self.subscribe_waiting_join_request(closed)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn member(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeLibraryMember>>>, BridgeError> {
        let read = self.subscribe_member(id)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn admin_changes(
        &self,
        place: BridgeAdminChangePlace,
    ) -> Result<Arc<PulledValues<BridgeAdminChanges>>, BridgeError> {
        let read = self.subscribe_admin_changes(place)?;
        let cancel = read.clone();
        Ok(PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()))
    }

    fn hold_invite_screen_sync(&self) -> Self::InviteHold {
        InviteScreenSync(BridgeSettings::hold_invite_screen_sync(self))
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
