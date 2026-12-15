//! The SQL view that sorts each stored credit role into a section of Details:
//! performers are Musicians, arrangers, producers, engineers, mixers and
//! mastering are Production, and every other role, writing roles and the
//! catalog's own words included, is Other.

use crate::records::test_capabilities::EveryCreditRoleSectionParams;
use bae_store::test_fixtures::bare_statements::rows;
use bae_types::credit_role::part::{Instrument, Part, Voice};
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn every_credit_a_library_stores_sorts_into_the_section_its_role_belongs_to() {
    let conn = rusqlite::Connection::open_in_memory().expect("an in-memory database opens");
    crate::test_fixtures::TEST_SCHEMA.open_bare_library(&conn);
    let sections: BTreeMap<String, String> = rows(&conn, &EveryCreditRoleSectionParams {})
        .unwrap()
        .into_iter()
        .map(|row| (row.role, row.section))
        .collect();

    let production = [
        CreditRoleKind::Arranger,
        CreditRoleKind::Producer,
        CreditRoleKind::Engineer,
        CreditRoleKind::Mixer,
        CreditRoleKind::Mastering,
    ];
    let mut credits: Vec<(CreditedAs, &str)> = CreditRoleKind::ALL
        .iter()
        .map(|kind| {
            let section = if production.contains(kind) { "production" } else { "other" };
            (CreditedAs::of(*kind), section)
        })
        .collect();
    for role in [
        CreditRole::Performer(None),
        CreditRole::Performer(Some(Part::Words("kazoo".to_string()))),
        CreditRole::Performer(Some(Part::Instrument(Instrument::all().next().unwrap()))),
        CreditRole::Performer(Some(Part::Voice(Voice::general()))),
    ] {
        credits.push((CreditedAs { role, qualifiers: Vec::new() }, "musicians"));
    }
    credits.push((
        CreditedAs { role: CreditRole::Stated("liner notes".to_string()), qualifiers: Vec::new() },
        "other",
    ));

    let mut stored_keys = BTreeSet::new();
    for (credit, section) in &credits {
        let stored = credit.columns().role;
        stored_keys.insert(stored);
        assert_eq!(sections.get(stored).map(String::as_str), Some(*section), "{credit:?}");
    }
    assert_eq!(sections.len(), stored_keys.len(), "the view names no role a credit never stores");
}
