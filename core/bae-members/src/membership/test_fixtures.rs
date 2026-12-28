//! The rows a test of what lists the admin changes plants.

use super::admin_operations::InsertAdminOperationParams;
use bae_store::test_fixtures::bare_statements;
use bae_store::{DbError, Store};

/// Plant the row of the admin change coven journaled as `operation` in a bare
/// library: what it changes, as the write that journals a change records it.
pub fn plant_admin_operation(
    connection: &rusqlite::Connection,
    operation: coven::OperationId,
    member: Option<coven::MemberId>,
) -> rusqlite::Result<()> {
    let row = InsertAdminOperationParams {
        operation: operation.0,
        member,
        device: None,
        role: None,
        name: None,
    };
    bare_statements::run(connection, &row)?;
    Ok(())
}

// The admin changes that this device asked for, in that order.
coven::read!(
    AdminOperationIds,
    r#"SELECT change.operation FROM admin_operations AS change ORDER BY change.operation"#
);

/// The operations of the admin changes that the device of `store` asked for and
/// the person has not dismissed, in the order it asked for them.
pub async fn admin_operations(store: &Store) -> Result<Vec<coven::OperationId>, DbError> {
    let rows = store.read_rows(AdminOperationIdsParams {}).await?;
    Ok(rows.into_iter().map(|row| coven::OperationId(row.operation)).collect())
}
