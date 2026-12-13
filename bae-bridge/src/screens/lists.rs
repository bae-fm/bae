//! This module gives screens a live read of each list's view, the window
//! core keeps around the rows on screen, and of each list's row count, with
//! the same objects for every list.

use crate::lists::{ListCount, ListCountExtra, ListRows};
use crate::types::{BridgeList, BridgeListCount, BridgeListCountExtra, BridgeListRows};
use bae_bridge_shared::BridgeError;
use bae_store::live_query::LiveValues;

list_view_subscription! {
    ListViewSubscription => BridgeListView,
    rows: ListRows => BridgeListRows,
    converted by BridgeListRows::from_core
}

pulled_read! {
    /// The rows of one page, read live for a media browser.
    ListPageSubscription: LiveValues<ListRows> => BridgeListRows,
    converted by BridgeListRows::from_core,
    built by list_page
}

pulled_read! {
    /// The list's counts, read live.
    ListCountSubscription: LiveValues<ListCount> => BridgeListCount,
    converted by BridgeListCount::from,
    built by list_count
}

impl BridgeList {
    /// Parses library search text into
    /// a query, or returns None when the text is blank.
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
            crate::lists::ListRows::Downloads(rows) => BridgeListRows::Downloads { rows },
            crate::lists::ListRows::Upcoming(rows) => BridgeListRows::Upcoming {
                rows: rows.into_iter().map(crate::types::BridgeQueueEntry::from_core).collect(),
            },
            crate::lists::ListRows::PhoneReleases(rows) => BridgeListRows::PhoneReleases { rows },
            crate::lists::ListRows::Storage(rows) => BridgeListRows::Storage { rows },
            crate::lists::ListRows::AlbumTracks(rows) => BridgeListRows::AlbumTracks { rows },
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
