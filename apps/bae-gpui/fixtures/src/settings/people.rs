//! Libraries whose People and devices pages shots and tests draw.

use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeActiveDevice, BridgeAddDevice, BridgeAdminChange, BridgeAdminChangeKind,
    BridgeAdminChangePlace, BridgeAdminChangeState, BridgeAdminChanges, BridgeDropboxLocation,
    BridgeError, BridgeErrorCategory, BridgeHistorySharing, BridgeInvite, BridgeInviteProgress,
    BridgeInviteShown, BridgeJoinRequest, BridgeLibraryMember, BridgeMember, BridgeMemberAccess,
    BridgeMemberRole, BridgeMemberRoleChange, BridgeMembersView, BridgePictureFit, BridgeProfile,
    BridgeRecordedStorage, BridgeStorageLocation, BridgeSyncTone,
};
use bae_gpui_bae_kit_services::ImageContent;
use bae_gpui_fake_core::{sync_shown, with_storage, FakeLibrary, FakeMemberSettings};

use super::kept_library::COMPUTER;
use crate::board_picture_bytes;

/// The member ID of this computer's person.
const ANA: &str = "member-1";

/// Ben's member ID.
pub const BEN: &str = "4a1f2c3d-0000-4000-8000-000000000002";

fn device(id: u64, name: &str) -> BridgeActiveDevice {
    BridgeActiveDevice {
        id,
        name: name.into(),
        is_self: false,
        keeps_library: false,
        can_remove: true,
    }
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
            keeping_computer: None,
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
    let mut ana = member(ANA, "Ana", BridgeMemberRole::Admin, vec![laptop, device(2, "Phone")]);
    ana.membership.is_self = true;
    let mut ben = member(BEN, "Ben", BridgeMemberRole::Member, vec![device(3, "Tablet")]);
    ben.membership.can_remove = true;
    ben.membership.role_change =
        Some(BridgeMemberRoleChange { role: BridgeMemberRole::Admin, enabled: true });
    BridgeMembersView { own: Some(ana), others: vec![ben], members: 2, devices: 3 }
}

/// The library of [`household`], synced to S3.
pub fn library() -> FakeLibrary {
    let library = super::library::synced("core.sync.synced", BridgeSyncTone::Success);
    library.set_members(Ok(household()));
    library
}

/// [`library`], after `edit` changes the people.
fn edited(edit: impl FnOnce(&mut BridgeMembersView)) -> FakeLibrary {
    let mut view = household();
    edit(&mut view);
    let library = library();
    library.set_members(Ok(view));
    library
}

/// `library` as the boards draw it, where the person beside this computer's has a picture. Its
/// file is a board picture, which a shot has and a test does not.
pub fn with_picture(library: FakeLibrary) -> FakeLibrary {
    let version = "picture";
    library.edit_members(|view| {
        let other = view.others[0].profile.as_mut().expect("the other person has a profile");
        other.avatar_version = Some(version.into());
    });
    answer_picture(&library, BEN, version, "Oren Lusk");
    library
}

/// [`edited`] with its [picture](with_picture).
fn drawn(edit: impl FnOnce(&mut BridgeMembersView)) -> FakeLibrary {
    with_picture(edited(edit))
}

/// Has `library` answer the picture of `member` at `version` with the board picture `name`.
fn answer_picture(library: &FakeLibrary, member: &str, version: &str, name: &str) {
    let picture = ImageContent::Avatar { member: member.into(), version: version.into() };
    let bytes = Ok(Some(board_picture_bytes(name)));
    library.images.answer_image(&picture, 28, BridgePictureFit::Cover, bytes);
}

/// `library` on the storage at `location`.
fn kept_at(mut library: FakeLibrary, location: BridgeStorageLocation) -> FakeLibrary {
    library.seed =
        Ok(with_storage(BridgeRecordedStorage { location: Some(location), access: None }));
    library
}

/// [`drawn`] on Dropbox, as most boards draw the library.
fn dropbox(edit: impl FnOnce(&mut BridgeMembersView)) -> FakeLibrary {
    let location = BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "1".into() },
        account_label: None,
        folder_label: None,
    };
    kept_at(drawn(edit), location)
}

/// The household's library on Dropbox.
pub fn on_dropbox() -> FakeLibrary {
    dropbox(|_| {})
}

/// The household's library on OneDrive.
pub fn on_onedrive() -> FakeLibrary {
    let location = BridgeStorageLocation::OneDrive {
        drive_id: "drive-1".into(),
        folder_id: "folder-1".into(),
        account_label: None,
        folder_label: None,
    };
    kept_at(drawn(|_| {}), location)
}

/// The household's library on S3.
pub fn on_s3() -> FakeLibrary {
    drawn(|_| {})
}

/// [`on_dropbox`] while this computer is offline.
pub fn offline() -> FakeLibrary {
    let mut library = on_dropbox();
    library.sync_shown = sync_shown("core.sync.offline", BridgeSyncTone::Warning);
    library
}

/// Makes Ben an admin, whose role this computer's person can change when `enabled`.
fn make_admin(view: &mut BridgeMembersView, enabled: bool) {
    let ben = &mut view.others[0].membership;
    ben.role = BridgeMemberRole::Admin;
    ben.role_change = Some(BridgeMemberRoleChange { role: BridgeMemberRole::Member, enabled });
}

/// [`on_dropbox`], where Ben is an admin too.
pub fn ben_admin() -> FakeLibrary {
    dropbox(|view| make_admin(view, true))
}

/// The library where this computer's person is a member and Ben is its admin.
pub fn as_member() -> FakeLibrary {
    dropbox(|view| {
        make_admin(view, false);
        view.others[0].membership.can_remove = false;
        own(view).membership.role = BridgeMemberRole::Member;
    })
}

/// Has Ben reach the storage with an S3 key of his own.
fn give_ben_a_key(view: &mut BridgeMembersView) {
    let access_key_id = "AKIA4EXAMPLEBEN".into();
    view.others[0].membership.access = Some(BridgeMemberAccess::S3AccessKey { access_key_id });
}

/// [`on_s3`], where Ben has a key of his own.
pub fn ben_with_key() -> FakeLibrary {
    drawn(give_ben_a_key)
}

/// [`library`], where Ben has a key of his own.
pub fn library_with_keys() -> FakeLibrary {
    let mut view = household();
    give_ben_a_key(&mut view);
    let library = library();
    library.set_members(Ok(view));
    library
}

fn own(view: &mut BridgeMembersView) -> &mut BridgeLibraryMember {
    view.own.as_mut().expect("the household has this computer's person")
}

fn own_profile(view: &mut BridgeMembersView) -> &mut BridgeProfile {
    own(view).profile.as_mut().expect("Ana has a profile")
}

/// [`on_dropbox`], where this computer's person has the name `name`.
pub fn renamed(name: &str) -> FakeLibrary {
    dropbox(|view| own_profile(view).name = name.into())
}

/// [`on_dropbox`], where this computer's person has a picture too.
pub fn own_picture() -> FakeLibrary {
    let version = "picture";
    let library = dropbox(|view| own_profile(view).avatar_version = Some(version.into()));
    answer_picture(&library, ANA, version, "Ines Hart");
    library
}

/// [`on_dropbox`], where this computer's person shares their new plays as `sharing` says.
pub fn sharing(sharing: BridgeHistorySharing) -> FakeLibrary {
    dropbox(|view| own_profile(view).history_sharing = sharing)
}

/// The household's library kept on `computer`, or on this one with no name, after `edit`.
fn on_computer(computer: Option<&str>, edit: impl FnOnce(&mut BridgeMembersView)) -> FakeLibrary {
    let computer = computer.map(Into::into);
    kept_at(edited(edit), BridgeStorageLocation::OwnComputer { computer })
}

/// Has the device at `index` of `member` keep the library, which nobody can remove then.
fn keep_on(member: &mut BridgeMember, index: usize) {
    let device = &mut member.active_devices[index];
    device.keeps_library = true;
    device.can_remove = false;
    member.keeping_computer = Some(device.name.clone());
    member.can_remove = false;
}

/// The household's library, which Ana's laptop, this computer, keeps.
pub fn kept_here() -> FakeLibrary {
    on_computer(None, |view| keep_on(&mut own(view).membership, 0))
}

/// [`kept_here`], where Ana has removed an old phone and replaced an old laptop.
pub fn kept_here_with_removed_devices() -> FakeLibrary {
    on_computer(None, |view| {
        keep_on(&mut own(view).membership, 0);
        super::devices::add_former(&mut own(view).membership);
    })
}

/// The household's library, which another computer of this computer's person keeps and which does
/// not answer.
pub fn kept_on_a_silent_computer() -> FakeLibrary {
    let mut library = on_computer(Some(COMPUTER), |view| {
        let own = &mut own(view).membership;
        own.active_devices.insert(1, device(4, COMPUTER));
        own.active_device_count += 1;
        keep_on(own, 1);
        view.devices += 1;
    });
    library.sync_shown = super::kept_library::no_answer();
    let code = "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    library.pairing = BridgeAddDevice { id: "1".into(), code: code.into(), qr_text: code.into() };
    library
}

/// The library on Ben's computer, which Ana's computer keeps. Ben and Ana are both admins.
pub fn kept_on_anas_computer() -> FakeLibrary {
    on_computer(Some(COMPUTER), |view| {
        own_profile(view).name = "Ben".into();
        make_admin(view, true);
        let ana = &mut view.others[0];
        ana.profile.as_mut().expect("Ana has a profile").name = "Ana".into();
        ana.membership.active_devices.insert(0, device(4, COMPUTER));
        ana.membership.active_device_count += 1;
        keep_on(&mut ana.membership, 0);
        view.devices += 1;
    })
}

/// An invite for a member of a library that a computer keeps, made at 2:14 PM on Dec 31 in UTC
/// for a week.
pub fn invite_for_nobody() -> BridgeInvite {
    let made_at = std::time::UNIX_EPOCH + Duration::from_secs(1_798_726_440);
    BridgeInvite {
        label: None,
        label_initials: None,
        made_at,
        ends_at: made_at + Duration::from_secs(7 * 24 * 60 * 60),
        access: BridgeMemberAccess::KeepingComputer,
        ..invite(
            "",
            "",
            BridgeInviteShown::Code {
                code: "CVI1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".into(),
                progress: BridgeInviteProgress::Waiting,
            },
        )
    }
}

/// An invite to `address`, whose picture shows `initials` and whose sheet shows `shown`.
pub fn invite(address: &str, initials: &str, shown: BridgeInviteShown) -> BridgeInvite {
    BridgeInvite {
        id: "11".into(),
        member: "member-9".into(),
        label: Some(address.into()),
        label_initials: Some(initials.into()),
        role: Some(BridgeMemberRole::Member),
        made_at: std::time::UNIX_EPOCH,
        ends_at: std::time::UNIX_EPOCH,
        access: BridgeMemberAccess::ProviderAccount { email: address.into() },
        shown,
        held: None,
    }
}

/// The invite to dan@example.com, whose request to join this computer decides.
pub fn deciding() -> BridgeInvite {
    // A request names its invite by the invite's id, which is a UUID.
    let id = "00000000-0000-4000-8000-000000000011";
    let request = BridgeJoinRequest::fixture(id, "Dan", "Dan's laptop", 412_778);
    let progress = BridgeInviteProgress::Deciding { request: Arc::new(request) };
    let shown = BridgeInviteShown::Code { code: "CVI1-ABCDEFGH".into(), progress };
    BridgeInvite { id: id.into(), ..invite("dan@example.com", "D", shown) }
}

/// The change from this computer that makes Ben an admin, in `state`, and where it shows.
pub fn make_ben_admin(
    state: BridgeAdminChangeState,
) -> (BridgeAdminChangePlace, BridgeAdminChanges) {
    let change = BridgeAdminChange {
        operation: 1,
        change: BridgeAdminChangeKind::SetRole {
            member: BEN.into(),
            member_name: Some("Ben".into()),
            role: BridgeMemberRole::Admin,
        },
        state,
    };
    let place = BridgeAdminChangePlace::Member { member: BEN.into() };
    (place, BridgeAdminChanges { changes: vec![change], any: true })
}

/// Has each write to the library's people fail from here on.
pub fn refuse_writes(members: &FakeMemberSettings) {
    let refusal =
        BridgeError::diagnostic(BridgeErrorCategory::Config, "the fixture refuses the write");
    members.replies.lock().expect("the replies are unpoisoned").write = Err(refusal);
}
