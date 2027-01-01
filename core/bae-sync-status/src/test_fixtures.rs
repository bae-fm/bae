//! Test stores on a schema, for the tests of this crate and every crate that
//! builds on it.

/// The schema this crate's tests open their stores on: records' and release
/// storage's parts, people's and membership's, and the sync status's.
pub static TEST_SCHEMA: &bae_store::Schema = {
    static SCHEMA: bae_store::Schema = bae_store::Schema::new(&[
        bae_store::SCHEMA_PARTS,
        bae_records::SCHEMA_PARTS,
        bae_members::SCHEMA_PARTS,
        crate::SCHEMA_PARTS,
    ]);
    &SCHEMA
};

/// The sync status over `store`.
pub fn test_sync_status(store: &bae_store::Store) -> crate::SyncStatus {
    crate::SyncStatus::new(store.clone())
}

/// The location of a library that a computer called Ana's Mac keeps.
pub fn kept_location() -> coven::StorageConfig {
    // A public key that RFC 8032 publishes for tests.
    let key = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    coven::StorageConfig::OwnComputer {
        key: key.to_owned().try_into().expect("a published public key"),
        addresses: Some(coven::AddressList::for_test(1, None, &["192.168.1.20:4610"])),
    }
}

/// Plant damage for a test: the `coven_operations` view, which lists the
/// storage setups, is gone from the library stored under `directory`, as a damaged
/// file would lack it, so every read and write of the list fails.
pub fn lose_operations_view_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "coven_operations",
        "DROP VIEW coven_operations;",
    );
}

coven::read!(
    RelayNow,
    r#"
    SELECT standing.* FROM @crate::sync_status::relay::RelayStanding AS standing
"#
);

/// Follow what the device of `store` shows of the relay.
pub fn subscribe_relay(
    store: &bae_store::Store,
) -> coven::LiveQuery<Option<crate::Relay>, bae_store::DbError> {
    store
        .subscribe(RelayNowParams {})
        .process(|rows| bae_store::exactly_one::<RelayNowParams, _>(rows)?.standing.shown())
}

coven::read!(
    KeptFullDisk { detail: String },
    r#"
    SELECT kept.full_disk_detail AS detail
    FROM @crate::full_disk::FullDiskCauses AS kept
"#
);

/// Follow the causes the `full_disk` row of `store` keeps, none while there is
/// no row.
pub fn subscribe_full_disk(
    store: &bae_store::Store,
) -> coven::LiveQuery<Option<String>, bae_store::DbError> {
    store.subscribe(KeptFullDiskParams {}).process(|rows| {
        Ok(bae_store::at_most_one::<KeptFullDiskParams, _>(rows)?.map(|row| row.detail))
    })
}
