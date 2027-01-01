//! Libraries whose Your devices page shots and tests draw.

use bae_gpui_bae_kit::{
    BridgeActiveDevice, BridgeAddDevice, BridgeFormerDevice, BridgeFormerDeviceState, BridgeMember,
    BridgeMemberRef, BridgeMembersView,
};
use bae_gpui_fake_core::{fake_alone, FakeLibrary};

fn device(id: u64, name: &str, is_self: bool) -> BridgeActiveDevice {
    BridgeActiveDevice {
        id,
        name: name.into(),
        is_self,
        keeps_library: false,
        can_remove: !is_self,
    }
}

/// The people of a library on this computer's Laptop and its person's Phone, with `more` devices
/// after them.
pub fn people(more: &[(u64, &str)]) -> BridgeMembersView {
    let mut view = fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: "First".into(),
        initials: "F".into(),
        avatar_version: None,
    });
    let own = &mut view.own.as_mut().expect("the people include this computer's").membership;
    own.active_devices = [device(1, "Laptop", true), device(2, "Phone", false)]
        .into_iter()
        .chain(more.iter().map(|&(id, name)| device(id, name, false)))
        .collect();
    own.active_device_count = u32::try_from(own.active_devices.len()).expect("a few devices");
    view.devices = u64::from(own.active_device_count);
    view
}

/// The library of [`people`] with no other device, whose pairing has the code that the boards
/// draw.
pub fn library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.set_members(Ok(people(&[])));
    let code = "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    library.pairing = BridgeAddDevice { id: "1".into(), code: code.into(), qr_text: code.into() };
    library
}

/// Has `member` have removed an old phone and replaced an old laptop.
pub(super) fn add_former(member: &mut BridgeMember) {
    member.former_devices = vec![
        BridgeFormerDevice {
            id: 3,
            name: "Old phone".into(),
            state: BridgeFormerDeviceState::Removed,
        },
        BridgeFormerDevice {
            id: 4,
            name: "Old laptop".into(),
            state: BridgeFormerDeviceState::Replaced,
        },
    ];
    member.former_device_count = 2;
}

/// [`library`], whose person has removed an old phone and replaced an old laptop.
pub fn library_with_removed_devices() -> FakeLibrary {
    let mut view = people(&[]);
    add_former(&mut view.own.as_mut().expect("the people include this computer's").membership);
    let library = library();
    library.set_members(Ok(view));
    library
}
