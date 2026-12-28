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

/// How a person's page lays out its sections of albums, which sets how many
/// albums one shows on the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumLayout {
    /// Tiles, `per_row` of them in a row: a section shows two rows.
    Tiles { per_row: u64 },
    /// A list with one album to a row: a section shows five rows.
    Rows,
}

/// Why the lists of what the catalogs list for a person are not saved whole,
/// which their page says above its sections.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum BridgeListsNotice {
    /// A catalog has not answered all of a list yet. `share` is how much of
    /// the person's lists bae has fetched, from 0 to 1; none until each list
    /// has answered once.
    Fetching { share: Option<f64> },
    /// bae could not reach a catalog, or has no key to ask it.
    Unreachable,
    /// The person links no record of any catalog that lists anything of them.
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
    /// Where the Discogs data notice under the section on the person's page
    /// opens, when Discogs named an album the library lacks among the ones it
    /// shows there.
    pub discogs_page: Option<url::Url>,
}

/// The sections a person's page has, in the page's order, and what it says
/// about the lists the catalogs answer.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonListing {
    pub sections: Vec<BridgeListedSection>,
    pub notice: Option<BridgeListsNotice>,
}

/// An album or work a catalog lists that the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedItem {
    /// The catalog's id of the item: a MusicBrainz release group's or work's,
    /// or Discogs' `master:123` or `release:456`.
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
    /// The line of the artists an album of a role's section is credited to, or
    /// of a work's writers; an album of the *Albums* section has none, as its
    /// tile shows its year alone.
    pub credit: Option<String>,
    /// Where the album's cover is, which `fetch_catalog_cover_bytes` reads; a
    /// work has none.
    pub cover_url: Option<String>,
}

/// One album of a section of albums.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeListedAlbum {
    /// An album the library holds. One of the *Albums* section has no artist
    /// line, as its tile shows its year alone.
    Held { album: crate::types::BridgeAlbumAppearance },
    /// An album the library lacks.
    Lacked { item: BridgeLackedItem },
}

/// One row of the *Works* section.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeListedWork {
    /// A row the library's credits list: a work or one of its parts.
    Credited { work: crate::types::BridgePersonWork },
    /// A work that the library holds and that a catalog lists for the person,
    /// whom no credit of the library lists on it.
    Catalogued { work: crate::types::BridgeWorkSummary },
    /// A work the library lacks.
    Lacked { item: BridgeLackedItem },
}

/// The rows of a window of a section's list, with where the person's page ends
/// the section.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeListedRows {
    /// The rows of an album or role section of `count` albums: the person's
    /// page shows as many of them as its layout of albums sets.
    /// `discogs_page` is where the Discogs data notice under the whole list
    /// opens, when Discogs named an album in it that the library lacks.
    Albums { rows: Vec<BridgeListedAlbum>, count: u64, discogs_page: Option<url::Url> },
    /// The rows of the *Works* section: the person's page shows the list's
    /// first `shown` rows, its first works with the parts beneath them.
    Works { rows: Vec<BridgeListedWork>, shown: u64 },
}
