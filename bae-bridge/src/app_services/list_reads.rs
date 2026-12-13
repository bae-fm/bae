//! The library views' long lists' reads on [`AppServices`], and how every
//! list's reads are built: each list's window, count and position are live
//! reads of their own, and each list's view (`bae_views::list_view`) opens
//! its window and position from the reads its builder gives it. The queue's,
//! the download queue's and the Storage Manager's builders are with their
//! domains' other reads.

use super::*;
use crate::lists::ListReads;
use bae_store::list_windows::OrderKey;
use bae_store::{DbError, ListWindow};
use std::future::Future;

impl AppServices {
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

    /// The reads of `person_id`'s composer page.
    pub fn composer_page_list(&self, person_id: String) -> ListReads {
        let parts = crate::reads::composer_page::PageParts::Whole;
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
                    crate::reads::composer_page::composer_page_key_at(
                        services.library.store(),
                        &person_id,
                        parts,
                        position,
                    )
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
                let parts = crate::reads::composer_page::PageParts::WorksOnly;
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
                            crate::reads::composer_page::composer_page_key_at(
                                services.library.store(),
                                &person_id,
                                parts,
                                position,
                            )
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
                            crate::reads::person_members::person_member_key_at(
                                services.library.store(),
                                &person_id,
                                key_side,
                                position,
                            )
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
                        crate::reads::person_albums::person_album_key_at(
                            services.library.store(),
                            &person_id,
                            &kind,
                            position,
                        )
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
            query.map(crate::reads::artist_search::ArtistSearchRequest::finding),
            crate::lists::resolve_artist_search_window,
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
            query.map(|query| crate::reads::artist_search::ArtistSearchRequest {
                query,
                excluding: Some(person_id),
            }),
            crate::lists::resolve_person_merge_window,
        )
    }

    /// The reads of the artists `request` finds, each window's rows as
    /// `resolve` shows them.
    fn artist_search_reads(
        &self,
        request: Option<crate::reads::artist_search::ArtistSearchRequest>,
        resolve: fn(
            bae_store::list_windows::WindowRead<crate::types::BridgeMergeCandidate>,
        ) -> crate::lists::ListWindowValue,
    ) -> ListReads {
        let (window_request, position_request) = (request.clone(), request.clone());
        list_reads(
            self,
            move |services, window| {
                list_window(
                    services.library.manager(),
                    crate::reads::artist_search::subscribe_artist_search_window(
                        services.library.store(),
                        window_request.clone(),
                        window,
                    ),
                    resolve,
                )
            },
            move |services, key| {
                services.subscribe_artist_search_position(position_request.clone(), key)
            },
            move |services, position| {
                let request = request.clone();
                async move {
                    crate::reads::artist_search::artist_search_key_at(
                        services.library.store(),
                        request,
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

    /// One page of the rows of `person_id`'s composer page.
    pub fn subscribe_composer_page_rows(
        &self,
        person_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::composer_page::subscribe_composer_page(
                self.library.store(),
                person_id,
                page,
            )
            .process(|rows| Ok(crate::lists::ListRows::ComposerPage(rows))),
        )
    }

    /// The sections the page of `person_id` has, each with its count and how
    /// many of its tiles or rows the page shows, for a page that fits
    /// `tiles_per_row` tiles in a row.
    pub fn subscribe_person_sections(
        &self,
        person_id: &str,
        tiles_per_row: u64,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgePersonSections> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::person_page::subscribe_person_sections(
            self.library.store(),
            person_id,
            tiles_per_row,
        ))
    }

    /// The pictures kept for the person `person_id`, in the order they were kept.
    pub fn subscribe_person_pictures(
        &self,
        person_id: &str,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgePersonPictures> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::person_pictures::subscribe_person_pictures(
            self.library.store(),
            person_id,
        ))
    }

    /// The picture `picture_id` kept for the person `person_id`; none once the
    /// person keeps no such picture.
    pub fn subscribe_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgePersonPicture>> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::person_pictures::subscribe_person_picture(
            self.library.store(),
            person_id,
            picture_id,
        ))
    }

    /// Whether the library keeps a copy of the source picture at `url` for the
    /// person `person_id`.
    pub fn subscribe_source_picture_kept(
        &self,
        person_id: &str,
        url: &str,
    ) -> bae_store::live_query::LiveValues<bool> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::person_pictures::subscribe_source_picture_kept(
            self.library.store(),
            person_id,
            url,
        ))
    }

    /// The bio and links the page of `person_id` shows for a device set to
    /// the language `device_language`, a language tag.
    pub fn subscribe_person_shown_text(
        &self,
        person_id: &str,
        device_language: &str,
    ) -> Result<
        bae_store::live_query::LiveValues<crate::types::BridgePersonShownText>,
        bae_util::name_key::InvalidLanguage,
    > {
        let manager = self.library.manager();
        Ok(manager.values_until_closed(crate::reads::person_text::subscribe_person_shown_text(
            self.library.store(),
            person_id,
            device_language,
        )?))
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

    /// One page of the work `work_id`'s children.
    pub fn subscribe_work_child_page(
        &self,
        work_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::work_page::subscribe_work_child_page(self.library.store(), work_id, page)
                .process(|rows| Ok(crate::lists::ListRows::WorkChildren(rows))),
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
        let stop = bae_app_base::CancellationToken::new();
        let (handle, run) =
            bae_bridge_shared::lists::view::ListView::open(reads, visible, stop.clone());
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
    window: impl Fn(&AppServices, ListWindow) -> crate::lists::LiveListWindow + Send + Sync + 'static,
    position: impl Fn(&AppServices, OrderKey) -> bae_bridge_shared::lists::values::LiveListPosition
        + Send
        + Sync
        + 'static,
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

    /// One window of `person_id`'s composer page.
    pub fn subscribe_composer_page_window(
        &self,
        person_id: &str,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::composer_page::subscribe_composer_page_window(
                self.library.store(),
                person_id,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::ComposerPage),
        )
    }

    /// How many rows `person_id`'s composer page holds.
    pub fn subscribe_composer_page_count(
        &self,
        person_id: &str,
        parts: crate::reads::composer_page::PageParts,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::composer_page::subscribe_composer_page_length(
                self.library.store(),
                person_id,
                parts,
            )
            .process(|length| Ok(length.rows)),
        )
    }

    /// How many rows of `person_id`'s composer page come before the row at
    /// `key`.
    pub fn subscribe_composer_page_position(
        &self,
        person_id: &str,
        parts: crate::reads::composer_page::PageParts,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::composer_page::subscribe_composer_page_position(
                self.library.store(),
                person_id,
                parts,
                key,
            ),
        )
    }

    /// One window of a section of the person `person_id`'s page.
    pub fn subscribe_person_album_window(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::person_albums::subscribe_person_album_window(
                self.library.store(),
                person_id,
                kind,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::Albums),
        )
    }

    /// One window of the *Works* section of the person `person_id`'s page.
    pub fn subscribe_person_works_window(
        &self,
        person_id: &str,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::composer_page::subscribe_person_works_window(
                self.library.store(),
                person_id,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::PersonWorks),
        )
    }

    /// One window of a membership section of the person `person_id`'s page.
    pub fn subscribe_person_member_window(
        &self,
        person_id: &str,
        side: crate::reads::person_members::MembershipSide,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::person_members::subscribe_person_member_window(
                self.library.store(),
                person_id,
                side,
                window,
            ),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::PersonMembers),
        )
    }

    /// How many people come before the row at `key` in a membership section
    /// of the person `person_id`'s page.
    pub fn subscribe_person_member_position(
        &self,
        person_id: &str,
        side: crate::reads::person_members::MembershipSide,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::person_members::subscribe_person_member_position(
                self.library.store(),
                person_id,
                side,
                key,
            ),
        )
    }

    /// How many albums come before the row at `key` in a section of the
    /// person `person_id`'s page.
    pub fn subscribe_person_album_position(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::person_albums::subscribe_person_album_position(
                self.library.store(),
                person_id,
                kind,
                key,
            ),
        )
    }

    /// How many rows a section of the person `person_id`'s page lists.
    pub fn subscribe_person_section_count(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        match kind {
            bae_views::person_page::PersonSectionKind::Works => {
                self.library.manager().values_until_closed(
                    crate::reads::composer_page::subscribe_composer_page_length(
                        self.library.store(),
                        person_id,
                        crate::reads::composer_page::PageParts::WorksOnly,
                    )
                    .process(|length| {
                        Ok(crate::lists::ListCount {
                            rows: length.rows,
                            items: length.works,
                            extra: crate::lists::ListCountExtra::None,
                        })
                    }),
                )
            }
            bae_views::person_page::PersonSectionKind::Members
            | bae_views::person_page::PersonSectionKind::MemberOf => list_rows(
                self.library.manager(),
                crate::reads::person_members::subscribe_person_member_count(
                    self.library.store(),
                    person_id,
                    membership_side(kind),
                ),
            ),
            _ => list_rows(
                self.library.manager(),
                crate::reads::person_albums::subscribe_person_album_count(
                    self.library.store(),
                    person_id,
                    kind,
                ),
            ),
        }
    }

    /// How many artists the picker's `query` finds.
    pub fn subscribe_artist_search_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.subscribe_artist_request_count(
            query.map(crate::reads::artist_search::ArtistSearchRequest::finding),
        )
    }

    /// How many people a merge's finder finds for `query`, everyone but
    /// `person_id`.
    pub fn subscribe_person_merge_count(
        &self,
        person_id: String,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        self.subscribe_artist_request_count(query.map(|query| {
            crate::reads::artist_search::ArtistSearchRequest { query, excluding: Some(person_id) }
        }))
    }

    /// What merging the people `first` and `second` shows.
    pub fn subscribe_merge_preview(
        &self,
        first: &str,
        second: &str,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeMergePreview>> {
        let manager = self.library.manager();
        manager.values_until_closed(crate::reads::person_page::subscribe_merge_preview(
            self.library.store(),
            first,
            second,
        ))
    }

    fn subscribe_artist_request_count(
        &self,
        request: Option<crate::reads::artist_search::ArtistSearchRequest>,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::artist_search::subscribe_artist_search_count(
                self.library.store(),
                request,
            ),
        )
    }

    /// How many of the artists `request` finds come before the row at `key`.
    fn subscribe_artist_search_position(
        &self,
        query: Option<crate::reads::artist_search::ArtistSearchRequest>,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        list_position(
            self.library.manager(),
            crate::reads::artist_search::subscribe_artist_search_position(
                self.library.store(),
                query,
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

    /// How many children the work `work_id` has.
    pub fn subscribe_work_child_count(
        &self,
        work_id: &str,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::work_page::subscribe_work_child_count(self.library.store(), work_id),
        )
    }
}

/// One window of a list, as its first value at once, then one for each
/// write at or before its last row and one each time the list's view moves
/// it.
pub(super) fn list_window<Row: Clone + PartialEq + Send + 'static>(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::ListWindow,
        bae_store::WindowRead<Row>,
        bae_store::DbError,
    >,
    resolve: fn(bae_store::WindowRead<Row>) -> crate::lists::ListWindowValue,
) -> crate::lists::LiveListWindow {
    crate::lists::LiveListWindow::new(manager.until_closed(query), move |_read, window| {
        Some(resolve(window))
    })
}

/// How many rows a list has, as its first value at once, then one each
/// time a write moves it.
pub(super) fn list_rows(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
    manager.values_until_closed(query.process(|rows| {
        Ok(crate::lists::ListCount { rows, items: rows, extra: crate::lists::ListCountExtra::None })
    }))
}

/// How many rows of a list come before the row at a key, as one live query
/// whose key the caller changes without a new subscription.
pub(super) fn list_position(
    manager: &bae_app_base::LibraryManager,
    query: coven::ReconfigurableLiveQuery<
        bae_store::list_windows::OrderKey,
        u64,
        bae_store::DbError,
    >,
) -> bae_bridge_shared::lists::values::LiveListPosition {
    bae_bridge_shared::lists::values::LiveListPosition::new(
        manager.until_closed(query),
        |read, rows_before| {
            Some(bae_bridge_shared::lists::values::ListPosition {
                key: read.request.clone(),
                rows_before,
            })
        },
    )
}

/// The side of a person's page a membership section lists.
fn membership_side(
    kind: &bae_views::person_page::PersonSectionKind,
) -> crate::reads::person_members::MembershipSide {
    match kind {
        bae_views::person_page::PersonSectionKind::MemberOf => {
            crate::reads::person_members::MembershipSide::MemberOf
        }
        _ => crate::reads::person_members::MembershipSide::Members,
    }
}
