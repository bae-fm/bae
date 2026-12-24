//! Libraries whose People and devices pages shots and tests draw.

use bae_gpui_bae_kit::{
    BridgeActiveDevice, BridgeHistorySharing, BridgeLibraryMember, BridgeMember,
    BridgeMemberAccess, BridgeMemberRole, BridgeMemberRoleChange, BridgeMembersView, BridgeProfile,
    BridgeSyncStatusWord, BridgeSyncTone,
};
use bae_gpui_fake_core::FakeLibrary;

/// Ben's member ID.
pub const BEN: &str = "4a1f2c3d-0000-4000-8000-000000000002";

fn device(id: u64, name: &str) -> BridgeActiveDevice {
    BridgeActiveDevice { id, name: name.into(), is_self: false, can_remove: true }
}

fn member(
    id: &str,
    name: &str,
    role: BridgeMemberRole,
    devices: Vec<BridgeActiveDevice>,
) -> BridgeLibraryMember {
    BridgeLibraryMember {
        profile: Some(BridgeProfile {
            id: id.into(),
            name: name.into(),
            initials: name.chars().take(1).collect(),
            history_sharing: BridgeHistorySharing::Private,
            avatar_version: None,
        }),
        membership: BridgeMember {
            id: id.into(),
            role,
            access: None,
            is_self: false,
            can_remove: false,
            role_change: None,
            active_device_count: u32::try_from(devices.len()).expect("a few devices"),
            active_devices: devices,
            former_devices: vec![],
            former_device_count: 0,
        },
    }
}

/// Ana, the admin whose computer this is, with a laptop and a phone, and Ben, a member with a
/// tablet.
pub fn household() -> BridgeMembersView {
    let laptop = BridgeActiveDevice { is_self: true, can_remove: false, ..device(1, "Laptop") };
    let mut ana =
        member("member-1", "Ana", BridgeMemberRole::Admin, vec![laptop, device(2, "Phone")]);
    ana.membership.is_self = true;
    let mut ben = member(BEN, "Ben", BridgeMemberRole::Member, vec![device(3, "Tablet")]);
    ben.membership.can_remove = true;
    ben.membership.role_change =
        Some(BridgeMemberRoleChange { role: BridgeMemberRole::Admin, enabled: true });
    BridgeMembersView { own: Some(ana), others: vec![ben], members: 2, devices: 3 }
}

/// The library of [`household`], synced to S3.
pub fn library() -> FakeLibrary {
    let library = super::library::synced(BridgeSyncStatusWord::Synced, BridgeSyncTone::Success);
    library.set_members(Ok(household()));
    library
}

/// [`library`], where Ben reaches the storage with an S3 key of his own.
pub fn library_with_keys() -> FakeLibrary {
    let mut view = household();
    let access_key_id = "AKIAIOSFODNN7EXAMPLE".into();
    view.others[0].membership.access = Some(BridgeMemberAccess::S3AccessKey { access_key_id });
    let library = library();
    library.set_members(Ok(view));
    library
}
