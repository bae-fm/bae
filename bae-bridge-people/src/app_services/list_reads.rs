//! Live list queries for people pages and the artist picker.

use super::PeopleServices;
use crate::lists::{BridgePeopleListCount, ListReads};
use bae_bridge_shared::lists::reads::{list_position, list_reads, list_window};
use bae_store::live_query::LiveValues;

impl PeopleServices {
    pub(crate) fn open_list_view(
        &self,
        reads: ListReads,
        visible: bae_bridge_shared::lists::view::Visible,
    ) -> crate::lists::ListViewHandle {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }

    /// The reads of `person_id`'s composer page.
    pub(crate) fn composer_page_list(&self, person_id: String) -> ListReads {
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
    pub(crate) fn person_section_list(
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
    pub(crate) fn artist_search_list(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> ListReads {
        self.artist_search_reads(
            query.map(crate::reads::artist_search::ArtistSearchRequest::finding),
            crate::lists::resolve_artist_search_window,
        )
    }

    /// The reads of the people a merge's finder finds for `query`, everyone
    /// but `person_id`, each with the sections of their page; a blank text
    /// (`None`) finds none.
    pub(crate) fn person_merge_list(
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
    /// One page of the rows of `person_id`'s composer page.
    pub(crate) fn subscribe_composer_page_rows(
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
            .process(|rows| Ok(crate::lists::ListRows::ComposerPage { rows })),
        )
    }

    /// The sections the page of `person_id` has, each with its count and how
    /// many of its tiles or rows the page shows, for a page that fits
    /// `tiles_per_row` tiles in a row.
    pub(crate) fn subscribe_person_sections(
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
    pub(crate) fn subscribe_person_pictures(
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
    pub(crate) fn subscribe_person_picture(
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
    pub(crate) fn subscribe_source_picture_kept(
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
    pub(crate) fn subscribe_person_shown_text(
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

    /// One page of the work `work_id`'s children.
    pub(crate) fn subscribe_work_child_page(
        &self,
        work_id: &str,
        page: bae_store::ListPage,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListRows> {
        let manager = self.library.manager();
        manager.values_until_closed(
            crate::reads::work_page::subscribe_work_child_page(self.library.store(), work_id, page)
                .process(|rows| Ok(crate::lists::ListRows::WorkChildren { rows })),
        )
    }

    /// One window of `person_id`'s composer page.
    pub(crate) fn subscribe_composer_page_window(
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
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| {
                    crate::lists::ListRows::ComposerPage { rows }
                })
            },
        )
    }

    /// How many rows `person_id`'s composer page holds.
    pub(crate) fn subscribe_composer_page_count(
        &self,
        person_id: &str,
        parts: crate::reads::composer_page::PageParts,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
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
    pub(crate) fn subscribe_composer_page_position(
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
    pub(crate) fn subscribe_person_album_window(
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
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| crate::lists::ListRows::Albums {
                    rows,
                })
            },
        )
    }

    /// One window of the *Works* section of the person `person_id`'s page.
    pub(crate) fn subscribe_person_works_window(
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
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| {
                    crate::lists::ListRows::PersonWorks { rows }
                })
            },
        )
    }

    /// One window of a membership section of the person `person_id`'s page.
    pub(crate) fn subscribe_person_member_window(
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
            |read| {
                crate::lists::ListWindowValue::of(read, |rows| {
                    crate::lists::ListRows::PersonMembers { rows }
                })
            },
        )
    }

    /// How many people come before the row at `key` in a membership section
    /// of the person `person_id`'s page.
    pub(crate) fn subscribe_person_member_position(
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
    pub(crate) fn subscribe_person_album_position(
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
    pub(crate) fn subscribe_person_section_count(
        &self,
        person_id: &str,
        kind: &bae_views::person_page::PersonSectionKind,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        match kind {
            bae_views::person_page::PersonSectionKind::Works => {
                self.library.manager().values_until_closed(
                    crate::reads::composer_page::subscribe_composer_page_length(
                        self.library.store(),
                        person_id,
                        crate::reads::composer_page::PageParts::WorksOnly,
                    )
                    .process(|length| {
                        Ok(crate::lists::BridgePeopleListCount {
                            rows: length.rows,
                            items: length.works,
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
    pub(crate) fn subscribe_artist_search_count(
        &self,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        self.subscribe_artist_request_count(
            query.map(crate::reads::artist_search::ArtistSearchRequest::finding),
        )
    }

    /// How many people a merge's finder finds for `query`, everyone but
    /// `person_id`.
    pub(crate) fn subscribe_person_merge_count(
        &self,
        person_id: String,
        query: Option<bae_views::LibrarySearchQuery>,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        self.subscribe_artist_request_count(query.map(|query| {
            crate::reads::artist_search::ArtistSearchRequest { query, excluding: Some(person_id) }
        }))
    }

    /// What merging the people `first` and `second` shows.
    pub(crate) fn subscribe_merge_preview(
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
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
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

    /// How many children the work `work_id` has.
    pub(crate) fn subscribe_work_child_count(
        &self,
        work_id: &str,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::work_page::subscribe_work_child_count(self.library.store(), work_id),
        )
    }
}

fn list_rows(
    manager: &bae_app_base::LibraryManager,
    query: coven::LiveQuery<u64, bae_store::DbError>,
) -> LiveValues<BridgePeopleListCount> {
    bae_bridge_shared::lists::reads::list_row_count(manager, query, |rows, items| {
        BridgePeopleListCount { rows, items }
    })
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
