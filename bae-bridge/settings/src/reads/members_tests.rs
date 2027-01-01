use super::*;
use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::{
    installation_in, on_app_runtime, run_two_device_test, Household,
};

/// How a `coven_members` row reaches storage: an account, an S3 key id, or,
/// for the library's creator until Set up storage records theirs, neither.
/// Both at once is no row coven writes.
#[test]
fn a_members_access_is_an_account_a_key_or_not_yet_recorded() {
    let read = |account: Option<&str>, key: Option<&str>| {
        member_access(account.map(str::to_string), key.map(str::to_string))
    };
    assert_eq!(
        read(Some("ana@example.com"), None).unwrap(),
        Some(BridgeMemberAccess::ProviderAccount { email: "ana@example.com".into() })
    );
    assert_eq!(
        read(None, Some("AKIA1")).unwrap(),
        Some(BridgeMemberAccess::S3AccessKey { access_key_id: "AKIA1".into() })
    );
    assert_eq!(read(None, None).unwrap(), None);
    assert!(read(Some("ana@example.com"), Some("AKIA1")).is_err());
}

/// A member row reads each former device's state by coven's name of it, and
/// fails on text that names no state of coven's.
#[test]
fn a_former_devices_state_reads_by_coven_s_name() {
    let former = |id: u8, name: &str, state: &str| FormerDeviceShown {
        id: vec![0, 0, 0, 0, 0, 0, 0, id],
        name: name.into(),
        state: state.into(),
    };
    assert_eq!(
        shown_former_devices(vec![
            former(2, "Old Phone", "replaced"),
            former(3, "Tablet", "removed")
        ])
        .unwrap(),
        [
            BridgeFormerDevice {
                id: 2,
                name: "Old Phone".into(),
                state: BridgeFormerDeviceState::Replaced
            },
            BridgeFormerDevice {
                id: 3,
                name: "Tablet".into(),
                state: BridgeFormerDeviceState::Removed
            },
        ]
    );
    assert!(shown_former_devices(vec![former(2, "Old Phone", "lost")]).is_err());
}

/// Rowan joins Robin's household. Each side's people screen reads itself as
/// this device's person and the other as the other person, counting two
/// people and two devices, and a person's page reads one by member id. Robin,
/// an admin, may remove Rowan and Rowan's device; Rowan may remove neither
/// Robin nor Robin's device; neither may remove themself or this device.
/// Robin can make Rowan an admin. Rowan reads the other role with the action off.
#[test]
fn a_joined_library_lists_its_two_people_and_who_may_remove_whom() {
    on_app_runtime(async {
        let household = Household::new().await;
        let dirs: Vec<_> = (0..3).map(|_| bae_util::test_files::TestFolder::new()).collect();
        let owner = household.owners_library(dirs[0].path()).await;
        let rowan = household
            .joined_library("guest-key", "Rowan", &installation_in(&dirs[1]), dirs[2].path())
            .await;
        owner.manager().attach_and_start_sync().await.unwrap();
        let _often = (
            owner.store().sync_often(bae_store::test_devices::SYNC_OFTEN),
            rowan.store().sync_often(bae_store::test_devices::SYNC_OFTEN),
        );

        let mut rowans = subscribe_members_view(rowan.store());
        let rowans = query_matching(&mut rowans, |view| {
            view.own.is_some()
                && view.others.iter().any(|person| person.profile.is_some())
                && view.devices == 2
        })
        .await;
        let mut robins = subscribe_members_view(owner.store());
        let robins = query_matching(&mut robins, |view| {
            view.own.is_some()
                && view.others.iter().any(|person| person.profile.is_some())
                && view.devices == 2
        })
        .await;
        assert_eq!((rowans.members, robins.members), (2, 2));

        let own = robins.own.expect("Robin is in");
        let other = &robins.others[0];
        assert!(own.membership.is_self && !own.membership.can_remove);
        assert!(!own.membership.active_devices[0].can_remove);
        assert_eq!(other.profile.as_ref().map(|profile| profile.name.as_str()), Some("Rowan"));
        assert_eq!(own.membership.role_change, None);
        assert_eq!(
            other.membership.role_change,
            Some(BridgeMemberRoleChange { role: BridgeMemberRole::Admin, enabled: true })
        );
        assert!(other.membership.can_remove);
        assert!(other.membership.active_devices[0].can_remove);

        let rowans_other = &rowans.others[0];
        assert!(!rowans_other.membership.can_remove);
        assert!(!rowans_other.membership.active_devices[0].can_remove);

        let id: coven::MemberId = rowans_other.membership.id.parse().unwrap();
        let mut page = subscribe_member(rowan.store(), id);
        let page = query_matching(&mut page, Option::is_some).await.unwrap();
        assert_eq!(page.membership.id, rowans_other.membership.id);
        assert!(!page.membership.is_self);
        assert_eq!(
            page.membership.role_change,
            Some(BridgeMemberRoleChange { role: BridgeMemberRole::Member, enabled: false })
        );

        let id: coven::MemberId = other.membership.id.parse().unwrap();
        let mut page = subscribe_member(owner.store(), id);
        let page = query_matching(&mut page, Option::is_some).await.unwrap();
        assert_eq!(
            page.membership.role_change,
            Some(BridgeMemberRoleChange { role: BridgeMemberRole::Admin, enabled: true })
        );

        let mut members = subscribe_members(owner.store());
        let members = query_matching(&mut members, |members| members.members.len() == 2).await;
        assert!(members.self_is_admin);

        rowan.manager().close().await.unwrap();
        owner.manager().close().await.unwrap();
    });
}

/// A person's own other device is theirs to remove, and this device never is.
#[test]
fn a_person_may_remove_their_own_other_device() {
    run_two_device_test(async |devices| {
        let laptop = devices.a();
        let mut members = subscribe_members(laptop.store());
        let members = query_matching(&mut members, |members| {
            members.members.iter().any(|member| member.active_devices.len() == 2)
        })
        .await;
        let [member] = members.members.as_slice() else {
            panic!("one person: {members:?}");
        };
        assert!(!member.can_remove);
        for device in &member.active_devices {
            assert_eq!(device.can_remove, !device.is_self, "{device:?}");
        }
    });
}

/// Nobody removes the computer that keeps the library, or its person: the other
/// devices sync with it. Its person's other devices and every other person can
/// be removed as in a library in a cloud.
#[test]
fn nobody_can_remove_the_computer_that_keeps_the_library() {
    use bae_app_base::test_libraries::kept_computer::{KeepingComputer, NewDevice};

    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        let rowans = computer.joined_by_rowan(coven::MemberRole::Admin).await;
        for device in [&computer.device, &laptop, &rowans] {
            let mut members = subscribe_members(device.library.store());
            let members = query_matching(&mut members, |members| {
                members.members.iter().map(|member| member.active_devices.len()).sum::<usize>() == 3
            })
            .await;
            assert!(members.self_is_admin);
            for member in &members.members {
                let keeps = member.active_devices.iter().filter(|device| device.keeps_library);
                let keeps = keeps.count();
                // The person has the computer and the laptop, and Rowan one
                // device.
                assert_eq!(keeps, member.active_devices.len() - 1, "{member:?}");
                assert_eq!(member.can_remove, !member.is_self && keeps == 0, "{member:?}");
                assert_eq!(member.keeping_computer.is_some(), keeps == 1, "{member:?}");
                for device in &member.active_devices {
                    assert_eq!(
                        device.can_remove,
                        !device.is_self && !device.keeps_library,
                        "{device:?}"
                    );
                }
            }
        }
        rowans.close().await;
        laptop.close().await;
        computer.close().await;
    });
}

/// The people list lists the other people by their profiles' names in the
/// device's language, and lists them again when the language changes: the
/// root order puts Östen before Zoe, and Swedish puts ö after z.
#[test]
fn the_people_list_others_by_name_in_the_devices_language() {
    on_app_runtime(async {
        let household = Household::new().await;
        let dirs: Vec<_> = (0..5).map(|_| bae_util::test_files::TestFolder::new()).collect();
        let zoe = household
            .joined_library("zoe-key", "Zoe", &installation_in(&dirs[0]), dirs[1].path())
            .await;
        let osten = household
            .joined_library("osten-key", "Östen", &installation_in(&dirs[2]), dirs[3].path())
            .await;
        let owner = household.owners_library(dirs[4].path()).await;
        let _often = (
            owner.store().sync_often(bae_store::test_devices::SYNC_OFTEN),
            zoe.store().sync_often(bae_store::test_devices::SYNC_OFTEN),
            osten.store().sync_often(bae_store::test_devices::SYNC_OFTEN),
        );
        owner.manager().attach_and_start_sync().await.unwrap();
        let names = |view: &BridgeMembersView| -> Vec<String> {
            view.others
                .iter()
                .filter_map(|person| person.profile.as_ref().map(|profile| profile.name.clone()))
                .collect()
        };
        let mut view = subscribe_members_view(owner.store());

        let listed = query_matching(&mut view, |view| names(view).len() == 2).await;
        assert_eq!(names(&listed), ["Östen", "Zoe"]);

        owner.records().set_sort_language("sv").await.unwrap();

        query_matching(&mut view, |view| names(view) == ["Zoe", "Östen"]).await;
        for library in [zoe, osten, owner] {
            library.manager().close().await.unwrap();
        }
    });
}
