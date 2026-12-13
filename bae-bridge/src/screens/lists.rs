//! This module gives screens a live read of each list's view, the window
//! core keeps around the rows on screen, and of each list's row count, with
//! the same objects for every list.

use crate::lists::ListCountExtra;
use crate::types::{BridgeList, BridgeListCountExtra, BridgeListRows};
use bae_bridge_shared::BridgeError;

list_subscriptions! {
    rows: crate::lists::ListRows => BridgeListRows,
    count: ListCountExtra => BridgeListCountExtra,
}

pulled_read! {
    /// The sections a person's page has with their counts, read live.
    PersonSectionsSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonSections>
            => crate::types::BridgePersonSections,
    converted by std::convert::identity,
    built by person_sections
}

pulled_read! {
    /// What merging two people shows before anything merges, read live; none
    /// when the library lacks either as a person of their own.
    MergePreviewSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgeMergePreview>>
            => Option<crate::types::BridgeMergePreview>,
    converted by std::convert::identity,
    built by merge_preview
}

pulled_read! {
    /// The pictures kept for a person, read live.
    PersonPicturesSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonPictures>
            => crate::types::BridgePersonPictures,
    converted by std::convert::identity,
    built by person_pictures
}

pulled_read! {
    /// One picture kept for a person, read live; none once the person keeps no
    /// such picture.
    PersonPictureSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgePersonPicture>>
            => Option<crate::types::BridgePersonPicture>,
    converted by std::convert::identity,
    built by person_picture
}

pulled_read! {
    /// The bio and links a person's page shows in the language of the device
    /// it opened on, read live.
    PersonShownTextSubscription:
        bae_store::live_query::LiveValues<crate::types::BridgePersonShownText>
            => crate::types::BridgePersonShownText,
    converted by std::convert::identity,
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

impl BridgeList {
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
        member.as_deref().map(bae_bridge_shared::from_app::member).transpose()
    }
}

impl BridgeListRows {
    pub(crate) fn from_core(rows: crate::lists::ListRows) -> Self {
        match rows {
            crate::lists::ListRows::Albums(rows) => BridgeListRows::Albums { rows },
            crate::lists::ListRows::Artists(rows) => BridgeListRows::Artists { rows },
            crate::lists::ListRows::Composers(rows) => BridgeListRows::Composers { rows },
            crate::lists::ListRows::ComposerPage(rows) => BridgeListRows::ComposerPage { rows },
            crate::lists::ListRows::PersonWorks(rows) => BridgeListRows::PersonWorks { rows },
            crate::lists::ListRows::PersonMembers(rows) => BridgeListRows::PersonMembers { rows },
            crate::lists::ListRows::Downloads(rows) => BridgeListRows::Downloads { rows },
            crate::lists::ListRows::Upcoming(rows) => BridgeListRows::Upcoming {
                rows: rows.into_iter().map(crate::types::BridgeQueueEntry::from_core).collect(),
            },
            crate::lists::ListRows::ArtistSearch(rows) => BridgeListRows::ArtistSearch { rows },
            crate::lists::ListRows::PersonMerge(rows) => BridgeListRows::PersonMerge { rows },
            crate::lists::ListRows::PhoneReleases(rows) => BridgeListRows::PhoneReleases { rows },
            crate::lists::ListRows::Storage(rows) => BridgeListRows::Storage { rows },
            crate::lists::ListRows::AlbumTracks(rows) => BridgeListRows::AlbumTracks {
                rows: rows.into_iter().map(crate::types::BridgeBrowseTrack::from_core).collect(),
            },
            crate::lists::ListRows::WorkChildren(rows) => BridgeListRows::WorkChildren { rows },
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

impl BridgeListCountExtra {
    pub(crate) fn from_core(extra: ListCountExtra) -> Self {
        match extra {
            ListCountExtra::None => BridgeListCountExtra::None,
            ListCountExtra::AlbumGrid { can_shuffle, grouped, every_card_shows_artist_line } => {
                BridgeListCountExtra::AlbumGrid {
                    can_shuffle,
                    grouped,
                    every_card_shows_artist_line,
                }
            }
            ListCountExtra::Storage { total_size, searching } => {
                BridgeListCountExtra::Storage { total_size, searching }
            }
            ListCountExtra::History { members, shown } => BridgeListCountExtra::History {
                members: members
                    .into_iter()
                    .map(crate::types::BridgeHistoryMember::from_core)
                    .collect(),
                shown: crate::types::BridgeHistoryShown::from_core(shown),
            },
            #[cfg(desktop)]
            ListCountExtra::Import { narrowed, tabs } => {
                let bae_import::TriageTabCounts { pending, done, skipped } = tabs;
                BridgeListCountExtra::Import {
                    narrowed: narrowed.map(bae_bridge_shared::BridgeNarrowedCount::from_core),
                    tabs: crate::types::BridgeTriageTabCounts { pending, done, skipped },
                }
            }
        }
    }
}
