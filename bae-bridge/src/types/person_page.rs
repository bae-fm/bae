//! A person's page: its header, the sections it has with their counts, and
//! the names of the section whose rows a screen reads.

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

/// A credit's role: `role` is a role key (such as producer, or performer,
/// instrument, voice and stated), and `role_words` what the last four say.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonRole {
    pub role: String,
    pub role_words: Option<String>,
}

/// Which section of a person's page.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePersonSectionKind {
    /// The albums the person made.
    Albums,
    /// The works the person wrote, each with its parts beneath.
    Works,
    /// The albums the person holds a role on.
    Role { role: BridgePersonRole },
}

impl BridgePersonSectionKind {
    pub(crate) fn from_core(kind: bae_views::person_page::PersonSectionKind) -> Self {
        match kind {
            bae_views::person_page::PersonSectionKind::Albums => Self::Albums,
            bae_views::person_page::PersonSectionKind::Works => Self::Works,
            bae_views::person_page::PersonSectionKind::Role(role) => Self::Role {
                role: BridgePersonRole { role: role.role, role_words: role.role_words },
            },
        }
    }

    pub(crate) fn into_core(self) -> bae_views::person_page::PersonSectionKind {
        match self {
            Self::Albums => bae_views::person_page::PersonSectionKind::Albums,
            Self::Works => bae_views::person_page::PersonSectionKind::Works,
            Self::Role { role } => bae_views::person_page::PersonSectionKind::Role(
                bae_views::person_page::PersonRole { role: role.role, role_words: role.role_words },
            ),
        }
    }
}

/// A section a page has, with how many tiles or rows it lists.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonSection {
    pub kind: BridgePersonSectionKind,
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
                    kind: BridgePersonSectionKind::from_core(section.kind),
                    count: section.count,
                })
                .collect(),
        }
    }
}
