use super::*;

/// Coven's own work under way passes when asked again; damage and a broken
/// rule never do, and a load whose cleanup failed too is what failed first.
#[test]
fn coven_failures_keep_what_the_database_met() {
    assert_eq!(coven::DbError::ClaimPending.database_failure(), DatabaseFailure::Busy);
    assert_eq!(coven::DbError::DamagedDatabase.database_failure(), DatabaseFailure::Damaged);
    assert_eq!(coven::DbError::StatementFailed.database_failure(), DatabaseFailure::Refused);
    let cleaned = coven::DbError::StagingCleanup {
        operation: Box::new(coven::DbError::MemberKeysChanging),
        cleanup: Box::new(coven::DbError::StatementFailed),
    };
    assert_eq!(cleaned.database_failure(), DatabaseFailure::Busy);
    let store = coven::CovenError::Database(coven::DbError::DamagedDatabase);
    assert_eq!(store.database_failure(), DatabaseFailure::Damaged);
}

/// A write before the device is registered is refused, a sum that passes
/// u64 and a migration reading across audiences break a rule, and a synced row
/// with no merge record is damage.
#[test]
fn the_refusals_coven_added_are_classed() {
    assert_eq!(coven::DbError::NotRegistered.database_failure(), DatabaseFailure::Refused);
    let sum = coven::DbError::TotalTooLarge { field: "sizes", total: u64::MAX, addend: 1 };
    assert_eq!(sum.database_failure(), DatabaseFailure::Refused);
    let unrecorded = coven::DbError::UnrecordedRow { table: "albums".into() };
    assert_eq!(unrecorded.database_failure(), DatabaseFailure::Damaged);
}

/// A fill's SQL and a migration's converter fail as what they met does, a
/// verdict that changed under a migration is read again, and a table that bae
/// doesn't declare is refused.
#[test]
fn a_load_and_a_migration_fail_as_what_they_met_does() {
    let fill =
        |source| coven::DbError::FillFailed { fill: "totals".into(), source: Box::new(source) };
    assert_eq!(fill(coven::DbError::ClaimPending).database_failure(), DatabaseFailure::Busy);
    assert_eq!(fill(coven::DbError::DamagedDatabase).database_failure(), DatabaseFailure::Damaged);
    assert_eq!(fill(coven::DbError::StatementFailed).database_failure(), DatabaseFailure::Refused);
    let converted = coven::DbError::ConversionFailed {
        version: 2,
        source: Box::new(coven::DbError::DamagedDatabase),
    };
    assert_eq!(converted.database_failure(), DatabaseFailure::Damaged);
    let changed = coven::DbError::VerdictsChanged { audiences: vec![coven::Audience::Store] };
    assert_eq!(changed.database_failure(), DatabaseFailure::Busy);
    let undeclared = coven::DbError::UndeclaredTable { table: "drafts".into() };
    assert_eq!(undeclared.database_failure(), DatabaseFailure::Refused);
}

/// A binary with no build id for coven to read opens no store, which no
/// retry changes.
#[test]
fn a_binary_without_a_build_id_is_refused() {
    let missing = coven::CovenError::BuildIdentity(coven::BuildIdentityError::NoIdentifier);
    assert_eq!(missing.database_failure(), DatabaseFailure::Refused);
}

/// A handle that takes no calls until reopened refuses, unless damage is
/// what stopped it.
#[test]
fn a_stopped_handle_refuses_unless_damage_stopped_it() {
    let busy = coven::DbError::StatePersistence(std::sync::Arc::new(coven::DbError::ClaimPending));
    assert_eq!(busy.database_failure(), DatabaseFailure::Refused);
    let damaged =
        coven::DbError::CheckpointFailed(std::sync::Arc::new(coven::DbError::DamagedDatabase));
    assert_eq!(damaged.database_failure(), DatabaseFailure::Damaged);
}

/// SQLite's error with `code` as coven keeps it for a restore, a join or a
/// library's creation.
fn sqlite_inside_coven(code: std::ffi::c_int) -> coven::CovenError {
    let sqlite = rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None);
    coven::CovenError::Database(coven::DbError::Sqlite(sqlite))
}

#[test]
fn sqlite_busy_inside_coven_is_busy() {
    let store = sqlite_inside_coven(rusqlite::ffi::SQLITE_BUSY);
    assert_eq!(store.database_failure(), DatabaseFailure::Busy);
}

#[test]
fn sqlite_locked_inside_coven_is_busy() {
    let store = sqlite_inside_coven(rusqlite::ffi::SQLITE_LOCKED);
    assert_eq!(store.database_failure(), DatabaseFailure::Busy);
}
