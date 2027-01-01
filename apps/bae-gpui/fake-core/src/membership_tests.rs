use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibrarySessionHandle, MembershipReads};

use crate::fake_core_contract::{answer, change, command, host, open};
use crate::FakeBridgeHost;

#[test]
fn invite_member() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "invite_member",
        settings.members.invites(),
        || {
            settings.members.invite_member(
                BridgeMemberRole::Member,
                BridgeInviteAccess::HeldS3AccessKey,
                BridgeInviteLifetime::SevenDays,
            )
        },
        |entries, id| {
            assert!(
                matches!(entries.as_slice(), [BridgeInviteEntry::Open { invite }] if invite.id == id)
            )
        },
    );
}

#[test]
fn cancel_invite() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let id = answer(
        handle.answers(),
        settings.members.invite_member(
            BridgeMemberRole::Member,
            BridgeInviteAccess::HeldS3AccessKey,
            BridgeInviteLifetime::SevenDays,
        ),
    )
    .unwrap();
    change(
        handle.answers(),
        "cancel_invite",
        settings.members.invite(id.clone()).unwrap(),
        || settings.members.cancel_invite(id.clone()),
        |invite, ()| assert!(invite.is_none()),
    );
}

#[test]
fn rename_profile() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "rename_profile",
        settings.members.subscribe_members_view(),
        || settings.members.rename_profile("Changed profile".into()),
        |view, ()| assert_eq!(view.own.unwrap().profile.unwrap().name, "Changed profile"),
    );
}

#[test]
fn set_avatar() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_avatar",
        settings.members.subscribe_members_view(),
        || settings.members.set_avatar(Some(vec![1])),
        |view, ()| assert!(view.own.unwrap().profile.unwrap().avatar_version.is_some()),
    );
}

#[test]
fn set_history_sharing() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_history_sharing",
        settings.members.subscribe_members_view(),
        || settings.members.set_history_sharing(BridgeHistorySharing::Off),
        |view, ()| {
            assert_eq!(
                view.own.unwrap().profile.unwrap().history_sharing,
                BridgeHistorySharing::Off
            )
        },
    );
}

#[test]
fn remove_member() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "remove_member",
        settings.members.member("other".into()).unwrap(),
        || settings.members.remove_member("other".into()),
        |member, ()| assert!(member.is_none()),
    );
}

#[test]
fn set_member_role() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_member_role",
        settings.members.subscribe_members(),
        || settings.members.set_member_role("other".into(), BridgeMemberRole::Admin),
        |membership, ()| assert_eq!(membership.members[1].role, BridgeMemberRole::Admin),
    );
}

fn add_other_person(host: &FakeBridgeHost) {
    host.libraries[0].set_members(Ok(crate::fake_with_other_person()));
}

#[test]
fn remove_device() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "remove_device",
        settings.members.member("other".into()).unwrap(),
        || settings.members.remove_device(9),
        |member, result| {
            assert!(member.unwrap().membership.active_devices.is_empty());
            assert!(!result.offers_cut_off);
        },
    );
}

#[test]
fn confirm_device_cut_off() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "confirm_device_cut_off",
        || settings.members.confirm_device_cut_off(9),
        |result| assert_eq!(result, BridgeDeviceCutOff::Confirmed),
    );
}

#[test]
fn acknowledge_admin_change() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.members.publish_admin_changes(
        BridgeAdminChangePlace::Library,
        BridgeAdminChanges {
            changes: vec![BridgeAdminChange {
                operation: 7,
                change: BridgeAdminChangeKind::RenameLibrary { name: "Library name".into() },
                state: BridgeAdminChangeState::Done,
            }],
            any: true,
        },
    );
    change(
        handle.answers(),
        "acknowledge_admin_change",
        settings.members.admin_changes(BridgeAdminChangePlace::Library).unwrap(),
        || settings.members.acknowledge_admin_change(7),
        |changes, ()| {
            assert!(!changes.any);
            assert!(changes.changes.is_empty());
        },
    );
}

#[test]
fn dismiss_refused_invite() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.members.publish_invites(vec![BridgeInviteEntry::Refused {
        refused: BridgeRefusedInvite {
            operation: 7,
            address: "test@example.test".into(),
            address_initials: "T".into(),
            refusal: BridgeSharingRefusal::InvalidAddress,
            reason_key: BridgeSharingRefusal::InvalidAddress.loc_key().into(),
        },
    }]);
    change(
        handle.answers(),
        "dismiss_refused_invite",
        settings.members.invites(),
        || settings.members.dismiss_refused_invite(7),
        |invites, ()| assert!(invites.is_empty()),
    );
}

fn decide_join(command: &str) {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let members = &settings.members;
    members.publish_waiting_request(
        Vec::new(),
        Some(BridgeInvite {
            id: "invite-1".into(),
            member: "joining".into(),
            label: Some("test@example.test".into()),
            label_initials: Some("T".into()),
            role: Some(BridgeMemberRole::Member),
            made_at: std::time::UNIX_EPOCH,
            ends_at: std::time::UNIX_EPOCH,
            access: BridgeMemberAccess::ProviderAccount { email: "test@example.test".into() },
            shown: BridgeInviteShown::Granting,
            held: None,
        }),
    );
    change(
        handle.answers(),
        command,
        members.waiting_join_request(Vec::new()).unwrap(),
        || members.decide_join(command, "invite-1"),
        |invite, ()| assert!(invite.is_none()),
    );
}

#[test]
fn approve_join_request() {
    decide_join("approve_join_request");
}

#[test]
fn decline_join_request() {
    decide_join("decline_join_request");
}
