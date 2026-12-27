//! The lists people pages and artist pickers read.

use bae_bridge_shared::lists::{values, view};
use bae_store::WindowRead;

pub(crate) type ListRows = BridgePeopleListRows;
pub(crate) type ListReads = view::ListReads<ListRows>;
pub(crate) type ListViewHandle = view::ListViewHandle<ListRows>;
pub(crate) type ListWindowValue = values::ListWindowValue<ListRows>;
pub(crate) type LiveListWindow = values::LiveListWindow<ListRows>;

/// The people list a screen shows in a moving window.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePeopleList {
    /// The rows of a composer's page.
    ComposerPage { person_id: String },
    /// The tiles or rows of one section of a person's page.
    PersonSection { person_id: String, section: crate::types::BridgePersonSectionKind },
    /// The artists an artist picker's `text` finds; blank text finds none.
    ArtistSearch { text: String },
    /// The people a merge's finder finds for `text`, everyone bae knows but
    /// `person_id`, each with the sections their page has; blank text finds
    /// none.
    PersonMerge { person_id: String, text: String },
}

/// The people list a media browser reads a page at a time.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePeoplePagedList {
    /// The rows of a composer's page.
    ComposerPage { person_id: String },
    /// A work's children: its parts, then the releases that perform it.
    WorkChildren { work_id: String },
}

/// The rows of a people list's window or page.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgePeopleListRows {
    /// The tiles of a person's *Albums* or role section.
    Albums {
        rows: Vec<crate::types::BridgeAlbumAppearance>,
        /// How many albums the section has.
        count: u64,
    },
    ComposerPage {
        rows: Vec<crate::types::BridgeComposerDetailRow>,
    },
    /// The rows of a person's *Works* section.
    PersonWorks {
        rows: Vec<crate::types::BridgePersonWork>,
        /// How many rows from the list's top the person's page shows: its
        /// first five works with the parts beneath them.
        shown: u64,
    },
    /// The rows of a person's *Members* or *Member of* section.
    PersonMembers {
        rows: Vec<crate::types::BridgePersonMember>,
        /// How many people the section has.
        count: u64,
        /// The page of the person's Discogs record, which the section's
        /// Discogs data notice on the person's page opens: absent when Discogs
        /// named none of the memberships the page shows.
        discogs_page: Option<url::Url>,
        /// The same for the section's whole list, which See all shows.
        see_all_discogs_page: Option<url::Url>,
    },
    ArtistSearch {
        rows: Vec<crate::types::BridgeArtistSearchResult>,
    },
    PersonMerge {
        rows: Vec<crate::types::BridgeMergeCandidate>,
    },
    WorkChildren {
        rows: Vec<crate::types::BridgeWorkChild>,
    },
}

/// The number of rows and the number of items they show.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePeopleListCount {
    pub rows: u64,
    /// A person's Works section counts a work and its parts as one item.
    pub items: u64,
}

/// One delivery of an artist search window: the artists it holds.
pub(crate) fn resolve_artist_search_window(
    read: WindowRead<crate::types::BridgeMergeCandidate>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| ListRows::ArtistSearch {
        rows: rows.into_iter().map(|row| row.found).collect(),
    })
}

/// One delivery of the merge finder's window: the people it holds, each with
/// the sections of their page.
pub(crate) fn resolve_person_merge_window(
    read: WindowRead<crate::types::BridgeMergeCandidate>,
) -> ListWindowValue {
    ListWindowValue::of(read, |rows| ListRows::PersonMerge { rows })
}
