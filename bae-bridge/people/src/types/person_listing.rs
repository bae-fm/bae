//! A person's page's listing: each section with what the library holds and
//! what the catalogs list beyond it, and whether each list is saved whole.

use crate::types::BridgePersonRoleKey;
use bae_bridge_shared::BridgeError;
use bae_types::credit_role::CreditedAs;
use bae_views::person_page::PersonSectionKind;

/// A section of a person's page whose list the catalogs add to, as a screen
/// names it to read the section's items. A section of members lists the
/// library's people alone, which `BridgePeopleList` reads.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeCataloguedSection {
    /// The albums the person made.
    Albums,
    /// The works the person wrote, each with its parts beneath.
    Works,
    /// The albums the person holds this role on.
    Role { role: BridgePersonRoleKey },
}

impl BridgeCataloguedSection {
    /// The section named, refused when a role key names no role.
    pub(crate) fn into_kind(self) -> Result<PersonSectionKind, BridgeError> {
        Ok(match self {
            Self::Albums => PersonSectionKind::Albums,
            Self::Works => PersonSectionKind::Works,
            Self::Role { role } => PersonSectionKind::Role(
                CreditedAs::from_columns(&role.role, role.role_words, "[]")
                    .map_err(BridgeError::config)?
                    .role,
            ),
        })
    }
}

/// Whether a list of a person's page is saved whole, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonListState {
    /// Each catalog that lists these for the person has answered all of it.
    Whole,
    /// A catalog has not answered all of it yet.
    NotAnswered,
    /// bae could not reach a catalog, or has no key to ask it.
    Unreachable,
    /// The person links no record of a catalog that lists these.
    NoRecord,
}

/// One section of a person's page, with the items the catalogs list counted
/// with the library's.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeListedSection {
    pub kind: crate::types::BridgePersonSectionKind,
    /// How many albums, works or people the section lists.
    pub count: u64,
    /// How many of them the library holds.
    pub held: u64,
    /// How many tiles or rows the person's page shows of it, a work's parts
    /// among them.
    pub shown: u64,
    /// How many albums, works or people the page shows of it at most.
    pub most: u64,
    pub shows_see_all: bool,
    /// Where the section's Discogs data notices open, when Discogs named an
    /// album the library lacks among the ones a view of it shows.
    pub discogs_pages: crate::types::BridgeMembershipDiscogsPages,
}

/// The sections a person's page has, in the page's order, and the state of
/// each list the catalogs answer.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonListing {
    pub sections: Vec<BridgeListedSection>,
    /// The state of the list of the albums the person made.
    pub albums: BridgePersonListState,
    /// The state of the list of the works the person wrote.
    pub works: BridgePersonListState,
    /// The state of the list of the person's roles on albums.
    pub roles: BridgePersonListState,
}

/// An album or work a catalog lists that the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedItem {
    /// The catalog's id of the item: a MusicBrainz release group's or work's,
    /// or Discogs' `master:123` or `release:456`.
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
    /// The line of the artists the album is credited to, or of a work's
    /// writers.
    pub credit: Option<String>,
    /// Where the album's cover is, which `fetch_catalog_cover_bytes` reads; a
    /// work has none.
    pub cover_url: Option<String>,
}

/// Where a person's page ends a section among the rows of the section's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeListedSectionEnd {
    /// An album or role section of `count` albums: the page shows as many of
    /// them as its rows of tiles hold.
    Albums { count: u64 },
    /// The *Works* section: the page shows the list's first `shown` rows, its
    /// first works with the parts beneath them.
    Works { shown: u64 },
}

/// One row of a section's listing.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeListedItem {
    /// A tile of an album the library holds.
    Album { album: crate::types::BridgeAlbumAppearance },
    /// A row of the *Works* section the library's credits list.
    Work { work: crate::types::BridgePersonWork },
    /// A work that the library holds and that a catalog lists for the person,
    /// whom no credit of the library lists on it.
    CataloguedWork { work: crate::types::BridgeWorkSummary },
    /// An album or work the library lacks.
    Lacked { item: BridgeLackedItem },
}
