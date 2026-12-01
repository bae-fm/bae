//! A person's page: its header, the sections it has with their counts, and
//! the names of the section whose rows a screen reads.

use bae_types::credit_role::CreditedAs;

/// What a person's page shows above its sections.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonHead {
    /// The artist the page shows: the one the asked artist merged into, if any.
    pub artist_id: String,
    pub name: String,
    /// The main picture; none when the person has none.
    pub picture: Option<crate::types::BridgeImageRef>,
    /// The other names the person's credits print, in name order.
    pub other_names: Vec<crate::types::BridgeArtistCreditName>,
}

impl BridgePersonHead {
    pub(crate) fn from_core(head: bae_views::person_page::PersonHead) -> Self {
        let bae_views::person_page::PersonHead { artist, picture, other_names } = head;
        Self {
            artist_id: artist.id,
            name: artist.name,
            picture: picture.map(crate::types::BridgeImageRef::from_core),
            other_names: other_names
                .into_iter()
                .map(crate::types::BridgeArtistCreditName::from_core)
                .collect(),
        }
    }
}

/// A role as a person page's section request names it: the stored role and
/// its words, which the app hands back unchanged to open the section.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonRoleKey {
    pub role: String,
    pub role_words: Option<String>,
}

/// Which section of a person's page a screen opens the rows of.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePersonSectionRequest {
    /// The albums the person made.
    Albums,
    /// The works the person wrote, each with its parts beneath.
    Works,
    /// The albums the person holds a role on.
    Role { role: BridgePersonRoleKey },
}

impl BridgePersonSectionRequest {
    pub(crate) fn from_core(kind: bae_views::person_page::PersonSectionKind) -> Self {
        match kind {
            bae_views::person_page::PersonSectionKind::Albums => Self::Albums,
            bae_views::person_page::PersonSectionKind::Works => Self::Works,
            bae_views::person_page::PersonSectionKind::Role(role) => {
                let columns = CreditedAs { role, qualifiers: Vec::new() }.columns();
                Self::Role {
                    role: BridgePersonRoleKey {
                        role: columns.role.to_string(),
                        role_words: columns.role_words,
                    },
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
            Self::Role { role } => bae_views::person_page::PersonSectionKind::Role(
                CreditedAs::from_columns(&role.role, role.role_words, "[]")
                    .map_err(crate::types::BridgeError::config)?
                    .role,
            ),
        })
    }
}

/// What a section's heading says.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePersonSectionKind {
    Albums,
    Works,
    /// The albums the person holds a role on, headed by the role.
    Role {
        heading: crate::types::BridgeCreditRole,
    },
}

/// A section a page has, with how many tiles or rows it lists.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonSection {
    pub kind: BridgePersonSectionKind,
    /// What the screen hands back to read the section's rows.
    pub request: BridgePersonSectionRequest,
    pub count: u64,
}

/// The sections a person's page has, in the page's order.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonSections {
    pub sections: Vec<BridgePersonSection>,
}

impl BridgePersonSections {
    pub(crate) fn from_core(sections: Vec<bae_views::person_page::PersonSection>) -> Self {
        Self {
            sections: sections
                .into_iter()
                .map(|section| BridgePersonSection {
                    kind: match &section.kind {
                        bae_views::person_page::PersonSectionKind::Albums => {
                            BridgePersonSectionKind::Albums
                        }
                        bae_views::person_page::PersonSectionKind::Works => {
                            BridgePersonSectionKind::Works
                        }
                        bae_views::person_page::PersonSectionKind::Role(role) => {
                            BridgePersonSectionKind::Role {
                                heading: crate::types::BridgeCreditRole::from_core(CreditedAs {
                                    role: role.clone(),
                                    qualifiers: Vec::new(),
                                }),
                            }
                        }
                    },
                    request: BridgePersonSectionRequest::from_core(section.kind),
                    count: section.count,
                })
                .collect(),
        }
    }
}
