//! The rows a test of what lists the admin changes plants.

use super::admin_operations::InsertAdminOperationParams;
use bae_store::test_fixtures::bare_statements;

/// Plant the row of the admin change coven journaled as `operation` in a bare
/// library: what it changes, as the write that journals a change records it.
pub fn plant_admin_operation(
    connection: &rusqlite::Connection,
    operation: coven::OperationId,
    member: Option<coven::MemberId>,
    name: Option<&str>,
) -> rusqlite::Result<()> {
    let row = InsertAdminOperationParams {
        operation: operation.0,
        member,
        device: None,
        role: None,
        name,
    };
    bare_statements::run(connection, &row)?;
    Ok(())
}
