//! The SQL view that sorts stored role keys into Details' sections and
//! `CreditSection` in Rust sort every stored role the same way.

use crate::records::test_capabilities::EveryCreditRoleSectionParams;
use bae_store::test_fixtures::bare_statements::rows;
use bae_types::credit_role::CreditSection;
use std::collections::BTreeSet;

#[test]
fn sql_and_rust_sort_each_stored_role_into_the_same_section() {
    let conn = rusqlite::Connection::open_in_memory().expect("an in-memory database opens");
    crate::test_fixtures::TEST_SCHEMA.open_bare_library(&conn);
    let stored: BTreeSet<(String, String)> = rows(&conn, &EveryCreditRoleSectionParams {})
        .unwrap()
        .into_iter()
        .map(|row| (row.role, row.section))
        .collect();
    let expected: BTreeSet<(String, String)> = CreditSection::ALL
        .into_iter()
        .flat_map(|section| {
            section
                .stored_role_keys()
                .into_iter()
                .map(move |role| (role.to_string(), section.key().to_string()))
        })
        .collect();
    assert_eq!(stored, expected);
}
