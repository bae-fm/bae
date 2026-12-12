//! A person's page: its header, the sections it has with their counts, and
//! the names of the section whose rows a screen reads.

use bae_types::credit_role::CreditedAs;

/// A record a person links in a catalog.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLinkedRecord {
    pub catalog: crate::types::BridgeLookupCatalog,
    pub record_id: String,
    /// The address of the record's catalog page.
    pub url: String,
}

/// A role as a person page's section request names it: the stored role and
/// its words, which the app hands back unchanged to open the section.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonRoleKey {
    pub role: String,
    pub role_words: Option<String>,
}

/// Which section of a person's page, as a screen names it to read the
/// section's rows: the section as `BridgePersonSection` gave it.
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
    Role { heading: crate::types::BridgeCreditRole, role: BridgePersonRoleKey },
}

impl BridgePersonSectionKind {
    pub(crate) fn from_core(kind: bae_views::person_page::PersonSectionKind) -> Self {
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
                    heading: crate::types::BridgeCreditRole::from_core(credited),
                }
            }
        }
    }

    /// The section named, refused when a role key names no role.
    pub(crate) fn into_core(
        self,
    ) -> Result<bae_views::person_page::PersonSectionKind, crate::types::BridgeError> {
        Ok(match self {
            Self::Albums => bae_views::person_page::PersonSectionKind::Albums,
            Self::Works => bae_views::person_page::PersonSectionKind::Works,
            Self::Members => bae_views::person_page::PersonSectionKind::Members,
            Self::MemberOf => bae_views::person_page::PersonSectionKind::MemberOf,
            Self::Role { role, heading: _ } => bae_views::person_page::PersonSectionKind::Role(
                CreditedAs::from_columns(&role.role, role.role_words, "[]")
                    .map_err(crate::types::BridgeError::config)?
                    .role,
            ),
        })
    }
}

/// The sections a person's page has, in the page's order.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonSections {
    pub sections: Vec<crate::types::BridgePersonSection>,
}

/// One row of a person's *Works* section: a work, or a part listed beneath
/// the work it is part of.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonWork {
    /// What a screen tells the row apart by.
    pub id: i64,
    pub work: crate::types::BridgeWorkSummary,
    /// Whether the row is a part, which the section draws beneath its work.
    pub part: bool,
    /// The work whose page the row opens: the work itself, and for a part the
    /// work it is listed beneath.
    pub page_work_id: String,
}

impl BridgePersonWork {
    pub(crate) fn from_core(row: bae_views::person_page::PersonWork) -> Self {
        Self {
            id: row.id,
            work: crate::types::BridgeWorkSummary::from_core(row.work),
            part: row.part,
            page_work_id: row.page_work_id,
        }
    }
}

/// One row of a *Members* or *Member of* section: a person, or a band, with
/// what the member plays there.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonMember {
    pub person_id: String,
    pub name: String,
    /// The main picture; none when the person has none, which the row draws
    /// as an empty picture.
    pub picture: Option<crate::types::BridgeImageRef>,
    /// What the member plays in the band, none when no catalog says.
    pub instruments: Vec<String>,
}

impl BridgePersonMember {
    pub(crate) fn from_core(member: bae_views::person_members::PersonMember) -> Self {
        Self {
            person_id: member.artist.id,
            name: member.artist.name,
            picture: member.picture,
            instruments: member.instruments,
        }
    }
}
