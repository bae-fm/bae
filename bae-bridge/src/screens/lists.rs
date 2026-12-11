//! This module gives screens a live read of each list's view, the window
//! core keeps around the rows on screen, and of each list's row count, with
//! the same objects for every list.

use super::PulledRead;
use crate::lists::view::{ListViewHandle, ListViewValue, Visible};
use crate::types::{
    BridgeError, BridgeList, BridgeListCount, BridgeListCountExtra, BridgeListRows, BridgeListView,
};

impl PulledRead for ListViewHandle {
    type Value = ListViewValue;

    async fn next(&self) -> Result<ListViewValue, BridgeError> {
        ListViewHandle::next(self).await.map_err(BridgeError::from)
    }

    async fn cancel(&self) -> Result<(), BridgeError> {
        ListViewHandle::cancel(self);
        Ok(())
    }
}

pulled_read! {
    /// One list's view, read live: the window core keeps around the rows on
    /// screen, with the position of its first row. `set_visible` tells core
    /// which rows the screen shows, and core moves and sizes the window.
    ListViewSubscription: ListViewHandle => BridgeListView,
    converted by BridgeListView::from_core,
    built by list_view
}

#[uniffi::export]
impl ListViewSubscription {
    /// The screen shows the rows from position `first` to position `last`.
    pub fn set_visible(&self, first: u64, last: u64) {
        self.inner.set_visible(Visible::new(first, last));
    }
}

pulled_read! {
    /// One page of a list, read live: the rows at the page's places as each
    /// write leaves them, none past the list's end, as a media browser shows
    /// them.
    ListPageSubscription:
        bae_store::live_query::LiveValues<crate::lists::ListRows> => BridgeListRows,
    converted by BridgeListRows::from_core,
    built by list_page
}

pulled_read! {
    /// The sections a person's page has with their counts, read live.
    PersonSectionsSubscription:
        bae_store::live_query::LiveValues<Vec<bae_views::person_page::PersonSection>>
            => crate::types::BridgePersonSections,
    converted by crate::types::BridgePersonSections::from_core,
    built by person_sections
}

pulled_read! {
    /// What merging two people shows before anything merges, read live; none
    /// when the library lacks either as a person of their own.
    MergePreviewSubscription:
        bae_store::live_query::LiveValues<Option<bae_views::person_merge::MergePreview>>
            => Option<crate::types::BridgeMergePreview>,
    converted by |preview: Option<bae_views::person_merge::MergePreview>| {
        preview.map(crate::types::BridgeMergePreview::from_core)
    },
    built by merge_preview
}

pulled_read! {
    /// The pictures kept for a person, read live.
    PersonPicturesSubscription:
        bae_store::live_query::LiveValues<bae_views::person_page::KeptPersonPictures>
            => crate::types::BridgePersonPictures,
    converted by crate::types::BridgePersonPictures::from_core,
    built by person_pictures
}

pulled_read! {
    /// One picture kept for a person, read live; none once the person keeps no
    /// such picture.
    PersonPictureSubscription:
        bae_store::live_query::LiveValues<Option<bae_records::records::person_pictures::KeptPicture>>
            => Option<crate::types::BridgePersonPicture>,
    converted by |picture: Option<bae_records::records::person_pictures::KeptPicture>| {
        picture.map(crate::types::BridgePersonPicture::from_core)
    },
    built by person_picture
}

pulled_read! {
    /// The bio and links a person's page shows in the language of the device
    /// it opened on, read live.
    PersonShownTextSubscription:
        bae_store::live_query::LiveValues<bae_views::person_page::PersonShownText>
            => crate::types::BridgePersonShownText,
    converted by crate::types::BridgePersonShownText::from_core,
    built by person_shown_text
}

pulled_read! {
    /// The source menus of a person's editor for the library language it
    /// shows, as each source answers.
    PersonSourceMenusSubscription:
        crate::PersonSourceMenusWatch
            => crate::types::BridgePersonSourceMenus,
    converted by crate::types::BridgePersonSourceMenus::from_core,
    built by person_source_menus
}

pulled_read! {
    /// The pictures the sources of a person's linked records show, as each
    /// source answers.
    PersonSourcePicturesSubscription:
        crate::PersonSourcePicturesWatch
            => crate::types::BridgePersonSourcePictures,
    converted by crate::types::BridgePersonSourcePictures::from_core,
    built by person_source_pictures
}

pulled_read! {
    /// Whether the library keeps a copy of a source picture for a person, read
    /// live.
    SourcePictureKeptSubscription:
        bae_store::live_query::LiveValues<bool> => bool,
    converted by |kept| kept,
    built by source_picture_kept
}

pulled_read! {
    /// Where a search of a catalog's artists stands, from searching to the
    /// answer.
    CatalogArtistSearchSubscription:
        crate::CatalogSearchWatch
            => crate::types::BridgeCatalogSearchState,
    converted by crate::types::BridgeCatalogSearchState::from_core,
    built by catalog_artist_search
}

pulled_read! {
    /// Where the catalogs' search for a name typed into an artist picker
    /// stands, from searching to the people the library doesn't hold.
    CatalogPeopleSubscription:
        crate::CatalogPeopleWatch
            => crate::types::BridgeCatalogPeopleState,
    converted by crate::types::BridgeCatalogPeopleState::from_core,
    built by catalog_people
}

pulled_read! {
    /// Read live how many rows a list has, with the values its count carries
    /// (`BridgeListCountExtra`).
    ListCountSubscription:
        bae_store::live_query::LiveValues<crate::lists::ListCount> => BridgeListCount,
    converted by BridgeListCount::from_core,
    built by list_count
}

impl BridgeList {
    /// Converts the album grid's sort from the bridge type to core's type.
    pub(crate) fn album_sort(
        sort: Vec<crate::types::BridgeSortCriterion>,
    ) -> Vec<bae_views::AlbumSortCriterion> {
        sort.into_iter().map(crate::types::BridgeSortCriterion::into_core).collect()
    }
}

impl BridgeList {
    /// Converts the artist list's sort from the bridge type to core's type.
    pub(crate) fn artist_sort(
        sort: Vec<crate::types::BridgeArtistSortCriterion>,
    ) -> Vec<bae_views::ArtistSortCriterion> {
        sort.into_iter().map(crate::types::BridgeArtistSortCriterion::into_core).collect()
    }

    /// Converts the composer list's sort from the bridge type to core's type.
    pub(crate) fn composer_sort(
        sort: Vec<crate::types::BridgeComposerSortCriterion>,
    ) -> Vec<bae_views::ComposerSortCriterion> {
        sort.into_iter().map(crate::types::BridgeComposerSortCriterion::into_core).collect()
    }

    /// Parses a search's text, an artist picker's or library search's, into
    /// a search query, or returns None when the text is blank.
    pub(crate) fn search_query(text: &str) -> Option<bae_views::LibrarySearchQuery> {
        bae_views::LibrarySearchQuery::parse(text)
    }
}

impl BridgeList {
    /// The filter History's `person` names: everyone's plays, or one
    /// person's.
    pub(crate) fn history_filter(
        member: Option<String>,
    ) -> Result<bae_views::history::HistoryFilter, BridgeError> {
        member.as_deref().map(crate::from_app::member).transpose()
    }
}

impl BridgeListView {
    pub(crate) fn from_core(value: ListViewValue) -> Self {
        Self { start: value.start, rows: BridgeListRows::from_core(value.rows) }
    }
}

impl BridgeListRows {
    pub(crate) fn from_core(rows: crate::lists::ListRows) -> Self {
        match rows {
            crate::lists::ListRows::Albums(rows) => BridgeListRows::Albums {
                rows: rows
                    .into_iter()
                    .map(crate::types::BridgeAlbumAppearance::from_core)
                    .collect(),
            },
            crate::lists::ListRows::Artists(rows) => BridgeListRows::Artists {
                rows: rows.into_iter().map(crate::types::BridgeArtistSummary::from_core).collect(),
            },
            crate::lists::ListRows::Composers(rows) => BridgeListRows::Composers {
                rows: rows
                    .into_iter()
                    .map(crate::types::BridgeComposerSummary::from_core)
                    .collect(),
            },
            crate::lists::ListRows::ComposerPage(rows) => BridgeListRows::ComposerPage {
                rows: rows
                    .into_iter()
                    .map(crate::types::BridgeComposerDetailRow::from_core)
                    .collect(),
            },
            crate::lists::ListRows::PersonWorks(rows) => BridgeListRows::PersonWorks {
                rows: rows.into_iter().map(crate::types::BridgePersonWork::from_core).collect(),
            },
            crate::lists::ListRows::PersonMembers(rows) => BridgeListRows::PersonMembers {
                rows: rows.into_iter().map(crate::types::BridgePersonMember::from_core).collect(),
            },
            crate::lists::ListRows::Downloads(rows) => BridgeListRows::Downloads {
                rows: rows.into_iter().map(crate::types::BridgeDownloadOp::from_core).collect(),
            },
            crate::lists::ListRows::Upcoming(rows) => BridgeListRows::Upcoming {
                rows: rows.into_iter().map(crate::types::BridgeQueueEntry::from_core).collect(),
            },
            crate::lists::ListRows::ArtistSearch(rows) => BridgeListRows::ArtistSearch {
                rows: rows
                    .into_iter()
                    .map(crate::types::BridgeArtistSearchResult::from_core)
                    .collect(),
            },
            crate::lists::ListRows::PersonMerge(rows) => BridgeListRows::PersonMerge {
                rows: rows.into_iter().map(crate::types::BridgeMergeCandidate::from_core).collect(),
            },
            crate::lists::ListRows::PhoneReleases(rows) => BridgeListRows::PhoneReleases {
                rows: rows.into_iter().map(crate::BridgePhoneReleaseRow::from_core).collect(),
            },
            crate::lists::ListRows::Storage(rows) => BridgeListRows::Storage {
                rows: rows.into_iter().map(crate::types::BridgeStorageRow::from_core).collect(),
            },
            crate::lists::ListRows::AlbumTracks(rows) => BridgeListRows::AlbumTracks {
                rows: rows.into_iter().map(crate::types::BridgeBrowseTrack::from_core).collect(),
            },
            crate::lists::ListRows::WorkChildren(rows) => BridgeListRows::WorkChildren {
                rows: rows.into_iter().map(crate::types::BridgeWorkChild::from_core).collect(),
            },
            crate::lists::ListRows::SearchAlbums(rows) => BridgeListRows::SearchAlbums {
                rows: rows
                    .into_iter()
                    .map(crate::types::BridgeAlbumSearchResult::from_core)
                    .collect(),
            },
            crate::lists::ListRows::History(rows) => BridgeListRows::History {
                rows: rows.into_iter().map(crate::types::BridgeHistoryPlay::from_core).collect(),
            },
            #[cfg(desktop)]
            crate::lists::ListRows::Import(items) => BridgeListRows::Import {
                items: items
                    .into_iter()
                    .map(crate::types::BridgeImportListItem::from_core)
                    .collect(),
            },
        }
    }
}

impl BridgeListCount {
    pub(crate) fn from_core(count: crate::lists::ListCount) -> Self {
        Self {
            rows: count.rows,
            items: count.items,
            extra: match count.extra {
                crate::lists::ListCountExtra::None => BridgeListCountExtra::None,
                crate::lists::ListCountExtra::AlbumGrid {
                    can_shuffle,
                    grouped,
                    every_card_shows_artist_line,
                } => BridgeListCountExtra::AlbumGrid {
                    can_shuffle,
                    grouped,
                    every_card_shows_artist_line,
                },
                crate::lists::ListCountExtra::Storage { total_size, searching } => {
                    BridgeListCountExtra::Storage { total_size, searching }
                }
                crate::lists::ListCountExtra::History { members, shown } => {
                    BridgeListCountExtra::History {
                        members: members
                            .into_iter()
                            .map(crate::types::BridgeHistoryMember::from_core)
                            .collect(),
                        shown: crate::types::BridgeHistoryShown::from_core(shown),
                    }
                }
                #[cfg(desktop)]
                crate::lists::ListCountExtra::Import { narrowed, tabs } => {
                    let bae_import::TriageTabCounts { pending, done, skipped } = tabs;
                    BridgeListCountExtra::Import {
                        narrowed: narrowed.map(crate::types::BridgeNarrowedCount::from_core),
                        tabs: crate::types::BridgeTriageTabCounts { pending, done, skipped },
                    }
                }
            },
        }
    }
}
