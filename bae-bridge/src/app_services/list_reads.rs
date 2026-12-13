//! The library views' long lists' reads on [`AppServices`], and how every
//! list's reads are built: each list's window, count and position are live
//! reads of their own, and each list's view (`bae_views::list_view`) opens
//! its window and position from the reads its builder gives it. The queue's,
//! the download queue's and the Storage Manager's builders are with their
//! domains' other reads.

use super::*;
use crate::lists::ListReads;
pub(super) use bae_bridge_shared::lists::reads::{list_position, list_reads, list_window};

impl AppServices {
    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen: the view runs as a task of the library's, and the screen holds
    /// the handle it returns. The view ends when the handle is cancelled or
    /// dropped, or the library closes; its handle then answers that it was
    /// cancelled. A library that has closed starts no view, and a view whose
    /// task panics ends, the panic reported as a bug.
    pub fn open_list_view(
        &self,
        reads: ListReads,
        visible: bae_bridge_shared::lists::view::Visible,
    ) -> crate::lists::ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }

    /// The album grid's reads under `sort`, flat or grouped by artist.
    pub fn album_list(
        &self,
        sort: Vec<crate::types::BridgeSortCriterion>,
        group_by_artist: bool,
    ) -> ListReads {
        let (window_sort, position_sort) = (sort.clone(), sort.clone());
        list_reads(
            self,
            move |services, window| {
                services.subscribe_album_window(&window_sort, group_by_artist, window)
            },
            move |services, key| {
                services.subscribe_album_position(&position_sort, group_by_artist, key)
            },
            move |services, position| {
                let sort = sort.clone();
                async move {
                    crate::reads::album_grid::album_key_at(
                        services.library.store(),
                        &sort,
                        group_by_artist,
                        position,
                    )
                    .await
                }
            },
        )
    }

    /// The artist list's reads under `sort`.
    pub fn artist_list(&self, sort: Vec<crate::types::BridgeArtistSortCriterion>) -> ListReads {
        let (window_sort, position_sort) = (sort.clone(), sort.clone());
        list_reads(
            self,
            move |services, window| services.subscribe_artist_window(&window_sort, window),
            move |services, key| services.subscribe_artist_position(&position_sort, key),
            move |services, position| {
                let sort = sort.clone();
                async move {
                    crate::reads::artist_list::artist_key_at(
                        services.library.store(),
                        &sort,
                        position,
                    )
                    .await
                }
            },
        )
    }

    /// The composer list's reads under `sort`.
    pub fn composer_list(&self, sort: Vec<crate::types::BridgeComposerSortCriterion>) -> ListReads {
        let (window_sort, position_sort) = (sort.clone(), sort.clone());
        list_reads(
            self,
            move |services, window| services.subscribe_composer_window(&window_sort, window),
            move |services, key| services.subscribe_composer_position(&position_sort, key),
            move |services, position| {
                let sort = sort.clone();
                async move {
                    crate::reads::composer_list::composer_key_at(
                        services.library.store(),
                        &sort,
                        position,
                    )
                    .await
                }
            },
        )
    }
}

impl AppServices {
    /// One page of the flat album grid under `sort`: the rows from the
    /// page's first place, the first value at once, then one after each
    /// write that changes them.
    pub fn subscribe_album_page(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::album_grid::subscribe_album_page(self.library.store(), sort, page)
                .process(|rows| Ok(crate::lists::ListRows::Albums(rows))),
        )
    }

    /// One page of the composer list under `sort`.
    pub fn subscribe_composer_page(
        &self,
        sort: &[crate::types::BridgeComposerSortCriterion],
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::composer_list::subscribe_composer_page(self.library.store(), sort, page)
                .process(|rows| Ok(crate::lists::ListRows::Composers(rows))),
        )
    }

    /// One page of the album `album_id`'s tracks.
    pub fn subscribe_album_track_page(
        &self,
        album_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::browse_tracks::subscribe_album_track_page(
                self.library.store(),
                album_id,
                page,
            )
            .process(|rows| Ok(crate::lists::ListRows::AlbumTracks(rows))),
        )
    }

    /// One page of the albums library search's `query` lists; no query
    /// (`None`) lists none.
    pub fn subscribe_search_album_page(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            self.library
                .views()
                .subscribe_search_album_page(query, page)
                .process(|rows| Ok(crate::lists::ListRows::SearchAlbums(rows))),
        )
    }
}

impl AppServices {
    /// One window of the album grid under `sort`, flat or grouped by artist.
    pub fn subscribe_album_window(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        group_by_artist: bool,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::album_grid::subscribe_album_window(
                self.library.store(),
                sort,
                group_by_artist,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::Albums),
        )
    }

    /// How many rows the album grid has, and how many albums: the first
    /// value at once, then one each time a write moves either.
    pub fn subscribe_album_count(
        &self,
        group_by_artist: bool,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.library.manager().values_until_closed(
            crate::reads::album_grid::subscribe_album_count(self.library.store(), group_by_artist)
                .process(|counts| {
                    Ok(crate::lists::ListCount {
                        rows: counts.rows,
                        items: counts.albums,
                        extra: crate::lists::ListCountExtra::AlbumGrid {
                            can_shuffle: counts.can_shuffle,
                            grouped: counts.grouped,
                            every_card_shows_artist_line: counts.every_card_shows_artist_line,
                        },
                    })
                }),
        )
    }

    /// How many rows of the album grid come before the row at `key`.
    pub fn subscribe_album_position(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        group_by_artist: bool,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::album_grid::subscribe_album_position(
                self.library.store(),
                sort,
                group_by_artist,
                key,
            ),
        )
    }

    /// One window of the artist list under `sort`.
    pub fn subscribe_artist_window(
        &self,
        sort: &[crate::types::BridgeArtistSortCriterion],
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::artist_list::subscribe_artist_window(self.library.store(), sort, window),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::Artists),
        )
    }

    /// How many artists the list has.
    pub fn subscribe_artist_count(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::artist_list::subscribe_artist_count(self.library.store()),
        )
    }

    /// How many artists come before the row at `key`.
    pub fn subscribe_artist_position(
        &self,
        sort: &[crate::types::BridgeArtistSortCriterion],
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::artist_list::subscribe_artist_position(self.library.store(), sort, key),
        )
    }

    /// One window of the composer list under `sort`.
    pub fn subscribe_composer_window(
        &self,
        sort: &[crate::types::BridgeComposerSortCriterion],
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::composer_list::subscribe_composer_window(
                self.library.store(),
                sort,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::Composers),
        )
    }

    /// How many composers the list has.
    pub fn subscribe_composer_count(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::composer_list::subscribe_composer_count(self.library.store()),
        )
    }

    /// How many composers come before the row at `key`.
    pub fn subscribe_composer_position(
        &self,
        sort: &[crate::types::BridgeComposerSortCriterion],
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::composer_list::subscribe_composer_position(
                self.library.store(),
                sort,
                key,
            ),
        )
    }

    /// How many albums library search's `query` lists; no query (`None`)
    /// lists none.
    pub fn subscribe_search_album_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(self.library.manager(), self.library.views().subscribe_search_album_count(query))
    }

    /// How many tracks the album `album_id` lists.
    pub fn subscribe_album_track_count(
        &self,
        album_id: &str,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::browse_tracks::subscribe_album_track_count(
                self.library.store(),
                album_id,
            ),
        )
    }
}

/// How many rows a list has, as its first value at once, then one each
/// time a write moves it.
pub(super) fn list_rows(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
    bae_bridge_shared::lists::reads::list_row_count(manager, query, |rows, items| {
        crate::lists::ListCount { rows, items, extra: crate::lists::ListCountExtra::None }
    })
}
