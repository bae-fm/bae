use super::*;

/// This crate's own schema parts, whose view the read composes.
static LIBRARY: crate::Schema = crate::Schema::new(&[crate::SCHEMA_PARTS]);

/// A bare library whose storage is connected, so that the sync state follows
/// its last pass and pending records.
fn connected_library() -> rusqlite::Connection {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    LIBRARY.open_bare_library(&connection);
    coven::record_connected_storage(
        &connection,
        coven::StorageConfig::S3 {
            bucket: "library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        },
    )
    .unwrap();
    connection
}

/// The way to storage the statement gives `connection`.
fn way_of(connection: &rusqlite::Connection) -> WayToStorage {
    crate::test_fixtures::bare_statements::row(connection, &CurrentWayToStorageParams {})
        .unwrap()
        .into()
}

fn record_offline_pass(connection: &rusqlite::Connection) {
    coven::record_last_pass(
        connection,
        &coven::LastPass::Offline {
            failure: coven::StorageFailure::Network,
            error: "no route".into(),
        },
    )
    .unwrap();
}

#[test]
fn a_pass_that_got_no_answer_reads_as_offline_until_one_reaches_storage() {
    let connection = connected_library();
    assert!(!way_of(&connection).offline);

    record_offline_pass(&connection);
    assert!(way_of(&connection).offline);

    coven::record_last_pass(&connection, &coven::LastPass::Synced).unwrap();
    assert!(!way_of(&connection).offline);
}

/// A record of the member's keys another installation replaced outranks
/// offline in coven's sync state, and the last pass still got no answer.
#[test]
fn a_state_that_outranks_offline_leaves_the_way_offline() {
    let connection = connected_library();
    record_offline_pass(&connection);

    let record = coven::PendingRecord::new(
        coven::PendingSubject::Slot(coven::Slot::new(3).unwrap()),
        coven::PendingReason::MemberKeysReplaced {
            member: coven::MemberId(uuid::Uuid::from_bytes([5; 16])),
            by: None,
        },
    );
    coven::record_pending(&connection, &record).unwrap();

    assert!(way_of(&connection).offline);
}
