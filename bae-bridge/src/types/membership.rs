use super::*;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMemberRole {
    Admin,
    Member,
}
mirror_enum! { BridgeMemberRole = coven::MemberRole,
    from_core: pub(crate) fn, into_core: pub(crate) fn, variants: { Admin, Member },
}
/// How long an invite stays open after it is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeInviteLifetime {
    SevenDays,
    ThirtyDays,
}
mirror_enum! { BridgeInviteLifetime = coven::InviteLifetime,
    into_core: pub(crate) fn, variants: { SevenDays, ThirtyDays },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFormerDeviceState {
    Removed,
    Replaced,
}
mirror_enum! { BridgeFormerDeviceState = bae_store::FormerDeviceState,
    from_core: pub(crate) fn, variants: { Removed, Replaced },
}
/// A device that can still sync.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeActiveDevice {
    pub id: u64,
    pub name: String,
    pub is_self: bool,
    pub can_remove: bool,
}
impl BridgeActiveDevice {
    pub(crate) fn from_core(device: bae_members::membership::ActiveDevice) -> Self {
        let bae_members::membership::ActiveDevice { id, name, is_self, can_remove } = device;
        Self { id: id.0, name, is_self, can_remove }
    }
}
/// A removed or replaced device, which no longer has access.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFormerDevice {
    pub id: u64,
    pub name: String,
    pub state: BridgeFormerDeviceState,
}
impl BridgeFormerDevice {
    fn from_core(device: bae_members::membership::FormerDevice) -> Self {
        let bae_members::membership::FormerDevice { id, name, state } = device;
        Self { id: id.0, name, state: BridgeFormerDeviceState::from_core(state) }
    }
}
/// How a member, or an invite's person, reaches storage. On S3 only the key's
/// public id crosses, never its secret.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMemberAccess {
    ProviderAccount { email: String },
    S3AccessKey { access_key_id: String },
}
impl BridgeMemberAccess {
    pub(crate) fn from_core(value: coven::MemberAccess) -> Self {
        match value {
            coven::MemberAccess::ProviderAccount(email) => Self::ProviderAccount { email },
            coven::MemberAccess::S3AccessKey { access_key_id } => {
                Self::S3AccessKey { access_key_id }
            }
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMember {
    pub id: String,
    pub role: BridgeMemberRole,
    /// None for the library's creator until Set up storage records theirs.
    pub access: Option<BridgeMemberAccess>,
    pub is_self: bool,
    pub can_remove: bool,
    pub active_devices: Vec<BridgeActiveDevice>,
    pub former_devices: Vec<BridgeFormerDevice>,
    /// How many devices can sync for them.
    pub active_device_count: u32,
    /// How many of their devices lost access because someone removed them or
    /// a newer device replaced them.
    pub former_device_count: u32,
}
impl BridgeMember {
    fn from_core(value: bae_members::membership::MembershipMember) -> Self {
        let bae_members::membership::MembershipMember {
            id,
            role,
            access,
            is_self,
            can_remove,
            active_devices,
            former_devices,
            active_device_count,
            former_device_count,
        } = value;
        Self {
            id: id.0.to_string(),
            role: BridgeMemberRole::from_core(role),
            access: access.map(BridgeMemberAccess::from_core),
            is_self,
            can_remove,
            active_devices: active_devices.into_iter().map(BridgeActiveDevice::from_core).collect(),
            former_devices: former_devices.into_iter().map(BridgeFormerDevice::from_core).collect(),
            active_device_count,
            former_device_count,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMembership {
    pub members: Vec<BridgeMember>,
    pub self_is_admin: bool,
}
impl BridgeMembership {
    pub(crate) fn from_core(value: bae_members::membership::Members) -> Self {
        let bae_members::membership::Members { members, self_is_admin } = value;
        Self { members: members.into_iter().map(BridgeMember::from_core).collect(), self_is_admin }
    }
}
/// Someone in the library: their membership, and their profile once they
/// made one. Mirrors `Member`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLibraryMember {
    pub profile: Option<BridgeProfile>,
    pub membership: BridgeMember,
}
impl BridgeLibraryMember {
    pub(crate) fn from_core(value: bae_members::profiles::Member) -> Self {
        let bae_members::profiles::Member { profile, membership } = value;
        Self {
            profile: profile.map(BridgeProfile::from_core),
            membership: BridgeMember::from_core(membership),
        }
    }
}
/// The person using this device, the other people, and how many people and
/// devices the library has. This record has the same fields as `MembersView`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMembersView {
    pub own: Option<BridgeLibraryMember>,
    pub others: Vec<BridgeLibraryMember>,
    /// Everyone in the library, this device's person included.
    pub members: u64,
    /// The active devices of everyone in the library.
    pub devices: u64,
}
impl BridgeMembersView {
    pub(crate) fn from_core(value: bae_members::profiles::MembersView) -> Self {
        let bae_members::profiles::MembersView { own, others, members, devices } = value;
        Self {
            own: own.map(BridgeLibraryMember::from_core),
            others: others.into_iter().map(BridgeLibraryMember::from_core).collect(),
            members,
            devices,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeProviderSignOut {
    RemoveAppAccess { provider: BridgeCloudProvider },
    RemoveFromAppleAccount,
}
impl BridgeProviderSignOut {
    pub(crate) fn from_core(value: coven::ProviderSignOut) -> Self {
        match value {
            coven::ProviderSignOut::RemoveAppAccess { provider } => {
                Self::RemoveAppAccess { provider: BridgeCloudProvider::from_core(provider) }
            }
            coven::ProviderSignOut::RemoveFromAppleAccount => Self::RemoveFromAppleAccount,
        }
    }
}
/// What removing a device left to do.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDeviceRemoval {
    /// The step at the provider, when there is one.
    pub instruction: Option<BridgeProviderSignOut>,
    /// Whether the person may confirm they cut the device off: it is one of
    /// their own and their account holds the library's storage.
    pub offers_cut_off: bool,
}
impl BridgeDeviceRemoval {
    pub(crate) fn from_core(value: bae_members::membership::DeviceRemoval) -> Self {
        Self {
            instruction: value.instruction.map(BridgeProviderSignOut::from_core),
            offers_cut_off: value.offers_cut_off,
        }
    }
}
/// How confirming a removed device cut off ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDeviceCutOff {
    Confirmed,
    /// A provider request to one of the accounts runs; nothing changed, and
    /// confirming again works once it ends.
    ProviderRequestRunning,
    /// The device's removal hasn't reached this device yet, or it was never
    /// removed; nothing changed, and after the next sync it may work.
    DeviceNotGone,
}
impl BridgeDeviceCutOff {
    pub(crate) fn from_core(value: bae_members::membership::DeviceCutOff) -> Self {
        match value {
            bae_members::membership::DeviceCutOff::Confirmed => Self::Confirmed,
            bae_members::membership::DeviceCutOff::ProviderRequestRunning => {
                Self::ProviderRequestRunning
            }
            bae_members::membership::DeviceCutOff::DeviceNotGone => Self::DeviceNotGone,
        }
    }
}
#[derive(Clone, uniffi::Enum)]
pub enum BridgeInviteAccess {
    ProviderAccount {
        email: String,
    },
    S3AccessKey {
        access_key_id: String,
        secret_access_key: String,
    },
    /// The S3 key this device connects with, which core reads from its own
    /// custody, so the app never handles the secret.
    HeldS3AccessKey,
}
impl BridgeInviteAccess {
    pub(crate) fn into_core(self) -> coven::InviteAccess {
        match self {
            Self::ProviderAccount { email } => coven::InviteAccess::ProviderAccount { email },
            Self::S3AccessKey { access_key_id, secret_access_key } => {
                coven::InviteAccess::S3AccessKey {
                    access_key_id,
                    secret_access_key: coven::SecretText::new(secret_access_key),
                }
            }
            Self::HeldS3AccessKey => coven::InviteAccess::HeldS3AccessKey,
        }
    }
}
/// One of this device's open invites.
#[derive(Clone, uniffi::Record)]
pub struct BridgeInvite {
    pub id: String,
    pub member: String,
    /// What names the invite: the address it shares with, or on S3 the id of
    /// the key it carries.
    pub label: String,
    /// The letters an avatar draws for the invite's label.
    pub label_initials: String,
    /// The access the invite grants; on S3 the id of the key it carries.
    pub access: BridgeMemberAccess,
    pub shown: BridgeInviteShown,
    /// Why coven holds the invite's work, when it does: a refused check or a
    /// failed grant, which cancelling the invite ends.
    pub held: Option<crate::BridgePendingWait>,
}
/// An invite the provider refused to share the library's folder for, for a
/// reason only a person can fix. It left the open invites; People shows a
/// notice in its place until the person dismisses it.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeRefusedInvite {
    /// The invite's operation, which dismissing acknowledges.
    pub operation: i64,
    /// The address the invite was to share with.
    pub address: String,
    /// The letters an avatar draws for the address.
    pub address_initials: String,
    pub refusal: BridgeSharingRefusal,
    /// The core string that says what the refusal went wrong on and what to
    /// fix; it follows "Couldn’t invite: " on the notice.
    pub reason_key: String,
}
impl BridgeRefusedInvite {
    pub(crate) fn from_core(value: bae_views::RefusedInvite) -> Self {
        let bae_views::RefusedInvite { operation, address, refusal } = value;
        let refusal = BridgeSharingRefusal::from_core(refusal);
        Self {
            operation: operation.0,
            address_initials: bae_members::profiles::initials(&address),
            address,
            reason_key: refusal.loc_key().to_string(),
            refusal,
        }
    }
}
/// A row of People's invites: an open invite, or one a sharing refusal ended.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeInviteEntry {
    Open { invite: BridgeInvite },
    Refused { refused: BridgeRefusedInvite },
}
impl BridgeInviteEntry {
    pub(crate) fn from_core(value: bae_views::InviteEntry) -> Self {
        match value {
            bae_views::InviteEntry::Open(open) => {
                Self::Open { invite: BridgeInvite::from_core(open) }
            }
            bae_views::InviteEntry::Refused(refused) => {
                Self::Refused { refused: BridgeRefusedInvite::from_core(refused) }
            }
        }
    }
}
/// Where an open invite stands.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeInviteShown {
    /// Sync is granting the invite's access; its code comes once it has.
    Granting,
    /// Its code, to show again, and how far its person has come.
    Code { code: String, progress: BridgeInviteProgress },
}
/// How far an invite whose code can be shown has come.
#[derive(Clone, uniffi::Enum)]
pub enum BridgeInviteProgress {
    /// Waiting for its person's request.
    Waiting,
    /// Its person's checked request, waiting for the admin to approve or
    /// decline after comparing the confirmation number.
    Deciding { request: Arc<crate::BridgeJoinRequest> },
    /// Its person is being let in; it can no longer be cancelled. `name` is
    /// the name their request carried, with the letters an avatar draws for it.
    Joining { name: String, initials: String },
}
impl BridgeInvite {
    pub(crate) fn from_core(value: bae_views::OpenInvite) -> Self {
        use bae_members::membership::{InviteProgress, InviteShown};
        let bae_views::OpenInvite { invite, held, requester } = value;
        let label = match &invite.access {
            coven::MemberAccess::ProviderAccount(address) => address.clone(),
            coven::MemberAccess::S3AccessKey { access_key_id } => access_key_id.clone(),
        };
        let shown = match bae_members::membership::invite_shown(&invite) {
            InviteShown::Granting => BridgeInviteShown::Granting,
            InviteShown::Code { code, progress } => BridgeInviteShown::Code {
                code,
                progress: match progress {
                    InviteProgress::Waiting => BridgeInviteProgress::Waiting,
                    InviteProgress::Deciding(request) => match requester {
                        Some(name) => BridgeInviteProgress::Deciding {
                            request: Arc::new(crate::BridgeJoinRequest::new(request, name)),
                        },
                        // The read that lists the invite names every request
                        // it lists (or fails): a request with no name is a bug
                        // of bae's, reported here without ending the app. The
                        // invite shows as waiting, with no name made up.
                        None => {
                            tracing::error!(
                                invite = %invite.id.0,
                                "bug: a request awaiting a decision has no name"
                            );
                            BridgeInviteProgress::Waiting
                        }
                    },
                    InviteProgress::Joining => {
                        // The read that lists the invite names every request
                        // it lists (or fails): an approval whose request has
                        // no name is a bug of bae's, reported here without
                        // ending the app. The row then names the person by
                        // their address, never by a made-up name.
                        let name = requester.unwrap_or_else(|| {
                            tracing::error!(
                                invite = %invite.id.0,
                                "bug: an approved request has no name"
                            );
                            label.clone()
                        });
                        BridgeInviteProgress::Joining {
                            initials: bae_members::profiles::initials(&name),
                            name,
                        }
                    }
                },
            },
        };
        Self {
            id: invite.id.0.to_string(),
            member: invite.member.0.to_string(),
            label_initials: bae_members::profiles::initials(&label),
            label,
            access: BridgeMemberAccess::from_core(invite.access),
            shown,
            held: held.map(crate::BridgePendingWait::from_core),
        }
    }
}

/// Instructions returned after removing a device. The provider is available
/// separately for its brand name; the instruction itself is translated.
#[uniffi::export]
pub fn bridge_provider_sign_out_key(instruction: BridgeProviderSignOut) -> String {
    match instruction {
        BridgeProviderSignOut::RemoveAppAccess { .. } => "core.device.sign_out.remove_app_access",
        BridgeProviderSignOut::RemoveFromAppleAccount => "core.device.sign_out.apple",
    }
    .to_string()
}

#[cfg(test)]
#[path = "membership_tests.rs"]
mod tests;
