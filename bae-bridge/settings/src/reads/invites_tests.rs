use super::*;
use bae_store::test_fixtures::bare_statements;
use coven::{RecordedInviteStage as Stage, RecordedJoiner as Joiner};

/// Open an in-memory library, where coven makes the views the invite reads
/// read beside the library's own tables.
fn library() -> rusqlite::Connection {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    bae_app_base::SCHEMA.open_bare_library(&conn);
    conn
}

/// A [`library`] whose storage is connected and whose last pass found this
/// device offline.
fn offline_library() -> rusqlite::Connection {
    let conn = library();
    coven::record_connected_storage(
        &conn,
        coven::StorageConfig::S3 {
            bucket: "library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        },
    )
    .unwrap();
    let offline = coven::LastPass::Offline {
        failure: coven::StorageFailure::Network,
        error: "no route".into(),
    };
    coven::record_last_pass(&conn, &offline).unwrap();
    conn
}

/// The id of the invite a test builds from `n`.
fn invite_id(n: u8) -> coven::InviteId {
    coven::InviteId(uuid::Uuid::from_bytes([n; 16]))
}

/// Journal the invite built from `n` at `stage`, as coven journals an invite
/// and its later steps, and return its operation.
fn invite(conn: &rusqlite::Connection, n: u8, stage: Stage) -> coven::OperationId {
    let invite = coven::RecordedInvite {
        id: invite_id(n),
        member: coven::MemberId(uuid::Uuid::from_bytes([n + 100; 16])),
        stage,
    };
    coven::record_invite(conn, invite).unwrap()
}

/// Save the pending record coven saves when it holds the invite `operation`
/// for `reason`.
fn record(
    conn: &rusqlite::Connection,
    operation: coven::OperationId,
    reason: coven::PendingReason,
) {
    let subject =
        coven::PendingSubject::Operation { id: operation, kind: coven::OperationKind::Invite };
    coven::record_pending(conn, &coven::PendingRecord::new(subject, reason)).unwrap();
}

/// The reason coven holds a waiting invite while the join request at its
/// path hasn't arrived.
fn request_missing(n: u8) -> coven::PendingReason {
    coven::PendingReason::Missing {
        path: coven::ObjectPath::join_request(
            coven::StoreId(uuid::Uuid::from_bytes([200; 16])),
            coven::DeviceId(1),
            invite_id(n),
        ),
    }
}

/// The stage of an invite whose request from Dan, a new person, waits for
/// Ana's decision.
fn dan_waiting() -> Stage {
    Stage::Waiting { joiner: Some(Joiner::NewPerson("Dan".into())) }
}

/// Journal a rename of the store, a change that is not an invite.
fn rename(conn: &rusqlite::Connection) -> coven::OperationId {
    coven::record_change(conn, coven::StoreChange::RenameStore { name: "Household".into() })
        .unwrap()
}

/// End the invite `operation` as the provider's refusal to share with Dan
/// ends it.
fn refuse(conn: &rusqlite::Connection, operation: coven::OperationId) {
    coven::refuse_invite(conn, operation, "dan@example.com", coven::SharingRefusal::TooManyMembers)
        .unwrap();
}

/// The entries People lists.
fn listed(conn: &rusqlite::Connection) -> Vec<BridgeInviteEntry> {
    bare_statements::rows(conn, &ListedInvitesParams {})
        .unwrap()
        .into_iter()
        .map(|row| invite_entry(row).unwrap())
        .collect()
}

/// The open invite of `entry`.
fn open(entry: &BridgeInviteEntry) -> &BridgeInvite {
    match entry {
        BridgeInviteEntry::Open { invite } => invite,
        BridgeInviteEntry::Refused { refused } => panic!("an open invite, not {refused:?}"),
    }
}

/// The invite sheet's read of the invite built from `n`.
fn read_by_id(conn: &rusqlite::Connection, n: u8) -> BridgeInvite {
    let params = InviteOfIdParams { invite: invite_id(n).0.to_string() };
    let row = bare_statements::row(conn, &params).unwrap();
    row.open.into_invite().unwrap()
}

/// While this device is offline, a granting invite waits for its storage, in
/// People's row and on its sheet.
#[test]
fn a_granting_invite_waits_for_storage_while_offline() {
    let conn = offline_library();
    invite(&conn, 1, Stage::Granting);
    assert_eq!(open(&listed(&conn)[0]).shown, BridgeInviteShown::WaitingForStorage);
    assert_eq!(read_by_id(&conn, 1).shown, BridgeInviteShown::WaitingForStorage);
}

/// A hold says why a granting invite can't be granted, which being online
/// alone would not change.
#[test]
fn a_held_granting_invite_does_not_wait_for_storage() {
    let conn = offline_library();
    let held = invite(&conn, 1, Stage::Granting);
    record(&conn, held, coven::PendingReason::NoStorage);
    let listed = listed(&conn);
    assert_eq!(open(&listed[0]).shown, BridgeInviteShown::Granting);
    assert!(open(&listed[0]).held.is_some());
}

/// An invite sync has granted shows its code whether or not this device is
/// offline.
#[test]
fn a_granted_invite_shows_its_code_while_offline() {
    let conn = offline_library();
    invite(&conn, 1, Stage::Waiting { joiner: None });
    assert!(matches!(open(&listed(&conn)[0]).shown, BridgeInviteShown::Code { .. }));
}

/// Coven holds Dan's invite while it can't grant his access: the invite
/// whose operation the record names shows why, and the invite beside it
/// shows nothing.
#[test]
fn an_invite_shows_the_record_its_operation_holds() {
    let conn = library();
    invite(&conn, 6, Stage::Granting);
    let held = invite(&conn, 7, Stage::Granting);
    record(&conn, held, coven::PendingReason::NoStorage);
    let listed = listed(&conn);
    assert_eq!(open(&listed[0]).held, None);
    assert!(open(&listed[1]).held.is_some());
}

/// Once Dan's invite shows its code, coven's pass looks for his request and
/// holds a record naming the request it hasn't found: that is the invite
/// waiting for him, not a hold to show. A record of a failure to read the
/// request is a hold the invite shows, whatever stage the invite is at.
#[test]
fn a_waiting_invite_shows_no_record_for_the_request_it_waits_on() {
    let conn = library();
    let waiting = invite(&conn, 7, Stage::Waiting { joiner: None });
    record(&conn, waiting, request_missing(7));
    let held = invite(&conn, 8, Stage::Waiting { joiner: None });
    record(&conn, held, coven::PendingReason::NoStorage);
    let listed = listed(&conn);
    assert_eq!(open(&listed[0]).held, None);
    assert!(open(&listed[1]).held.is_some());
}

/// A pause is the wait of an invite whose request awaits Ana's decision, not
/// of one still being granted, which shows it.
#[test]
fn a_pause_before_the_code_shows_is_a_hold() {
    let conn = library();
    let deciding = invite(&conn, 8, dan_waiting());
    record(&conn, deciding, coven::PendingReason::Paused);
    let granting = invite(&conn, 9, Stage::Granting);
    record(&conn, granting, coven::PendingReason::Paused);
    let listed = listed(&conn);
    assert_eq!(open(&listed[0]).held, None);
    assert!(open(&listed[1]).held.is_some());
}

/// A request shows the name a new person typed; an invite with no request
/// shows none. A recovering member's request carries no name, so it is the
/// name of the member's profile, and a request with no name at all fails the
/// read.
#[test]
fn a_request_shows_the_name_a_new_person_typed() {
    let conn = library();
    invite(&conn, 1, Stage::Waiting { joiner: None });
    invite(&conn, 2, dan_waiting());
    let rows = bare_statements::rows(&conn, &ListedInvitesParams {}).unwrap();
    let requesters: Vec<Option<String>> =
        rows.into_iter().map(|row| row.open.expect("open invites").requester).collect();
    assert_eq!(requesters, [None, Some("Dan".to_string())]);
    let binding = rename(&conn);
    invite(&conn, 3, Stage::Approving { joiner: Joiner::Recovering, binding });
    let recovering = bare_statements::rows(&conn, &ListedInvitesParams {}).unwrap();
    let recovering = recovering.into_iter().next_back().unwrap();
    assert!(invite_entry(recovering).is_err());
}

/// An S3 invite names its key, so the QR screen can tell the person which
/// key to delete if nobody uses the invite; an account's names its address.
#[test]
fn an_invite_is_named_by_its_key_id_or_its_address() {
    assert_eq!(
        invite_label(&coven::MemberAccess::S3AccessKey { access_key_id: "dan-key".into() }),
        Some("dan-key".to_string())
    );
    assert_eq!(
        invite_label(&coven::MemberAccess::ProviderAccount("dan@example.com".into())),
        Some("dan@example.com".to_string())
    );
}

/// An invite says which role it gives, when the person made it and when it ends
/// by itself: the boards' words for one that names nobody.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invite_of_a_kept_library_says_its_role_and_when_it_ends() {
    use bae_app_base::test_libraries::kept_computer::KeepingComputer;

    let computer = KeepingComputer::new().await;
    computer.invite(coven::MemberRole::Admin).await;
    let mut listed = subscribe_invites(computer.device.library.store());
    let listed =
        bae_app_base::followed::query_matching(&mut listed, |listed| !listed.is_empty()).await;
    let invite = open(&listed[0]);
    assert_eq!((&invite.label, invite.role), (&None, Some(BridgeMemberRole::Admin)));
    let lasts = invite.ends_at.duration_since(invite.made_at).unwrap();
    assert_eq!(lasts, std::time::Duration::from_secs(7 * 24 * 60 * 60));
    computer.close().await;
}

/// Open invites and the ones a sharing refusal ended are one list, in the
/// order coven started their operations, which leaves out operations of any
/// other kind or with any other outcome. A refused invite lists its
/// operation, the address and the refusal.
#[test]
fn open_and_refused_invites_are_listed_in_the_order_they_were_made() {
    let conn = library();
    let first = invite(&conn, 2, Stage::Granting);
    refuse(&conn, first);
    let other_kind = rename(&conn);
    coven::finish_operation(&conn, other_kind, coven::ChangeOutcome::Satisfied).unwrap();
    invite(&conn, 5, Stage::Granting);
    let last = invite(&conn, 6, Stage::Granting);
    refuse(&conn, last);
    let listed = listed(&conn);
    let BridgeInviteEntry::Refused { refused } = &listed[0] else {
        panic!("the first invite was refused: {listed:?}");
    };
    assert_eq!(
        *refused,
        BridgeRefusedInvite {
            operation: first.0,
            address: "dan@example.com".into(),
            address_initials: "D".into(),
            refusal: BridgeSharingRefusal::TooManyMembers,
            reason_key: BridgeSharingRefusal::TooManyMembers.loc_key().to_string(),
        }
    );
    assert_eq!(open(&listed[1]).id, invite_id(5).0.to_string());
    assert!(matches!(&listed[2], BridgeInviteEntry::Refused { refused }
        if refused.operation == last.0));
    assert_eq!(listed.len(), 3);
}

/// The operation of the invite `FirstWaitingRequest` returns, leaving out the
/// invites built from the numbers in `closed`.
fn waiting_request(conn: &rusqlite::Connection, closed: &[u8]) -> Option<i64> {
    let closed: Vec<String> = closed.iter().map(|&n| invite_id(n).0.to_string()).collect();
    let closed = serde_json::Value::from(closed).to_string();
    bare_statements::rows(conn, &FirstWaitingRequestParams { closed })
        .unwrap()
        .pop()
        .map(|row| row.open.operation)
}

/// The join request dialog shows the first invite whose request waits for
/// Ana's decision. An invite with no request, or one being approved, is no
/// request to decide, and the query skips a request Ana closed and returns
/// the next waiting request.
#[test]
fn the_waiting_request_is_the_first_one_the_person_did_not_close() {
    let conn = library();
    invite(&conn, 1, Stage::Waiting { joiner: None });
    let binding = rename(&conn);
    invite(&conn, 2, Stage::Approving { joiner: Joiner::NewPerson("Dan".into()), binding });
    let third = invite(&conn, 3, dan_waiting());
    let fourth = invite(&conn, 4, dan_waiting());
    assert_eq!(waiting_request(&conn, &[]), Some(third.0));
    assert_eq!(waiting_request(&conn, &[3]), Some(fourth.0));
    assert_eq!(waiting_request(&conn, &[3, 4]), None);
}

/// The invite sheet reads its invite by id, and reads none once the invite
/// has ended and left coven's open invites.
#[test]
fn an_invite_is_read_by_its_id_while_it_is_open() {
    let conn = library();
    invite(&conn, 1, Stage::Waiting { joiner: None });
    let dan = invite(&conn, 2, dan_waiting());
    let by_id = |n: u8| -> Option<i64> {
        bare_statements::rows(&conn, &InviteOfIdParams { invite: invite_id(n).0.to_string() })
            .unwrap()
            .pop()
            .map(|row| row.open.operation)
    };
    assert_eq!(by_id(2), Some(dan.0));
    refuse(&conn, dan);
    assert_eq!(by_id(2), None);
}

/// An invite made while this device is offline with unsent changes waits for
/// its storage, and shows its code once a pass reaches storage and grants it.
#[test]
fn an_invite_made_offline_waits_for_storage_until_online() {
    bae_app_base::test_libraries::run_library_test(async |library| {
        let first = library.first();
        let mut invites = subscribe_invites(first.store());
        bae_app_base::followed::query_matching(&mut invites, Vec::is_empty).await;
        first.storage().set_online(false);
        first.profiles().rename_profile("Ana Ruiz").await.unwrap();
        first
            .store()
            .invite_member(
                coven::MemberRole::Member,
                coven::InviteAccess::S3AccessKey {
                    access_key_id: "dan-key".into(),
                    secret_access_key: coven::SecretText::new("dan-secret".into()),
                },
                coven::InviteLifetime::SevenDays,
                "Ana".into(),
            )
            .await
            .unwrap();
        bae_app_base::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|entry| open(entry).shown == BridgeInviteShown::WaitingForStorage)
        })
        .await;
        let status = first.manager().sync_status().await.unwrap();
        assert!(matches!(status.coven.state, coven::SyncState::OfflineWithUnsentChanges(_)));
        first.storage().set_online(true);
        drop(first.manager().retry_now().await.unwrap());
        bae_app_base::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|entry| matches!(open(entry).shown, BridgeInviteShown::Code { .. }))
        })
        .await;
    });
}

/// An invite this device makes is listed from the write that makes it,
/// granting its access, then with its code once a pass has granted it, until
/// it is cancelled, read from coven's open invites as they change.
///
/// Sync is stopped while the invite is made, so that no pass grants it before
/// the list is read. A live query runs when its reader asks and gives no result
/// equal to the last one, so a list first read after the grant shows the code
/// at once and gives nothing more.
#[test]
fn an_invite_is_listed_until_it_is_cancelled() {
    bae_app_base::test_libraries::run_library_test(async |library| {
        let first = library.first();
        let mut invites = subscribe_invites(first.store());
        bae_app_base::followed::query_matching(&mut invites, Vec::is_empty).await;
        first.stop_sync().await;
        let invite = first
            .store()
            .invite_member(
                coven::MemberRole::Member,
                coven::InviteAccess::S3AccessKey {
                    access_key_id: "dan-key".into(),
                    secret_access_key: coven::SecretText::new("dan-secret".into()),
                },
                coven::InviteLifetime::SevenDays,
                "Ana".into(),
            )
            .await
            .unwrap();
        let listed =
            bae_app_base::followed::query_matching(&mut invites, |invites| !invites.is_empty())
                .await;
        assert_eq!(open(&listed[0]).id, invite.0.to_string());
        assert_eq!(open(&listed[0]).shown, BridgeInviteShown::Granting);
        first.store().start_sync().await.unwrap();
        let granted = bae_app_base::followed::query_matching(&mut invites, |invites| {
            invites.iter().any(|entry| matches!(open(entry).shown, BridgeInviteShown::Code { .. }))
        })
        .await;
        assert!(granted.iter().all(|entry| open(entry).held.is_none()));
        first.membership().cancel_invite(&invite).await.unwrap();
        bae_app_base::followed::query_matching(&mut invites, Vec::is_empty).await;
    });
}
