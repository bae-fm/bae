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
    /// The names under the person's name ("Also credited as"), none when
    /// their credits print no other name. The editor lists them, and an edit
    /// renames or removes one by its key.
    pub also_credited_as: Option<Vec<crate::types::BridgeCreditName>>,
    /// The catalog records the person links, one in each catalog, which the
    /// editor lists under *Linked to* and opens at their catalog pages.
    pub linked: Vec<BridgeLinkedRecord>,
    /// The catalogs the person links no record in, which the editor offers
    /// **`Link <catalog>…`** for.
    pub unlinked: Vec<crate::types::BridgeLookupCatalog>,
}

/// A record a person links in a catalog.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLinkedRecord {
    pub catalog: crate::types::BridgeLookupCatalog,
    pub record_id: String,
    /// The address of the record's catalog page.
    pub url: String,
}

/// The name of a catalog that answers questions — "MusicBrainz",
/// "Discogs".
///
/// A brand name, so it is not translated and needs no catalog key.
#[uniffi::export]
pub fn bridge_lookup_catalog_name(catalog: crate::types::BridgeLookupCatalog) -> String {
    catalog.into_core().display_name().to_string()
}

impl BridgePersonHead {
    pub(crate) fn from_core(head: bae_views::person_page::PersonHead) -> Self {
        let bae_views::person_page::PersonHead {
            artist,
            picture,
            also_credited_as,
            linked,
            unlinked,
        } = head;
        Self {
            artist_id: artist.id,
            name: artist.name,
            picture: picture.map(crate::types::BridgeImageRef::from_core),
            also_credited_as: also_credited_as.map(|names| {
                names.into_iter().map(crate::types::BridgeCreditName::from_core).collect()
            }),
            linked: linked
                .into_iter()
                .map(|record| BridgeLinkedRecord {
                    catalog: crate::types::BridgeLookupCatalog::from_core(record.catalog),
                    record_id: record.record_id,
                    url: record.url,
                })
                .collect(),
            unlinked: unlinked
                .into_iter()
                .map(crate::types::BridgeLookupCatalog::from_core)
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

/// Which section of a person's page, as a screen names it to read the
/// section's rows: the section as `BridgePersonSection` gave it.
#[derive(Debug, Clone, uniffi::Enum)]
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

/// A section a page has, with how many tiles or rows it lists.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonSection {
    pub kind: BridgePersonSectionKind,
    /// How many albums (works, for *Works*; people, for *Members* and
    /// *Member of*) the section lists.
    pub count: u64,
    /// How many of them the page shows before **See all**: the first ones.
    pub shown: u64,
    /// Whether the section's heading offers **See all**.
    pub shows_see_all: bool,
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
                    shown: section.shown,
                    shows_see_all: section.shows_see_all,
                })
                .collect(),
        }
    }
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
}

impl BridgePersonWork {
    pub(crate) fn from_core(row: bae_views::person_page::PersonWork) -> Self {
        Self {
            id: row.id,
            work: crate::types::BridgeWorkSummary::from_core(row.work),
            part: row.part,
        }
    }
}

/// One row of a *Members* or *Member of* section: a person, or a band, with
/// what the member plays there.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonMember {
    pub artist_id: String,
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
            artist_id: member.artist.id,
            name: member.artist.name,
            picture: member.picture.map(crate::types::BridgeImageRef::from_core),
            instruments: member.instruments,
        }
    }
}

/// A picture kept for a person.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonPicture {
    pub picture_id: String,
    /// The picture's bytes by version; none while its file has no version.
    pub image: Option<crate::types::BridgeImageRef>,
    /// Whether the person's page shows it.
    pub is_main: bool,
    /// The address of the source picture it copies; none for a picture added
    /// from a file.
    pub origin_url: Option<String>,
}

/// The pictures kept for a person, in the order they were kept.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePersonPictures {
    pub pictures: Vec<BridgePersonPicture>,
    /// How many pictures are kept, which the *Kept* section's heading counts.
    pub count: u32,
}

impl BridgePersonPictures {
    pub(crate) fn from_core(kept: bae_views::person_page::KeptPersonPictures) -> Self {
        Self {
            count: u32::try_from(kept.count).expect("a person keeps fewer than 2^32 pictures"),
            pictures: kept.pictures.into_iter().map(BridgePersonPicture::from_core).collect(),
        }
    }
}

impl BridgePersonPicture {
    pub(crate) fn from_core(picture: bae_records::records::artist_pictures::KeptPicture) -> Self {
        Self {
            picture_id: picture.picture_id,
            image: picture.image.map(crate::types::BridgeImageRef::from_core),
            is_main: picture.is_main,
            origin_url: picture.origin_url,
        }
    }
}
