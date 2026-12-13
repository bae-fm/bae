//! The people screens' reads: who is in the library and on which devices, with
//! each person's profile.

use crate::types::{
    BridgeActiveDevice, BridgeFormerDevice, BridgeHistorySharing, BridgeMemberAccess,
    BridgeMemberRole, BridgeMemberRoleChange, BridgeMembersView, BridgeMembership,
};
use bae_bridge_shared::BridgeFormerDeviceState;
use bae_members::profiles::HistorySharing;
use bae_store::{exactly_one, DbError, Store};

// Each member of the library, current or removed, as the people screens show
// them, with their devices.
coven::fragment!(
    ListedMember {
        struct ActiveDeviceShown { id: hex, name: String, is_self: bool, can_remove: bool }
        struct FormerDeviceShown { id: hex, name: String, state: String }
        member_id: coven::MemberId,
        removed: sql,
        role: coven::MemberRole,
        is_self: bool,
        can_remove: bool,
        role_change_target: Option<coven::MemberRole>,
        viewer_is_admin: bool,
        account: Option<String>,
        access_key_id: Option<String>,
        active_devices: json<Vec<ActiveDeviceShown>>,
        former_devices: json<Vec<FormerDeviceShown>>,
        active_device_count: u32,
        former_device_count: u32,
    }
    record BridgeMember {
        id: String = crate::reads::members::member_id_text(member_id),
        role: crate::types::BridgeMemberRole = crate::reads::members::member_role(role),
        access: Option<crate::types::BridgeMemberAccess> =
            crate::reads::members::member_access(account, access_key_id)?,
        is_self,
        can_remove,
        role_change: Option<crate::types::BridgeMemberRoleChange> =
            crate::reads::members::shown_role_change(role_change_target, viewer_is_admin),
        active_devices: Vec<crate::types::BridgeActiveDevice> =
            crate::reads::members::shown_active_devices(active_devices)?,
        former_devices: Vec<crate::types::BridgeFormerDevice> =
            crate::reads::members::shown_former_devices(former_devices)?,
        active_device_count,
        former_device_count,
    },
    r#"
    SELECT member.member_id, member.removed, member.role, member.is_self, member.can_remove,
           member.role_change_target, member.viewer_is_admin, member.account, member.access_key_id,
           member.active_devices, member.former_devices,
           member.active_device_count, member.former_device_count
    FROM @bae_members::membership::fragments::Member AS member
"#
);

// A person's profile as the people screens show it, with the version of their
// avatar, which an app caches the image `AppHandle::avatar` reads under; it
// moves whenever the avatar's bytes do, and when an avatar this device couldn't
// read becomes readable. `initials` are the letters an avatar draws while the
// person has no picture.
coven::fragment!(
    ListedProfile {
        profile_id: coven::MemberId,
        history_sharing: bae_members::profiles::HistorySharing,
        avatar_version: Option<String>,
    }
    record BridgeProfile {
        id: String = crate::reads::members::member_id_text(profile_id),
        name,
        initials: String = crate::reads::members::initials_of(name),
        history_sharing: crate::types::BridgeHistorySharing =
            crate::reads::members::shown_history_sharing(history_sharing),
        avatar_version,
    },
    r#"
    SELECT profile.id AS profile_id, profile.name, profile.history_sharing,
           profile.version AS avatar_version
    FROM @bae_members::profiles::fragments::ProfileRow AS profile
"#
);

// Someone in the library: their membership, and their profile, which a device
// of theirs writes as it registers: another device may read the membership
// before that write has synced.
coven::fragment!(
    ListedLibraryMember record BridgeLibraryMember { profile, membership = member },
    r#"
    SELECT member.*, profile.*
    FROM @crate::reads::members::ListedMember AS member
    LEFT JOIN @crate::reads::members::ListedProfile AS profile
           ON profile.profile_id = member.member_id
"#
);

// Whether the person using this device is an admin.
coven::fragment!(
    Viewer { self_is_admin: bool },
    r#"
    SELECT viewer.self_is_admin
    FROM @bae_members::membership::fragments::SelfIsAdmin AS viewer
"#
);

// The language this device orders names in.
coven::fragment!(
    NameOrder { language: sql },
    r#"
    SELECT sort.language
    FROM @bae_records::records::name_sort::NameSortLanguage AS sort
"#
);

// The members who remain in the library, in member-id order, each beside
// whether the person using this device is an admin.
coven::read!(
    CurrentMembers,
    r#"
    SELECT member.*, viewer.*
    FROM @crate::reads::members::ListedMember AS member
    JOIN @crate::reads::members::Viewer AS viewer ON 1
    WHERE NOT member.removed
    ORDER BY member.member_id
"#
);

// The current members: first the one using this device, which coven marks as
// this device's own, then the others. Of the others, those with a profile come
// first, by its name in the device's language; the read reads `name_sort`, so
// coven reruns it when the device's language changes. Those with no profile
// yet follow, and member id orders the rest.
coven::read!(
    CurrentMembersWithProfiles,
    r#"
    SELECT listed.*
    FROM @crate::reads::members::ListedLibraryMember AS listed
    JOIN @crate::reads::members::NameOrder AS sort ON 1
    WHERE NOT listed.removed
    ORDER BY NOT listed.is_self, listed.profile_id IS NULL,
             bae_name_key(listed.name, sort.language), listed.member_id
"#
);

// How many people the library has and how many active devices they have.
coven::read!(
    MemberCounts { members: u32, devices: u32 },
    r#"
    SELECT count(*) AS members, coalesce(sum(member.active_device_count), 0) AS devices
    FROM @crate::reads::members::ListedMember AS member
    WHERE NOT member.removed
"#
);

// The current member `:member`.
coven::read!(
    CurrentMember(member: coven::MemberId),
    r#"
    SELECT listed.*
    FROM @crate::reads::members::ListedLibraryMember AS listed
    WHERE listed.member_id = :member AND NOT listed.removed
"#
);

/// The library's members and their devices, live.
pub(crate) fn subscribe_members(store: &Store) -> coven::LiveQuery<BridgeMembership, DbError> {
    store.subscribe(CurrentMembersParams {}).process(membership_of)
}

fn membership_of(rows: Vec<CurrentMembersRow>) -> Result<BridgeMembership, DbError> {
    // An admin is a current member, so a read that returns no row has none.
    let self_is_admin = rows.first().is_some_and(|row| row.viewer.self_is_admin);
    let members = rows.into_iter().map(|row| row.member.record()).collect::<Result<_, _>>()?;
    Ok(BridgeMembership { members, self_is_admin })
}

/// The person using this device, the other people, and how many people and
/// devices the library has, live: a statement for the people and one for the
/// counts, over one snapshot of coven's members and devices and the profiles,
/// so a screen draws its sections and its counts from the same moment.
pub(crate) fn subscribe_members_view(
    store: &Store,
) -> coven::LiveQuery<BridgeMembersView, DbError> {
    store
        .subscribe(coven::Both(CurrentMembersWithProfilesParams {}, MemberCountsParams {}))
        .process(members_view_of)
}

fn members_view_of(
    (members, counts): (Vec<CurrentMembersWithProfilesRow>, Vec<MemberCountsRow>),
) -> Result<BridgeMembersView, DbError> {
    let counts = exactly_one::<MemberCountsParams, _>(counts)?;
    let mut own = None;
    let mut others = Vec::new();
    for row in members {
        let member = row.listed.record()?;
        match member.membership.is_self {
            true => own = Some(member),
            false => others.push(member),
        }
    }
    Ok(BridgeMembersView {
        own,
        others,
        members: counts.members.into(),
        devices: counts.devices.into(),
    })
}

/// The person with member id `member`, live: none once they have left the
/// library, or before their registration has applied.
pub(crate) fn subscribe_member(
    store: &Store,
    member: coven::MemberId,
) -> coven::LiveQuery<Option<BridgeLibraryMember>, DbError> {
    store
        .subscribe_optional(CurrentMemberParams { member })
        .process(|row| Ok(row.map(|row| row.listed.record()).transpose()?))
}

pub(crate) fn member_id_text(member: coven::MemberId) -> String {
    member.0.to_string()
}

pub(crate) fn member_role(role: coven::MemberRole) -> BridgeMemberRole {
    BridgeMemberRole::from_core(role)
}

pub(crate) fn shown_role_change(
    role: Option<coven::MemberRole>,
    enabled: bool,
) -> Option<BridgeMemberRoleChange> {
    role.map(|role| BridgeMemberRoleChange { role: member_role(role), enabled })
}

pub(crate) fn initials_of(name: String) -> String {
    bae_members::profiles::initials(&name)
}

pub(crate) fn shown_history_sharing(sharing: HistorySharing) -> BridgeHistorySharing {
    BridgeHistorySharing::from_core(sharing)
}

/// How a member reaches storage: none for the library's creator until Set up
/// storage records theirs.
pub(crate) fn member_access(
    account: Option<String>,
    access_key_id: Option<String>,
) -> Result<Option<BridgeMemberAccess>, DbError> {
    let access = coven::MemberAccess::from_columns(account, access_key_id)
        .map_err(|error| DbError::unreadable("a member's access", error.to_string()))?;
    Ok(access.map(BridgeMemberAccess::from_core))
}

/// A device id from its eight bytes.
pub(crate) fn device_id(bytes: &[u8]) -> Result<u64, DbError> {
    <[u8; 8]>::try_from(bytes).map(u64::from_be_bytes).map_err(|error| {
        DbError::unreadable(format!("a device id of {} bytes", bytes.len()), error.to_string())
    })
}

pub(crate) fn shown_active_devices(
    devices: Vec<ActiveDeviceShown>,
) -> Result<Vec<BridgeActiveDevice>, DbError> {
    devices
        .into_iter()
        .map(|device| {
            Ok(BridgeActiveDevice {
                id: device_id(&device.id)?,
                name: device.name,
                is_self: device.is_self,
                can_remove: device.can_remove,
            })
        })
        .collect()
}

/// The fragment's SQL keeps active devices out of the list of former devices,
/// and reads no `is_self` of a former device: this installation's own lost
/// registration reads as removed or replaced like any other.
pub(crate) fn shown_former_devices(
    devices: Vec<FormerDeviceShown>,
) -> Result<Vec<BridgeFormerDevice>, DbError> {
    devices
        .into_iter()
        .map(|device| {
            Ok(BridgeFormerDevice {
                id: device_id(&device.id)?,
                name: device.name,
                state: former_state(&device.state)?,
            })
        })
        .collect()
}

/// How a device in the list of former devices lost access, from coven's name
/// of its `state`.
fn former_state(state: &str) -> Result<BridgeFormerDeviceState, DbError> {
    let unreadable =
        |cause: String| DbError::unreadable(format!("a former device's state {state:?}"), cause);
    let parsed =
        state.parse::<coven::DeviceState>().map_err(|error| unreadable(error.to_string()))?;
    bae_store::FormerDeviceState::of(parsed)
        .map(BridgeFormerDeviceState::from_core)
        .ok_or_else(|| unreadable("the list of former devices holds an active one".to_owned()))
}

#[cfg(test)]
#[path = "members_tests.rs"]
mod tests;
