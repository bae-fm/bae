use super::*;
use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::{
    installation_in, loaded, on_app_runtime, run_two_device_test, Household,
};
use bae_store::test_fixtures::bare_statements;
use coven::StoreChange;

/// The changes that show in `place` of `store`, live.
fn changes_at(
    store: &Store,
    place: BridgeAdminChangePlace,
) -> coven::LiveQuery<BridgeAdminChanges, DbError> {
    AdminChangesRequest::of(&place).unwrap().subscribe(store)
}

/// Each place's statement returns the changes of its own kinds, and every
/// place's statement returns a change whose operation coven lists with a kind
/// no place shows, so that reading that change fails wherever the person
/// looks. A place with no change lists none and says so.
#[test]
fn every_place_returns_a_change_of_a_kind_no_place_shows() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    bae_members::test_fixtures::TEST_SCHEMA.open_bare_library(&connection);
    let ana: coven::MemberId = "00000000-0000-4000-8000-000000000001".parse().unwrap();
    // Journal a change of each place's kinds and one of a kind no place
    // shows, each with what it changes.
    let journal = |change: StoreChange, member: Option<coven::MemberId>| -> i64 {
        let operation = coven::record_change(&connection, change).unwrap();
        bae_members::membership::test_fixtures::plant_admin_operation(
            &connection,
            operation,
            member,
            None,
        )
        .unwrap();
        operation.0
    };
    // The operations the place's read lists, and whether it says the place
    // has a change.
    let read = |place: BridgeAdminChangePlace| -> (Vec<i64>, bool) {
        let request = AdminChangesRequest::of(&place).unwrap();
        let row = bare_statements::row(&connection, &request.0).unwrap();
        let operations = row.listed.changes.iter().map(|change| change.operation).collect();
        (operations, row.listed.place_has_change)
    };
    assert_eq!(read(BridgeAdminChangePlace::Library), (vec![], false));
    let rename = journal(StoreChange::RenameStore { name: "Home".into() }, None);
    let role =
        journal(StoreChange::ChangeRole { member: ana, role: coven::MemberRole::Admin }, Some(ana));
    let removal = journal(StoreChange::RemoveDevice { device: coven::DeviceId(1) }, None);
    let storage = journal(
        StoreChange::SetUpStorage {
            access: coven::MemberAccess::S3AccessKey { access_key_id: "AKIA1".into() },
        },
        None,
    );
    let member = || BridgeAdminChangePlace::Member { member: ana.0.to_string() };
    assert_eq!(read(BridgeAdminChangePlace::Library), (vec![rename, storage], true));
    assert_eq!(read(member()), (vec![role, storage], true));
    assert_eq!(read(BridgeAdminChangePlace::Members), (vec![removal, storage], true));
}

/// Robin renames the library on her laptop while it is offline. The rename
/// is listed as waiting, and the name stays; once the laptop syncs it is
/// done and the library has the name. Dismissing it before then is refused;
/// after, it leaves the list and coven's list of operations with it, and
/// dismissing it again is refused as no admin change of the laptop's.
#[test]
fn a_rename_is_listed_waiting_then_done_until_dismissed() {
    run_two_device_test(async |devices| {
        let laptop = devices.a();
        laptop.stop_sync().await;
        let membership = laptop.membership();
        let mut changes = changes_at(laptop.store(), BridgeAdminChangePlace::Library);
        query_matching(&mut changes, |changes| !changes.any && changes.changes.is_empty()).await;

        membership
            .rename_store(bae_store::EnteredName::parse("Home").unwrap().as_str())
            .await
            .unwrap();
        let waiting = query_matching(&mut changes, |changes| changes.any).await;
        let [BridgeAdminChange {
            operation,
            change: BridgeAdminChangeKind::RenameLibrary { name },
            state: BridgeAdminChangeState::Waiting,
        }] = waiting.changes.as_slice()
        else {
            panic!("one waiting rename: {waiting:?}");
        };
        assert_eq!(name, "Home");
        // A rename shows with the library's name, not on People and devices.
        let mut people = changes_at(laptop.store(), BridgeAdminChangePlace::Members);
        assert!(!people.next_inline().await.unwrap().unwrap().any);
        let operation = coven::OperationId(*operation);
        assert_eq!(laptop.store().store_name().await.unwrap(), "Test Library");
        assert!(membership.acknowledge_admin_change(operation).await.is_err());

        laptop.store().start_sync().await.unwrap();
        query_matching(&mut changes, |changes| {
            changes.changes.len() == 1 && changes.changes[0].state == BridgeAdminChangeState::Done
        })
        .await;
        assert_eq!(laptop.store().store_name().await.unwrap(), "Home");

        membership.acknowledge_admin_change(operation).await.unwrap();
        query_matching(&mut changes, |changes| !changes.any && changes.changes.is_empty()).await;
        let listed = laptop.operations_of_kind("RenameStore").await;
        assert_eq!(listed, 0, "coven still lists the rename");
        let again = membership.acknowledge_admin_change(operation).await;
        assert!(
            matches!(
                again,
                Err(bae_members::admin_change::AdminChangeDismissError::NotAdminChange(again))
                    if again == operation
            ),
            "{again:?}"
        );
    });
}

/// Whether `device` lists the device `id` as one that can sync.
async fn lists_device(
    device: &bae_app_base::test_libraries::TestDevice,
    id: coven::DeviceId,
) -> bool {
    device.membership().registered_devices().await.unwrap().iter().any(|d| d.id == id)
}

/// Robin's laptop, offline, asks to remove her tablet, and her tablet
/// removes the laptop first. Once the laptop syncs it applies its own
/// removal, which ends the change it asked for unmade: nothing refused it,
/// and the laptop lists it as stopped, naming the tablet, because the
/// laptop was removed.
#[test]
fn a_change_this_devices_removal_ends_is_listed_as_stopped() {
    run_two_device_test(async |devices| {
        let (laptop, tablet) = (devices.a(), devices.b());
        let (laptop_id, tablet_id) = (laptop.store().device_id(), tablet.store().device_id());
        laptop.wait_until("the tablet's registration", || lists_device(laptop, tablet_id)).await;
        laptop.stop_sync().await;
        let mut changes = changes_at(laptop.store(), BridgeAdminChangePlace::Members);
        laptop.membership().remove_device(tablet_id).await.unwrap();

        tablet.membership().remove_device(laptop_id).await.unwrap();
        tablet
            .wait_until("the laptop's removal", || async { !lists_device(tablet, laptop_id).await })
            .await;

        laptop.store().start_sync().await.unwrap();
        let stopped = query_matching(&mut changes, |changes| {
            changes.changes.iter().any(|change| change.state != BridgeAdminChangeState::Waiting)
        })
        .await;
        let [BridgeAdminChange {
            change: BridgeAdminChangeKind::RemoveDevice { device, name },
            state: BridgeAdminChangeState::Stopped { stop: BridgeDeviceStop::Removed },
            ..
        }] = stopped.changes.as_slice()
        else {
            panic!("one removal, stopped by the laptop's own: {stopped:?}");
        };
        assert_eq!((*device, name.as_deref()), (tablet_id.0, Some("Device B")));
    });
}

/// Robin's laptop asks to remove a device it hasn't read: coven journals
/// the removal, since a device registered elsewhere may not have reached
/// the laptop yet. The change is listed waiting, with no name to show, and
/// once the laptop syncs and still finds no such device, the library
/// refuses it as gone.
#[test]
fn a_removal_of_a_device_this_device_hasnt_read_is_refused_as_gone() {
    run_two_device_test(async |devices| {
        let laptop = devices.a();
        laptop.stop_sync().await;
        let mut changes = changes_at(laptop.store(), BridgeAdminChangePlace::Members);
        query_matching(&mut changes, |changes| !changes.any && changes.changes.is_empty()).await;
        let unknown = coven::DeviceId(u64::MAX);
        laptop.membership().remove_device(unknown).await.unwrap();
        let waiting = query_matching(&mut changes, |changes| changes.any).await;
        let [BridgeAdminChange {
            change: BridgeAdminChangeKind::RemoveDevice { device, name: None },
            state: BridgeAdminChangeState::Waiting,
            ..
        }] = waiting.changes.as_slice()
        else {
            panic!("one waiting removal of an unnamed device: {waiting:?}");
        };
        assert_eq!(*device, unknown.0);

        laptop.store().start_sync().await.unwrap();
        let refused = query_matching(&mut changes, |changes| {
            changes.changes.iter().any(|change| change.state != BridgeAdminChangeState::Waiting)
        })
        .await;
        let [BridgeAdminChange {
            state: BridgeAdminChangeState::Refused { reason: BridgeOperationRejection::DeviceGone },
            ..
        }] = refused.changes.as_slice()
        else {
            panic!("one removal refused as gone: {refused:?}");
        };
    });
}

/// Robin approves Rowan's request on her laptop. The approval is listed as
/// letting Rowan in, by the name he typed when he joined, and is done once her
/// sync has bound his keys; dismissing it ends it.
#[test]
fn an_approval_is_listed_by_the_joiners_name_until_dismissed() {
    on_app_runtime(async {
        let household = Household::new().await;
        let dir = bae_util::test_files::TestFolder::new();
        let library = household.owners_library(dir.path()).await;
        let invite = household.invite("guest-key").await;
        let guest_dir = bae_util::test_files::TestFolder::new();
        let guest = installation_in(&guest_dir);
        let control = bae_app_base::JoinControl::new();
        // The waiting screen shows: the join checks every few seconds.
        control.set_screen_shown(true);
        let joining = household.join(&invite.code, &guest, &control);
        let approving = async {
            let request = household.join_request().await;
            library.membership().approve_join_request(&request).await.unwrap();
        };
        let (joined, ()) = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::join!(joining, approving)
        })
        .await
        .unwrap();
        let guest = loaded(joined.unwrap().unwrap());

        let mut changes = changes_at(library.store(), BridgeAdminChangePlace::Members);
        let done = query_matching(&mut changes, |changes| {
            changes.changes.iter().any(|change| change.state == BridgeAdminChangeState::Done)
        })
        .await;
        let [BridgeAdminChange {
            operation,
            change: BridgeAdminChangeKind::Approve { member, member_name },
            state: BridgeAdminChangeState::Done,
        }] = done.changes.as_slice()
        else {
            panic!("one approval, done: {done:?}");
        };
        assert_eq!(
            (member.as_str(), member_name.as_deref()),
            (invite.member.0.to_string().as_str(), Some("Rowan"))
        );
        library
            .membership()
            .acknowledge_admin_change(coven::OperationId(*operation))
            .await
            .unwrap();
        query_matching(&mut changes, |changes| !changes.any).await;
        guest.close().await.unwrap();
        library.manager().close().await.unwrap();
    });
}
