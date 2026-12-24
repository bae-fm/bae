//! The library's people and devices: invites, join requests, adding and
//! removing devices, roles, and this person's restore code.

use std::sync::Arc;

use bae_bridge_shared::BridgeError;

use crate::types::*;
use crate::BridgeSettings;

/// Retains the authenticated request; callers cannot manufacture its authorization.
#[derive(Debug, PartialEq, uniffi::Object)]
pub struct BridgeJoinRequest {
    request: coven::JoinRequest,
    /// The name the approval shows: the one the person typed when they
    /// joined, or, for a member getting access again, their profile's.
    name: String,
}
impl BridgeJoinRequest {
    pub(crate) fn new(request: coven::JoinRequest, name: String) -> Self {
        Self { request, name }
    }
}
#[cfg(feature = "test-utils")]
impl BridgeJoinRequest {
    /// A request that no device sent, for a test to decide: it answers the
    /// invite with the id `invite` from someone who typed `name` on
    /// `device_name`, whose device shows `confirmation`.
    pub fn fixture(invite: &str, name: &str, device_name: &str, confirmation: u32) -> Self {
        let id = uuid::Uuid::parse_str(invite).expect("an invite's id is a UUID");
        let keys = coven::MemberKeys::generate().expect("the system makes a key pair");
        Self::new(
            coven::JoinRequest {
                invite: coven::InviteId(id),
                member: coven::MemberId(id),
                keys: keys.public_keys(),
                device_name: device_name.into(),
                joiner: coven::Joiner::MemberKeys,
                provider_account_email: None,
                confirmation: coven::ConfirmationNumber(confirmation),
                record: Vec::new(),
            },
            name.into(),
        )
    }
}
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeJoinRequestInfo {
    pub invite: String,
    pub member: String,
    pub device_name: String,
    /// The name the person typed when they joined, which the request
    /// carries; the approval's title.
    pub name: String,
    /// The six digits the requester's device shows, as coven writes them
    /// (`041 778`).
    pub confirmation: String,
}
#[uniffi::export]
impl BridgeJoinRequest {
    pub fn info(&self) -> BridgeJoinRequestInfo {
        BridgeJoinRequestInfo {
            invite: self.request.invite.0.to_string(),
            member: self.request.member.0.to_string(),
            device_name: self.request.device_name.clone(),
            name: self.name.clone(),
            confirmation: self.request.confirmation.to_string(),
        }
    }
}
/// This device's request to sync every 5 seconds, held while an invite's
/// screen shows. The screen releases it as it goes.
#[derive(uniffi::Object)]
pub struct BridgeInviteScreenHold {
    guard: std::sync::Mutex<Option<coven::SyncOftenGuard>>,
}
#[uniffi::export]
impl BridgeInviteScreenHold {
    /// End the request. Releasing again does nothing.
    pub fn release(&self) {
        self.guard.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
    }
}
/// What Add Device's sheet shows of the pairing it started: its id, which
/// names it in every later call, the code to type or copy, and the code for
/// the QR, which on S3 holds this device's key.
#[derive(Clone, uniffi::Record)]
pub struct BridgeAddDevice {
    pub id: String,
    pub code: String,
    pub qr_text: String,
}
impl BridgeAddDevice {
    fn from_core(value: bae_members::membership::AddingDevice) -> Self {
        Self { id: value.id.0.to_string(), code: value.code, qr_text: value.qr_text }
    }
}
/// Retains the checked request of a new device to be added; callers cannot
/// manufacture its authorization.
#[derive(uniffi::Object)]
pub struct BridgeAddDeviceRequest {
    request: coven::AddDeviceRequest,
}
#[cfg(feature = "test-utils")]
impl BridgeAddDeviceRequest {
    /// A request for a test's pairing to report, which no core can approve.
    pub fn for_test(device_name: &str, confirmation: u32) -> Arc<Self> {
        let pairing = serde_json::from_str("\"00000000-0000-4000-8000-000000000001\"")
            .expect("a pairing id is a UUID");
        Arc::new(Self {
            request: coven::AddDeviceRequest {
                pairing,
                device_name: device_name.into(),
                confirmation: coven::ConfirmationNumber(confirmation),
                record: Vec::new(),
            },
        })
    }
}
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAddDeviceRequestInfo {
    /// The name the new device gave itself.
    pub device_name: String,
    /// The six digits the new device shows, as coven writes them (`041 778`).
    pub confirmation: String,
}
#[uniffi::export]
impl BridgeAddDeviceRequest {
    pub fn info(&self) -> BridgeAddDeviceRequestInfo {
        BridgeAddDeviceRequestInfo {
            device_name: self.request.device_name.clone(),
            confirmation: self.request.confirmation.to_string(),
        }
    }
}
/// Where a pairing is. Add Device's sheet offers approving and declining
/// only for a waiting request.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeAddDeviceStatus {
    /// Waiting for a request, then for the person's decision on it.
    Waiting {
        request: Option<Arc<BridgeAddDeviceRequest>>,
    },
    /// The person approved the named device's request; it is on its way in.
    Approved {
        device_name: String,
    },
    Ended {
        end: BridgeAddDeviceEnd,
    },
    /// coven no longer holds the pairing: the sheet that showed its code
    /// ended it, or this device never made it.
    Forgotten,
}
/// How a pairing ended.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeAddDeviceEnd {
    /// The new device is in, under `name`.
    Added {
        name: String,
    },
    Declined,
    /// The request failed one of coven's checks.
    Refused,
    /// The code's 30 minutes passed.
    Expired,
}
impl BridgeAddDeviceStatus {
    /// The status coven reads for a pairing: `None` once it has forgotten it.
    pub(crate) fn from_core(value: Option<coven::AddDeviceStatus>) -> Self {
        let Some(value) = value else {
            return Self::Forgotten;
        };
        match value {
            coven::AddDeviceStatus::Waiting { request } => Self::Waiting {
                request: request.map(|request| Arc::new(BridgeAddDeviceRequest { request })),
            },
            coven::AddDeviceStatus::Approved { request } => {
                Self::Approved { device_name: request.device_name }
            }
            coven::AddDeviceStatus::Ended(end) => Self::Ended {
                end: match end {
                    coven::AddDeviceEnd::Added { name, .. } => BridgeAddDeviceEnd::Added { name },
                    coven::AddDeviceEnd::Declined => BridgeAddDeviceEnd::Declined,
                    coven::AddDeviceEnd::Refused => BridgeAddDeviceEnd::Refused,
                    coven::AddDeviceEnd::Expired => BridgeAddDeviceEnd::Expired,
                },
            },
        }
    }
}
#[uniffi::export]
impl BridgeSettings {
    /// The store's members and devices, now and after each change.
    pub fn subscribe_members(&self) -> Arc<crate::MembersSubscription> {
        crate::screens::members(self.services.subscribe_members(), self.runtime.clone())
    }
    /// The pairing `pairing` started, now and after each change, until its
    /// subscription is cancelled. While it lives this device syncs every 5
    /// seconds, so the sheet hears of a new device's request soon after it
    /// is sent. The sheet that showed the code ends the pairing when it
    /// closes (`end_add_device`).
    pub fn follow_add_device(
        &self,
        pairing: String,
    ) -> Result<Arc<crate::AddDeviceStatusSubscription>, BridgeError> {
        let pairing = coven::AddDeviceId(pairing.parse().map_err(BridgeError::config)?);
        Ok(crate::screens::add_device_status(
            self.services.follow_add_device(pairing),
            self.runtime.clone(),
        ))
    }
    /// Asks this device to sync every 5 seconds until the returned hold is
    /// released: an invite's screen holds it while it shows.
    pub fn hold_invite_screen_sync(&self) -> Arc<BridgeInviteScreenHold> {
        Arc::new(BridgeInviteScreenHold {
            guard: std::sync::Mutex::new(Some(self.library.membership().hold_invite_screen_sync())),
        })
    }
    /// The person using this device, the other people, and how many people
    /// and devices the library has, now and after each change.
    pub fn subscribe_members_view(&self) -> Arc<crate::MembersViewSubscription> {
        crate::screens::people(self.services.subscribe_members_view(), self.runtime.clone())
    }
    /// The person with member id `member`, now and after each change: none
    /// once they have left the library.
    pub fn subscribe_member(
        &self,
        member: String,
    ) -> Result<Arc<crate::MemberSubscription>, BridgeError> {
        Ok(crate::screens::person(
            self.services.subscribe_member(bae_bridge_shared::from_app::member(&member)?),
            self.runtime.clone(),
        ))
    }
    /// The admin changes this device asked for that show in `place`, each
    /// until the person dismisses its outcome.
    pub fn subscribe_admin_changes(
        &self,
        place: crate::types::BridgeAdminChangePlace,
    ) -> Result<Arc<crate::AdminChangesSubscription>, BridgeError> {
        Ok(crate::screens::admin_changes(
            self.services.subscribe_admin_changes(
                crate::reads::admin_changes::AdminChangesRequest::of(&place)?,
            ),
            self.runtime.clone(),
        ))
    }
    /// This device's open invites, each with its stage and what coven holds
    /// its work for; other devices' invites are never listed.
    pub fn subscribe_invites(&self) -> Arc<crate::InvitesSubscription> {
        crate::screens::invites(self.services.subscribe_invites(), self.runtime.clone())
    }
    /// The open invite `invite`, by id, now and after each change: none once
    /// it has ended.
    pub fn subscribe_invite(
        &self,
        invite: String,
    ) -> Result<Arc<crate::OpenInviteSubscription>, BridgeError> {
        Ok(crate::screens::open_invite(
            self.services.subscribe_invite(bae_bridge_shared::from_app::invite(&invite)?),
            self.runtime.clone(),
        ))
    }
    /// The first of this device's open invites whose join request waits for
    /// a decision, leaving out the invites in `closed`, by id: the requests
    /// the person closed. None while no other request waits.
    pub fn subscribe_waiting_join_request(
        &self,
        closed: Vec<String>,
    ) -> Result<Arc<crate::OpenInviteSubscription>, BridgeError> {
        let closed = closed
            .iter()
            .map(|invite| bae_bridge_shared::from_app::invite(invite))
            .collect::<Result<_, _>>()?;
        Ok(crate::screens::open_invite(
            self.services.subscribe_waiting_join_request(closed),
            self.runtime.clone(),
        ))
    }
}
forward! { BridgeSettings: save this => {
    fn add_device()->BridgeAddDevice {Ok(BridgeAddDevice::from_core(this.library.membership().add_device().await.map_err(bae_app_base::LibraryError::from)?))}
    fn remove_member(member:String)->() {Ok(this.library.membership().remove_member(&bae_bridge_shared::from_app::member(&member)?).await.map_err(bae_app_base::LibraryError::from)?)}
    fn remove_device(device:u64)->BridgeDeviceRemoval {Ok(BridgeDeviceRemoval::from_core(this.library.membership().remove_device_offering_cut_off(coven::DeviceId(device)).await.map_err(bae_app_base::LibraryError::from)?))}
    fn confirm_device_cut_off(device:u64)->BridgeDeviceCutOff {Ok(BridgeDeviceCutOff::from_core(this.library.membership().confirm_device_cut_off(coven::DeviceId(device)).await.map_err(bae_app_base::LibraryError::from)?))}
    fn acknowledge_admin_change(operation:i64)->() {Ok(this.library.membership().acknowledge_admin_change(coven::OperationId(operation)).await.map_err(bae_app_base::LibraryError::from)?)}
    fn set_member_role(member:String,role:BridgeMemberRole)->() {Ok(this.library.membership().set_member_role(&bae_bridge_shared::from_app::member(&member)?,role.into_core()).await.map_err(bae_app_base::LibraryError::from)?)}
    fn invite_member(role:BridgeMemberRole,access:BridgeInviteAccess,lifetime:BridgeInviteLifetime)->String {Ok(this.library.membership().invite_member(role.into_core(),access.into_core(),lifetime.into_core()).await.map_err(bae_app_base::LibraryError::from)?.0.to_string())}
    fn dismiss_refused_invite(operation:i64)->() {Ok(this.library.membership().dismiss_refused_invite(coven::OperationId(operation)).await.map_err(bae_app_base::LibraryError::from)?)}
    fn approve_join_request(request:Arc<BridgeJoinRequest>)->() {Ok(this.library.membership().approve_join_request(&request.request).await.map_err(bae_app_base::LibraryError::from)?)}
    fn decline_join_request(request:Arc<BridgeJoinRequest>)->() {Ok(this.library.store().decline_join_request(&request.request).await.map_err(bae_app_base::LibraryError::from)?)}
    fn approve_add_device(request:Arc<BridgeAddDeviceRequest>)->() {Ok(this.library.membership().approve_add_device(&request.request).await.map_err(bae_app_base::LibraryError::from)?)}
    fn decline_add_device(request:Arc<BridgeAddDeviceRequest>)->() {Ok(this.library.membership().decline_add_device(&request.request).await.map_err(bae_app_base::LibraryError::from)?)}
    fn end_add_device(pairing:String)->() {Ok(this.library.membership().end_add_device(coven::AddDeviceId(pairing.parse().map_err(BridgeError::config)?)).await.map_err(bae_app_base::LibraryError::from)?)}
    fn cancel_invite(invite:String)->() {Ok(this.services.cancel_invite(&bae_bridge_shared::from_app::invite(&invite)?).await?)}
} }

forward! { BridgeSettings: read this => {
    /// This person's restore code to type, and for the QR the code that also
    /// holds the S3 key this device holds.
    fn generate_restore_code() -> crate::types::BridgeRestoreCodeShare {
        Ok(crate::types::BridgeRestoreCodeShare::from_core(this.library.membership().generate_restore_code().await.map_err(bae_app_base::LibraryError::from)?))
    }
} }
