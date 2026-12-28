//! The sections of a person's page.

use crate::{BridgeCataloguedSection, BridgePersonSectionKind};

/// The section `kind` as the reads of its list with the catalogs' items name it, none for
/// Members and Member of, which list the library's people alone.
pub fn catalogued_section(kind: &BridgePersonSectionKind) -> Option<BridgeCataloguedSection> {
    match kind {
        BridgePersonSectionKind::Albums => Some(BridgeCataloguedSection::Albums),
        BridgePersonSectionKind::Works => Some(BridgeCataloguedSection::Works),
        BridgePersonSectionKind::Role { role, .. } => {
            Some(BridgeCataloguedSection::Role { role: role.clone() })
        }
        BridgePersonSectionKind::Members | BridgePersonSectionKind::MemberOf => None,
    }
}
