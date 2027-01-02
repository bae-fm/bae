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
/// The role an action would set and whether the viewer can make the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMemberRoleChange {
    pub role: BridgeMemberRole,
    pub enabled: bool,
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

/// A device that can still sync.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeActiveDevice {
    pub id: u64,
    pub name: String,
    pub is_self: bool,
    /// It is the computer that keeps the library, which nobody can remove.
    pub keeps_library: bool,
    pub can_remove: bool,
}
/// A removed or replaced device, which no longer has access.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFormerDevice {
    pub id: u64,
    pub name: String,
    pub state: BridgeFormerDeviceState,
}
/// How a member, or an invite's person, reaches storage. On S3 only the key's
/// public id crosses, never its secret.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMemberAccess {
    ProviderAccount {
        email: String,
    },
    S3AccessKey {
        access_key_id: String,
    },
    /// Through the computer that keeps the library, with no account and no key.
    KeepingComputer,
    /// Through bae cloud, with no account and no key.
    StorageService,
}
impl BridgeMemberAccess {
    pub(crate) fn from_core(value: coven::MemberAccess) -> Self {
        match value {
            coven::MemberAccess::ProviderAccount(email) => Self::ProviderAccount { email },
            coven::MemberAccess::S3AccessKey { access_key_id } => {
                Self::S3AccessKey { access_key_id }
            }
            coven::MemberAccess::KeepingComputer { .. } => Self::KeepingComputer,
            coven::MemberAccess::StorageService => Self::StorageService,
        }
    }
}
/// The library's members, and whether this device's person is an admin.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMembership {
    pub members: Vec<crate::types::BridgeMember>,
    pub self_is_admin: bool,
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
    /// The computer that keeps the library, or bae cloud, lets the person in:
    /// no account and no key is asked for.
    Keeper,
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
            Self::Keeper => coven::InviteAccess::Keeper,
        }
    }
}
/// One of this device's open invites.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeInvite {
    pub id: String,
    pub member: String,
    /// What names the invite: the address it shares with, or on S3 the id of
    /// the key it carries. None for a library that a computer or bae cloud
    /// keeps, where nothing names an invite's person before they join.
    pub label: Option<String>,
    /// The letters an avatar draws for the invite's label.
    pub label_initials: Option<String>,
    /// The role the new person gets. None for an invite that gives a member new
    /// keys, who keeps the role they have.
    pub role: Option<BridgeMemberRole>,
    /// When the person made it, on this device's clock.
    pub made_at: std::time::SystemTime,
    /// When it ends by itself, on the same clock.
    pub ends_at: std::time::SystemTime,
    /// The access the invite grants; on S3 the id of the key it carries.
    pub access: BridgeMemberAccess,
    pub shown: BridgeInviteShown,
    /// Why coven holds the invite's work, when it does: a refused check or a
    /// failed grant, which cancelling the invite ends. None while `shown` is
    /// [`BridgeInviteShown::WaitingForStorage`].
    pub held: Option<bae_bridge_shared::BridgePendingWait>,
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
/// A row of People's invites: an open invite, or one a sharing refusal ended.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BridgeInviteEntry {
    Open { invite: BridgeInvite },
    Refused { refused: BridgeRefusedInvite },
}
/// Where an open invite stands.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum BridgeInviteShown {
    /// Sync is granting the invite's access, or [`BridgeInvite::held`] says
    /// why it can't; its code comes once it has.
    Granting,
    /// The access is not granted, no hold stops it, and this device is
    /// offline: the grant waits for this device to reach its storage.
    WaitingForStorage,
    /// Its code, to show again, and how far its person has come.
    Code { code: String, progress: BridgeInviteProgress },
}
/// How far an invite whose code can be shown has come.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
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

/// The person using this device, the other people, and how many people and
/// devices the library has.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMembersView {
    pub own: Option<crate::types::BridgeLibraryMember>,
    pub others: Vec<crate::types::BridgeLibraryMember>,
    /// Everyone in the library, this device's person included.
    pub members: u64,
    /// The active devices of everyone in the library.
    pub devices: u64,
}
