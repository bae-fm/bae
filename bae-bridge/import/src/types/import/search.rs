//! The typed search and what it turns up: the query, each provider's part of
//! it, and the album cards the results fold into.
//!
//! Split from the rest of a candidate's types because these are one subject —
//! what a person asked an external source and what came back — and because the
//! identify verdict renders from the same cards.

use super::super::*;
#[cfg(desktop)]
use crate::reads::typed_search::SourceLine;

/// One source's record of one pressing, under a release-group card. The card
/// carries the album's title, artist, and cover, so this keeps only the
/// pressing-distinguishing fields the row renders plus what a surface needs to
/// commit it or watch its library membership.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMetadataResult {
    pub source: BridgeLookupCatalog,
    pub release_id: String,
    pub year: Option<i32>,
    /// What the record says the pressing is: where it was released, its
    /// media, status, packaging and Discogs details.
    pub facts: BridgePressingFacts,
    /// Every barcode this source prints for the pressing, in its order;
    /// empty where it prints none.
    pub barcodes: Vec<String>,
    /// The group this release belongs to on its own source — the other half of
    /// the key a library-membership check takes.
    pub source_group_id: Option<String>,
}

/// Search query — one of the three search modes, independent of the chosen provider.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSearchQuery {
    General { artist: String, album: String },
    CatalogNumber { catalog_number: String },
    Barcode { barcode: String },
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeSearchQuery = bae_catalogs::SearchQuery,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: {
        General { artist, album },
        CatalogNumber { catalog_number },
        Barcode { barcode },
    },
}

/// Why a barcode search's value names no product. Mirrors
/// `bae_types::barcode::Unusable`; the UI words it through
/// `bridge_unusable_barcode_key`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeUnusableBarcode {
    NotACode,
    TooShort,
    Placeholder,
    StoreInternal,
}

mirror_enum! {
    #[cfg(desktop)]
    BridgeUnusableBarcode = bae_types::barcode::Unusable,
    from_core: pub(crate) fn,
    variants: { NotACode, TooShort, Placeholder, StoreInternal },
}

/// The `Core` string table key for why a barcode search's value names no
/// product.
#[uniffi::export]
pub fn bridge_unusable_barcode_key(reason: BridgeUnusableBarcode) -> String {
    match reason {
        BridgeUnusableBarcode::NotACode => "core.import.search.barcode.not_a_code",
        BridgeUnusableBarcode::TooShort => "core.import.search.barcode.too_short",
        BridgeUnusableBarcode::Placeholder => "core.import.search.barcode.placeholder",
        BridgeUnusableBarcode::StoreInternal => "core.import.search.barcode.store_internal",
    }
    .to_string()
}

/// An album, as one or both sources describe it, with the pressings they
/// surfaced for it. Mirrors `bae_identify::release_group::ReleaseGroup` —
/// the grouping, the cross-source merge and the pressing pairing all happen in
/// core; the UI iterates and renders.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGroup {
    /// Stable card identity (the first source's group id, or the lone
    /// release's id when no source named a group).
    pub id: String,
    /// The album's title as each of its records states it, each distinct
    /// title once: every title where they differ.
    pub titles: Vec<String>,
    /// The album's artist as each of its records states it, listed as
    /// `titles` are.
    pub artists: Vec<BridgeCreditLine>,
    /// Representative cover for the card.
    pub cover_art: Option<BridgeRemoteCover>,
    /// Every source carrying this group, in the one order surfaces name
    /// sources in.
    pub sources: Vec<BridgeReleaseGroupSource>,
    /// The card's pressing rows, album by album: one section with no heading,
    /// or — where the card holds two albums of one catalog — one section per
    /// album, headed by it.
    pub sections: Vec<BridgePressingSection>,
    /// Whether the card offers a row. False where a run's agreement set all of
    /// its rows aside, so the card shows only while those do.
    pub offers_rows: bool,
}

/// One album's rows on a card. Mirrors
/// `bae_identify::release_group::PressingSection`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePressingSection {
    /// The album the rows are pressings of, where the card splits its rows by
    /// album.
    pub album: Option<BridgeAlbumHeading>,
    /// The rows offered.
    pub pressings: Vec<BridgePressing>,
    /// The rows of this album a run's agreement set aside, shown behind the
    /// list's "more" disclosure. Empty for a list that sets nothing aside.
    pub narrowed_out: Vec<BridgePressing>,
    /// Whether the album offers a row. False where all of its rows were set
    /// aside, so its heading shows only while those do.
    pub offers_rows: bool,
    /// The Discogs page that has the data of the offered rows from Discogs,
    /// which the section's Discogs data notice opens; `None` where no offered
    /// row has a record from Discogs.
    pub discogs_page: Option<url::Url>,
    /// The same page over the offered rows and the rows set aside, for the
    /// section while those show.
    pub discogs_page_with_narrowed_out: Option<url::Url>,
}

/// An album heading a card's section: its own title, and its page on its
/// catalog.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAlbumHeading {
    pub title: String,
    pub source: BridgeReleaseGroupSource,
}

/// One source carrying a group, and its editorial page for it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseGroupSource {
    pub source: BridgeCatalog,
    /// Editorial URL for the group on this source (release-group on
    /// MusicBrainz, master on Discogs), parsed. `None` for an ungrouped
    /// result.
    pub group_url: Option<url::Url>,
    /// Whether what this album is on the other catalog could not be read —
    /// its page, or a document a statement about it needed — so it may also
    /// be listed as a card of its own.
    pub album_links_unread: bool,
}

/// One physical pressing, on every source that lists it.
///
/// A row is picked whole. `releases` is what the row shows — its year, label,
/// catalogue number, and the name of every source carrying it — and the extra
/// entries beyond the first are labels, not separate picks. `pick` is what
/// picking the row means, decided in core: the release the draft is read from
/// plus every other source's record of the same pressing.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePressing {
    pub releases: Vec<BridgeMetadataResult>,
    /// Every label the records state, in the order of the record the row
    /// leads with, each name once with its catalog numbers after it.
    pub labels: Vec<BridgeStatedLabelLine>,
    /// The years the records state: one where they agree or one states it
    /// alone, each with its catalogs where they differ, none where no record
    /// states one.
    pub years: Vec<BridgeYearStatement>,
    /// Why a record's full document could not be read when identification
    /// offered the row, which then shows what its search result said.
    pub document_failure: Option<BridgeLookupFailure>,
    pub pick: bae_bridge_shared::BridgePressingLink,
    /// Where the pressing was released, as the records state it, listed as
    /// `years` are. Each record keeps its own facts, in `releases`.
    pub areas: Vec<BridgeTermsStatement>,
    /// What the pressing is made of, as the records state it, listed as
    /// `years` are.
    pub media: Vec<BridgeTermsStatement>,
    /// What sets it apart beyond that, as its lead record states it, worded as
    /// `bridge_pressing_details` words it.
    pub details: Vec<bae_bridge_shared::BridgeFactTerm>,
    /// Whether the row holds the release bae linked the candidate to. Before
    /// bae links the candidate to a pressing, `chosen` is also true of the row
    /// that holds the release that identification picked on its own, while
    /// bae reads that release. The list draws this row selected.
    pub chosen: bool,
    /// Whether the row holds the release that identification picked on its
    /// own, which bae reads in full before it links the candidate to it.
    pub pick_being_read: bool,
    /// Whether the library holds the lead record's release as a pressing, as
    /// the statement that read the row found: the row shows it dimmed.
    pub in_library: bool,
    /// The row's badges and notes; `None` where no agreement check judged the
    /// row, as in a typed search.
    pub agreements: Option<crate::types::BridgeAgreements>,
}

/// A label line of a pressing with each catalog number as the records state
/// it. Mirrors `bae_identify::release_group::StatedLabelLine`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStatedLabelLine {
    pub names: Vec<String>,
    pub catalog_numbers: Vec<BridgeTextStatement>,
}

/// A year the records of a pressing state, with the catalogs that state it
/// where the records state different years: empty where they agree.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeYearStatement {
    pub year: i32,
    pub catalogs: Vec<BridgeLookupCatalog>,
}

/// A value printed as it is, which the records of a pressing state: a catalog
/// number, a barcode, a note. `catalogs` is as for `BridgeYearStatement`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTextStatement {
    pub text: String,
    pub catalogs: Vec<BridgeLookupCatalog>,
}

/// A value the surface words, which the records of a pressing state: a
/// country, a format. `catalogs` is as for `BridgeYearStatement`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTermsStatement {
    pub terms: Vec<bae_bridge_shared::BridgeFactTerm>,
    pub catalogs: Vec<BridgeLookupCatalog>,
}

/// A source a candidate's typed search has no releases from yet, as its line
/// states it. The results of a source that answered reach a surface through the
/// search's `groups`, and a source that was not asked has no line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourceSearch {
    Searching,
    /// The source could not answer.
    Failed {
        failure: BridgeLookupFailure,
    },
    /// bae broke asking the source.
    Error {
        failure: BridgeInternalFailure,
    },
}

#[cfg(desktop)]
impl BridgeSourceSearch {
    fn from_core(line: SourceLine) -> Self {
        match line {
            SourceLine::Searching => Self::Searching,
            SourceLine::Failed(bae_catalogs::Failure::Lookup(failure)) => {
                Self::Failed { failure: BridgeLookupFailure::from_core(failure) }
            }
            SourceLine::Failed(bae_catalogs::Failure::Internal(failure)) => {
                Self::Error { failure: BridgeInternalFailure::from_core(failure) }
            }
        }
    }
}

/// Where a candidate's typed search stands as a whole: the one glyph a
/// surface heads it with. Mirrors `bae_import::SearchStatus`, which the
/// search's read decides, so "still searching" means one thing on every
/// surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSearchStatus {
    /// A source is still looking.
    Searching,
    /// No source is looking and none failed, and a source named a release.
    Found,
    /// Every source landed, none failed, and a source that answered named no
    /// release.
    NoMatches,
    /// Every source landed and at least one failed, whatever the others
    /// found.
    Failed,
}

#[cfg(desktop)]
impl BridgeSearchStatus {
    fn from_core(status: bae_import::SearchStatus) -> Self {
        use bae_import::SearchStatus;
        match status {
            SearchStatus::Searching => Self::Searching,
            SearchStatus::Found => Self::Found,
            SearchStatus::NoMatches => Self::NoMatches,
            SearchStatus::Failed => Self::Failed,
        }
    }
}

/// One source's part of a candidate's typed search, as the surface that lists
/// them reads it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSourceSearchEntry {
    pub source: BridgeLookupCatalog,
    pub state: BridgeSourceSearch,
}

/// The head of a candidate's search: its typed search while it holds one, and
/// the clues the search form suggests. Mirrors `bae_import::SearchHead`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSearchHead {
    /// `None` while the candidate holds no typed search.
    pub typed: Option<BridgeTypedSearchHead>,
    /// The text clues of the signals the run reading the folder last read,
    /// else of the candidate's stored signals: the search form's
    /// autocomplete pools. `None` while neither exists.
    pub signals: Option<BridgeSignals>,
    /// The image of the artwork the run reading the folder is reading, while
    /// it reads one.
    pub artwork_image: Option<BridgeArtworkImageNumber>,
}

#[cfg(desktop)]
impl BridgeSearchHead {
    pub(crate) fn from_core(head: bae_import::SearchHead) -> Self {
        let bae_import::SearchHead { typed, signals, artwork_image } = head;
        Self {
            typed: typed.map(BridgeTypedSearchHead::from_core),
            signals: signals.map(BridgeSignals::from_core),
            artwork_image: artwork_image.map(BridgeArtworkImageNumber::from_core),
        }
    }
}

/// What a candidate's typed search asked and where it stands as a whole.
/// Mirrors `bae_import::TypedSearchHead`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTypedSearchHead {
    /// What was asked — the line the result area heads itself with.
    pub query: BridgeSearchQuery,
    /// Why the barcode asked for names no product; `None` for a code, and for
    /// every other query.
    pub unusable_barcode: Option<BridgeUnusableBarcode>,
    /// Where the search stands as a whole.
    pub status: BridgeSearchStatus,
}

#[cfg(desktop)]
impl BridgeTypedSearchHead {
    pub(crate) fn from_core(head: bae_import::TypedSearchHead) -> Self {
        #[expect(
            clippy::read_cutoff,
            reason = "a barcode's comparison key works on the characters of one text value; its shortest length is a property of barcodes, not a cutoff between two reads"
        )]
        let unusable_barcode = head.query.unusable_barcode().map(BridgeUnusableBarcode::from_core);
        let bae_import::TypedSearchHead { query, status } = head;
        Self {
            status: BridgeSearchStatus::from_core(status),
            unusable_barcode,
            query: BridgeSearchQuery::from_core(query),
        }
    }
}

/// The sources of a candidate's typed search that have a line, in core's order.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSearchSources {
    /// One entry per source that has a line. A surface iterates this; no
    /// source is the main one.
    pub sources: Vec<BridgeSourceSearchEntry>,
}

#[cfg(desktop)]
impl BridgeSearchSources {
    pub(crate) fn from_core(
        sources: Vec<(bae_catalogs::catalog::LookupCatalog, SourceLine)>,
    ) -> Self {
        Self {
            sources: sources
                .into_iter()
                .map(|(source, state)| BridgeSourceSearchEntry {
                    source: BridgeLookupCatalog::from_core(source),
                    state: BridgeSourceSearch::from_core(state),
                })
                .collect(),
        }
    }
}

/// Every settled source's results of a candidate's typed search, folded into
/// album cards.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSearchCards {
    pub groups: Vec<BridgeReleaseGroup>,
}

#[cfg(desktop)]
impl BridgeSearchCards {
    pub(crate) fn from_core(groups: Vec<bae_identify::release_group::ReleaseGroup>) -> Self {
        Self { groups: groups.into_iter().map(BridgeReleaseGroup::from_core).collect() }
    }
}
