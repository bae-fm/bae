//! The library views' long lists' reads on [`AppServices`], and how every
//! list's reads are built: each list's window, count and position are live
//! reads of their own, and each list's view (`bae_views::list_view`) opens
//! its window and position from the reads its builder gives it. The queue's,
//! the download queue's and the Storage Manager's builders are with their
//! domains' other reads.

use super::*;
use bae_store::list_windows::OrderKey;
use bae_store::{DbError, ListWindow};
use bae_views::list_view::ListReads;
use std::future::Future;

impl AppServices {
    /// The album grid's reads under `sort`, flat or grouped by artist.
    pub fn album_list(
        &self,
        sort: Vec<bae_views::AlbumSortCriterion>,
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
                    services.library.views().album_key_at(&sort, group_by_artist, position).await
                }
            },
        )
    }

    /// The artist list's reads under `sort`.
    pub fn artist_list(&self, sort: Vec<bae_views::ArtistSortCriterion>) -> ListReads {
        let (window_sort, position_sort) = (sort.clone(), sort.clone());
        list_reads(
            self,
            move |services, window| services.subscribe_artist_window(&window_sort, window),
            move |services, key| services.subscribe_artist_position(&position_sort, key),
            move |services, position| {
                let sort = sort.clone();
                async move { services.library.views().artist_key_at(&sort, position).await }
            },
        )
    }

    /// The composer list's reads under `sort`.
    pub fn composer_list(&self, sort: Vec<bae_views::ComposerSortCriterion>) -> ListReads {
        let (window_sort, position_sort) = (sort.clone(), sort.clone());
        list_reads(
            self,
            move |services, window| services.subscribe_composer_window(&window_sort, window),
            move |services, key| services.subscribe_composer_position(&position_sort, key),
            move |services, position| {
                let sort = sort.clone();
                async move { services.library.views().composer_key_at(&sort, position).await }
            },
        )
    }

    /// The reads of `person_id`'s composer page.
    pub fn composer_page_list(&self, person_id: String) -> ListReads {
        let parts = bae_views::composer_detail::PageParts::Whole;
        let (window_id, position_id) = (person_id.clone(), person_id.clone());
        list_reads(
            self,
            move |services, window| services.subscribe_composer_page_window(&window_id, window),
            move |services, key| {
                services.subscribe_composer_page_position(&position_id, parts, key)
            },
            move |services, position| {
                let person_id = person_id.clone();
                async move {
                    services
                        .library
                        .views()
                        .composer_detail_key_at(&person_id, parts, position)
                        .await
                }
            },
        )
    }

    /// The reads of one section of the page of the person `person_id`.
    pub fn person_section_list(
        &self,
        person_id: String,
        kind: bae_views::person_page::PersonSectionKind,
    ) -> ListReads {
        let (window_id, position_id) = (person_id.clone(), person_id.clone());
        let (window_kind, position_kind) = (kind.clone(), kind.clone());
        match kind {
            bae_views::person_page::PersonSectionKind::Works => {
                let parts = bae_views::composer_detail::PageParts::WorksOnly;
                list_reads(
                    self,
                    move |services, window| {
                        services.subscribe_person_works_window(&window_id, window)
                    },
                    move |services, key| {
                        services.subscribe_composer_page_position(&position_id, parts, key)
                    },
                    move |services, position| {
                        let person_id = person_id.clone();
                        async move {
                            services
                                .library
                                .views()
                                .composer_detail_key_at(&person_id, parts, position)
                                .await
                        }
                    },
                )
            }
            bae_views::person_page::PersonSectionKind::Members
            | bae_views::person_page::PersonSectionKind::MemberOf => {
                let side = membership_side(&kind);
                let (key_side, position_side) = (side, side);
                list_reads(
                    self,
                    move |services, window| {
                        services.subscribe_person_member_window(&window_id, side, window)
                    },
                    move |services, key| {
                        services.subscribe_person_member_position(&position_id, position_side, key)
                    },
                    move |services, position| {
                        let person_id = person_id.clone();
                        async move {
                            services
                                .library
                                .views()
                                .person_member_key_at(&person_id, key_side, position)
                                .await
                        }
                    },
                )
            }
            _ => list_reads(
                self,
                move |services, window| {
                    services.subscribe_person_album_window(&window_id, &window_kind, window)
                },
                move |services, key| {
                    services.subscribe_person_album_position(&position_id, &position_kind, key)
                },
                move |services, position| {
                    let (person_id, kind) = (person_id.clone(), kind.clone());
                    async move {
                        services
                            .library
                            .views()
                            .person_album_key_at(&person_id, &kind, position)
                            .await
                    }
                },
            ),
        }
    }

    /// The reads of the artists the picker's `query` finds; a blank text
    /// (`None`) finds none.
    pub fn artist_search_list(&self, query: Option<bae_views::LibrarySearchQuery>) -> ListReads {
        self.artist_search_reads(
            query.map(bae_views::ArtistSearchRequest::finding),
            bae_views::artist_search::resolve_artist_search_window,
        )
    }

    /// The reads of the people a merge's finder finds for `query`, everyone
    /// but `person_id`, each with the sections of their page; a blank text
    /// (`None`) finds none.
    pub fn person_merge_list(
        &self,
        person_id: String,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> ListReads {
        self.artist_search_reads(
            query.map(|query| bae_views::ArtistSearchRequest { query, excluding: Some(person_id) }),
            bae_views::person_merge::resolve_person_merge_window,
        )
    }

    /// The reads of the artists `request` finds, each window's rows as
    /// `resolve` shows them.
    fn artist_search_reads(
        &self,
        request: Option<bae_views::ArtistSearchRequest>,
        resolve: fn(
            bae_store::list_windows::WindowRead<bae_views::DbArtistSearchRow>,
        ) -> bae_views::ListWindowValue,
    ) -> ListReads {
        let (window_request, position_request) = (request.clone(), request.clone());
        list_reads(
            self,
            move |services, window| {
                list_window(
                    &services.library.manager(),
                    services
                        .library
                        .views()
                        .subscribe_artist_search_window(window_request.clone(), window),
                    resolve,
                )
            },
            move |services, key| {
                services.subscribe_artist_search_position(position_request.clone(), key)
            },
            move |services, position| {
                let request = request.clone();
                async move { services.library.views().artist_search_key_at(request, position).await }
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
        sort: &[bae_views::AlbumSortCriterion],
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_album_page(sort, page))
    }

    /// One page of the composer list under `sort`.
    pub fn subscribe_composer_page(
        &self,
        sort: &[bae_views::ComposerSortCriterion],
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_composer_page(sort, page))
    }

    /// One page of the rows of `person_id`'s composer page.
    pub fn subscribe_composer_page_rows(
        &self,
        person_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(
            self.library.views().subscribe_composer_detail_page(person_id, page),
        )
    }

    /// The sections the page of `person_id` has, each with its count and how
    /// many of its tiles or rows the page shows, for a page that fits
    /// `tiles_per_row` tiles in a row.
    pub fn subscribe_person_sections(
        &self,
        person_id: &str,
        tiles_per_row: u64,
    ) -> bae_store::live_query::LiveValues<Vec<bae_views::person_page::PersonSection>> {
        let manager = &self.library.manager();
        manager.values_until_closed(
            self.library.views().subscribe_person_sections(person_id, tiles_per_row),
        )
    }

    /// The pictures kept for the person `person_id`, in the order they were kept.
    pub fn subscribe_person_pictures(
        &self,
        person_id: &str,
    ) -> bae_store::live_query::LiveValues<bae_views::person_page::KeptPersonPictures> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_person_pictures(person_id))
    }

    /// The picture `picture_id` kept for the person `person_id`; none once the
    /// person keeps no such picture.
    pub fn subscribe_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> bae_store::live_query::LiveValues<Option<bae_records::records::person_pictures::KeptPicture>>
    {
        let manager = &self.library.manager();
        manager.values_until_closed(
            self.library.views().subscribe_person_picture(person_id, picture_id),
        )
    }

    /// Whether the library keeps a copy of the source picture at `url` for the
    /// person `person_id`.
    pub fn subscribe_source_picture_kept(
        &self,
        person_id: &str,
        url: &str,
    ) -> bae_store::live_query::LiveValues<bool> {
        let manager = &self.library.manager();
        manager
            .values_until_closed(self.library.views().subscribe_source_picture_kept(person_id, url))
    }

    /// The bio and links the page of `person_id` shows for a device set to
    /// the language `device_language`, a language tag.
    pub fn subscribe_person_shown_text(
        &self,
        person_id: &str,
        device_language: &str,
    ) -> Result<
        bae_store::live_query::LiveValues<bae_views::person_page::PersonShownText>,
        bae_util::name_key::InvalidLanguage,
    > {
        let manager = &self.library.manager();
        Ok(manager.values_until_closed(
            self.library.views().subscribe_person_shown_text(person_id, device_language)?,
        ))
    }

    /// One page of the album `album_id`'s tracks.
    pub fn subscribe_album_track_page(
        &self,
        album_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_album_track_page(album_id, page))
    }

    /// One page of the work `work_id`'s children.
    pub fn subscribe_work_child_page(
        &self,
        work_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_work_child_page(work_id, page))
    }

    /// One page of the albums library search's `query` lists; no query
    /// (`None`) lists none.
    pub fn subscribe_search_album_page(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<bae_views::ListRows> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_search_album_page(query, page))
    }

    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen: the view runs as a task of the library's, and the screen holds
    /// the handle it returns. The view ends when the handle is cancelled or
    /// dropped, or the library closes; its handle then answers that it was
    /// cancelled. A library that has closed starts no view, and a view whose
    /// task panics ends, the panic reported as a bug.
    pub fn open_list_view(
        &self,
        reads: ListReads,
        visible: bae_views::list_view::Visible,
    ) -> bae_views::list_view::ListViewHandle {
        let stop = bae_library::CancellationToken::new();
        let (handle, run) = bae_views::list_view::ListView::open(reads, visible, stop.clone());
        let on_panic = {
            let stop = stop.clone();
            move |_reported: bae_util::task_failure::Bug| stop.cancel()
        };
        // The only failure is a library that has closed, which starts
        // nothing.
        if self.library.manager().spawn_stoppable_task("list view", stop, run, on_panic).is_err() {
            handle.cancel();
        }
        handle
    }
}

/// The reads one list's view opens: `window` opens its live window, from
/// `services`; `position` opens the live position of a key; and `key_at`
/// reads the key at a position once.
pub(super) fn list_reads<KeyAt>(
    services: &AppServices,
    window: impl Fn(&AppServices, ListWindow) -> bae_views::LiveListWindow + Send + Sync + 'static,
    position: impl Fn(&AppServices, OrderKey) -> bae_views::LiveListPosition + Send + Sync + 'static,
    key_at: impl Fn(AppServices, u64) -> KeyAt + Send + Sync + 'static,
) -> ListReads
where
    KeyAt: Future<Output = Result<Option<OrderKey>, DbError>> + Send + 'static,
{
    let (for_window, for_position, for_key) =
        (services.clone(), services.clone(), services.clone());
    ListReads {
        window: Box::new(move |request| window(&for_window, request)),
        position: Box::new(move |key| position(&for_position, key)),
        key_at: Box::new(move |at| {
            let read = key_at(for_key.clone(), at);
            Box::pin(
                async move { read.await.map_err(bae_store::live_query::LiveQueryError::Query) },
            )
        }),
    }
}

impl AppServices {
    /// One window of the album grid under `sort`, flat or grouped by artist.
    pub fn subscribe_album_window(
        &self,
        sort: &[bae_views::AlbumSortCriterion],
        group_by_artist: bool,
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_album_window(sort, group_by_artist, window),
            bae_views::album::resolve_album_window,
        )
    }

    /// How many rows the album grid has, and how many albums: the first
    /// value at once, then one each time a write moves either.
    pub fn subscribe_album_count(
        &self,
        group_by_artist: bool,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        self.library.manager().values_until_closed(
            self.library.views().subscribe_album_count(group_by_artist).process(|counts| {
                Ok(bae_views::ListCount {
                    rows: counts.rows,
                    items: counts.albums,
                    extra: bae_views::ListCountExtra::AlbumGrid {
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
        sort: &[bae_views::AlbumSortCriterion],
        group_by_artist: bool,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_album_position(sort, group_by_artist, key),
        )
    }

    /// One window of the artist list under `sort`.
    pub fn subscribe_artist_window(
        &self,
        sort: &[bae_views::ArtistSortCriterion],
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_artist_window(sort, window),
            bae_views::artist::resolve_artist_window,
        )
    }

    /// How many artists the list has.
    pub fn subscribe_artist_count(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(&self.library.manager(), self.library.views().subscribe_artist_count())
    }

    /// How many artists come before the row at `key`.
    pub fn subscribe_artist_position(
        &self,
        sort: &[bae_views::ArtistSortCriterion],
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_artist_position(sort, key),
        )
    }

    /// One window of the composer list under `sort`.
    pub fn subscribe_composer_window(
        &self,
        sort: &[bae_views::ComposerSortCriterion],
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_composer_window(sort, window),
            bae_views::composer::resolve_composer_window,
        )
    }

    /// How many composers the list has.
    pub fn subscribe_composer_count(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(&self.library.manager(), self.library.views().subscribe_composer_count())
    }

    /// How many composers come before the row at `key`.
    pub fn subscribe_composer_position(
        &self,
        sort: &[bae_views::ComposerSortCriterion],
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_composer_position(sort, key),
        )
    }

    /// One window of `person_id`'s composer page.
    pub fn subscribe_composer_page_window(
        &self,
        person_id: &str,
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_composer_detail_window(person_id, window),
            bae_views::composer_detail::resolve_composer_detail_window,
        )
    }

    /// How many rows `person_id`'s composer page holds.
    pub fn subscribe_composer_page_count(
        &self,
        person_id: &str,
        parts: bae_views::composer_detail::PageParts,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(
            &self.library.manager(),
            self.library.views().subscribe_composer_detail_count(person_id, parts),
        )
    }

    /// How many rows of `person_id`'s composer page come before the row at
    /// `key`.
    pub fn subscribe_composer_page_position(
        &self,
        person_id: &str,
        parts: bae_views::composer_detail::PageParts,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_composer_detail_position(person_id, parts, key),
        )
    }

    /// One window of a section of the person `person_id`'s page.
    pub fn subscribe_person_album_window(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_person_album_window(person_id, kind, window),
            bae_views::person_page::resolve_person_album_window,
        )
    }

    /// One window of the *Works* section of the person `person_id`'s page.
    pub fn subscribe_person_works_window(
        &self,
        person_id: &str,
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_person_works_window(person_id, window),
            bae_views::person_page::resolve_person_works_window,
        )
    }

    /// One window of a membership section of the person `person_id`'s page.
    pub fn subscribe_person_member_window(
        &self,
        person_id: &str,
        side: bae_views::person_members::MembershipSide,
        window: bae_store::ListWindow,
    ) -> bae_views::LiveListWindow {
        list_window(
            &self.library.manager(),
            self.library.views().subscribe_person_member_window(person_id, side, window),
            bae_views::person_members::resolve_person_member_window,
        )
    }

    /// How many people come before the row at `key` in a membership section
    /// of the person `person_id`'s page.
    pub fn subscribe_person_member_position(
        &self,
        person_id: &str,
        side: bae_views::person_members::MembershipSide,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_person_member_position(person_id, side, key),
        )
    }

    /// How many albums come before the row at `key` in a section of the
    /// person `person_id`'s page.
    pub fn subscribe_person_album_position(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_person_album_position(person_id, kind, key),
        )
    }

    /// How many rows a section of the person `person_id`'s page lists.
    pub fn subscribe_person_section_count(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        match kind {
            bae_views::person_page::PersonSectionKind::Works => self
                .library
                .manager()
                .values_until_closed(self.library.views().subscribe_person_works_count(person_id)),
            bae_views::person_page::PersonSectionKind::Members
            | bae_views::person_page::PersonSectionKind::MemberOf => list_rows(
                &self.library.manager(),
                self.library
                    .views()
                    .subscribe_person_member_count(person_id, membership_side(kind)),
            ),
            _ => list_rows(
                &self.library.manager(),
                self.library.views().subscribe_person_album_count(person_id, kind),
            ),
        }
    }

    /// How many artists the picker's `query` finds.
    pub fn subscribe_artist_search_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        self.subscribe_artist_request_count(query.map(bae_views::ArtistSearchRequest::finding))
    }

    /// How many people a merge's finder finds for `query`, everyone but
    /// `person_id`.
    pub fn subscribe_person_merge_count(
        &self,
        person_id: String,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        self.subscribe_artist_request_count(
            query.map(|query| bae_views::ArtistSearchRequest { query, excluding: Some(person_id) }),
        )
    }

    /// What merging the people `first` and `second` shows.
    pub fn subscribe_merge_preview(
        &self,
        first: &str,
        second: &str,
    ) -> bae_store::live_query::LiveValues<Option<bae_views::person_merge::MergePreview>> {
        let manager = &self.library.manager();
        manager.values_until_closed(self.library.views().subscribe_merge_preview(first, second))
    }

    fn subscribe_artist_request_count(
        &self,
        request: Option<bae_views::ArtistSearchRequest>,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(
            &self.library.manager(),
            self.library.views().subscribe_artist_search_count(request),
        )
    }

    /// How many of the artists `request` finds come before the row at `key`.
    fn subscribe_artist_search_position(
        &self,
        query: Option<bae_views::ArtistSearchRequest>,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_views::LiveListPosition {
        list_position(
            &self.library.manager(),
            self.library.views().subscribe_artist_search_position(query, key),
        )
    }

    /// How many albums library search's `query` lists; no query (`None`)
    /// lists none.
    pub fn subscribe_search_album_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(&self.library.manager(), self.library.views().subscribe_search_album_count(query))
    }

    /// How many tracks the album `album_id` lists.
    pub fn subscribe_album_track_count(
        &self,
        album_id: &str,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(
            &self.library.manager(),
            self.library.views().subscribe_album_track_count(album_id),
        )
    }

    /// How many children the work `work_id` has.
    pub fn subscribe_work_child_count(
        &self,
        work_id: &str,
    ) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
        list_rows(&self.library.manager(), self.library.views().subscribe_work_child_count(work_id))
    }
}

/// One window of a list, as its first value at once, then one for each
/// write at or before its last row and one each time the list's view moves
/// it.
pub(super) fn list_window<Row: Clone + PartialEq + Send + 'static>(
    manager: &bae_library::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::ListWindow,
        bae_store::WindowRead<Row>,
        bae_store::DbError,
    >,
    resolve: fn(bae_store::WindowRead<Row>) -> bae_views::ListWindowValue,
) -> bae_views::LiveListWindow {
    bae_views::LiveListWindow::new(manager.until_closed(query), move |_read, window| {
        Some(resolve(window))
    })
}

/// How many rows a list has, as its first value at once, then one each
/// time a write moves it.
pub(super) fn list_rows(
    manager: &bae_library::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> bae_store::live_query::LiveValues<bae_views::ListCount> {
    manager.values_until_closed(query.process(|rows| {
        Ok(bae_views::ListCount { rows, items: rows, extra: bae_views::ListCountExtra::None })
    }))
}

/// How many rows of a list come before the row at a key, as one live query
/// whose key the caller changes without a new subscription.
pub(super) fn list_position(
    manager: &bae_library::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::list_windows::OrderKey,
        u64,
        bae_store::DbError,
    >,
) -> bae_views::LiveListPosition {
    bae_views::LiveListPosition::new(manager.until_closed(query), |read, rows_before| {
        Some(bae_views::ListPosition { key: read.request.clone(), rows_before })
    })
}

/// The side of a person's page a membership section lists.
fn membership_side(
    kind: &bae_views::person_page::PersonSectionKind,
) -> bae_views::person_members::MembershipSide {
    match kind {
        bae_views::person_page::PersonSectionKind::MemberOf => {
            bae_views::person_members::MembershipSide::MemberOf
        }
        _ => bae_views::person_members::MembershipSide::Members,
    }
}
