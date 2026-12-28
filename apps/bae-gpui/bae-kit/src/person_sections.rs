//! The sections of a person's page.

use crate::{BridgeCataloguedSection, BridgeMembershipSection, BridgePersonSectionKind};

/// Which read lists the rows of a section of a person's page.
#[derive(Debug, Clone)]
pub enum PersonSectionSource {
    /// The one of a list the catalogs add to.
    Catalogued(BridgeCataloguedSection),
    /// The one of the library's people alone.
    Membership(BridgeMembershipSection),
}

/// The read that lists the rows of the section `kind`.
pub fn person_section_source(kind: &BridgePersonSectionKind) -> PersonSectionSource {
    use PersonSectionSource::{Catalogued, Membership};
    match kind {
        BridgePersonSectionKind::Albums => Catalogued(BridgeCataloguedSection::Albums),
        BridgePersonSectionKind::Works => Catalogued(BridgeCataloguedSection::Works),
        BridgePersonSectionKind::Role { role, .. } => {
            Catalogued(BridgeCataloguedSection::Role { role: role.clone() })
        }
        BridgePersonSectionKind::Members => Membership(BridgeMembershipSection::Members),
        BridgePersonSectionKind::MemberOf => Membership(BridgeMembershipSection::MemberOf),
    }
}
