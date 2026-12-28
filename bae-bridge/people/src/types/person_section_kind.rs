use bae_bridge_shared::BridgeCreditRole;
use bae_types::credit_role::CreditedAs;

/// A role as a person page's section request names it: the stored role and
/// its words, which the app hands back unchanged to open the section.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonRoleKey {
    pub role: String,
    pub role_words: Option<String>,
}

/// Which section of a person's page a listed or merged section is.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgePersonSectionKind {
    /// The albums the person made.
    Albums,
    /// The works the person wrote, each with its parts beneath.
    Works,
    /// The people who are members of the band.
    Members,
    /// The bands the person is a member of.
    MemberOf,
    /// The albums the person holds a role on, headed by the role.
    Role { heading: BridgeCreditRole, role: BridgePersonRoleKey },
}

impl BridgePersonSectionKind {
    pub fn from_core(kind: bae_views::person_page::PersonSectionKind) -> Self {
        match kind {
            bae_views::person_page::PersonSectionKind::Albums => Self::Albums,
            bae_views::person_page::PersonSectionKind::Works => Self::Works,
            bae_views::person_page::PersonSectionKind::Members => Self::Members,
            bae_views::person_page::PersonSectionKind::MemberOf => Self::MemberOf,
            bae_views::person_page::PersonSectionKind::Role(role) => {
                let credited = CreditedAs { role, qualifiers: Vec::new() };
                let columns = credited.columns();
                Self::Role {
                    role: BridgePersonRoleKey {
                        role: columns.role.to_string(),
                        role_words: columns.role_words,
                    },
                    heading: BridgeCreditRole::from_core(credited),
                }
            }
        }
    }
}

/// A section of a person's page that lists the library's people alone, as a
/// screen names it to read the section's rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeMembershipSection {
    /// *Members*: the members of the band the page is of.
    Members,
    /// *Member of*: the bands the person the page is of is a member of.
    MemberOf,
}

impl BridgeMembershipSection {
    /// Whether the page's person is the band, and the section lists members.
    pub(crate) fn as_band(self) -> bool {
        self == Self::Members
    }
}
