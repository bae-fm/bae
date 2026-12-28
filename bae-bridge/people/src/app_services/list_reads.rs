//! Live list queries for people pages and the artist picker.

use super::PeopleServices;
use crate::lists::{BridgePeopleListCount, ListReads};
use crate::types::BridgeMembershipSection;
use bae_bridge_shared::lists::reads::{list_reads, list_window};
use bae_store::live_query::LiveValues;

impl PeopleServices {
    pub(crate) fn open_list_view<Rows: Clone + PartialEq + Send + Sync + 'static>(
        &self,
        reads: bae_bridge_shared::lists::view::ListReads<Rows>,
        visible: bae_bridge_shared::lists::view::BridgeRowsOnScreen,
    ) -> bae_bridge_shared::lists::view::ListViewHandle<Rows> {
        bae_bridge_shared::lists::reads::open_list_view(self.library.manager(), reads, visible)
    }

    /// The reads of `person_id`'s composer page.
    pub(crate) fn composer_page_list(&self, person_id: String) -> ListReads {
        let window_id = person_id.clone();
        list_reads(
            self,
            move |services, window| services.subscribe_composer_page_window(&window_id, window),
            move |services, position| {
                let person_id = person_id.clone();
                async move {
                    crate::reads::composer_page::composer_page_key_at(
                        services.library.store(),
                        &person_id,
                        position,
                    )
                    .await
                }
            },
        )
    }

    /// The reads of the people of the membership section `section` of the page
    /// of the person `person_id`.
    pub(crate) fn person_member_list(
        &self,
        person_id: String,
        section: BridgeMembershipSection,
    ) -> ListReads {
        let window_id = person_id.clone();
        list_reads(
            self,
            move |services, window| {
                services.subscribe_person_member_window(&window_id, section, window)
            },
            move |services, position| {
                let person_id = person_id.clone();
                async move {
                    crate::reads::person_members::person_member_key_at(
                        services.library.store(),
                        &person_id,
                        section,
                        position,
                    )
                    .await
                }
            },
        )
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
        let window_request = request.clone();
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
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::composer_page::subscribe_composer_page_length(
                self.library.store(),
                person_id,
            ),
        )
    }

    /// One window of a membership section of the person `person_id`'s page.
    pub(crate) fn subscribe_person_member_window(
        &self,
        person_id: &str,
        section: BridgeMembershipSection,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        list_window(
            self.library.manager(),
            crate::reads::person_members::subscribe_person_member_window(
                self.library.store(),
                person_id,
                section,
                window,
            ),
            |crate::reads::person_members::PersonMemberSectionWindow {
                 read,
                 count,
                 discogs_pages,
             }| {
                crate::lists::ListWindowValue::of(read, |rows| {
                    crate::lists::ListRows::PersonMembers { rows, count, discogs_pages }
                })
            },
        )
    }

    /// How many people a membership section of the person `person_id`'s page
    /// lists.
    pub(crate) fn subscribe_person_member_count(
        &self,
        person_id: &str,
        section: BridgeMembershipSection,
    ) -> bae_store::live_query::LiveValues<crate::lists::BridgePeopleListCount> {
        list_rows(
            self.library.manager(),
            crate::reads::person_members::subscribe_person_member_count(
                self.library.store(),
                person_id,
                section,
            ),
        )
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
