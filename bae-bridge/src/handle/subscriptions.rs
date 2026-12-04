//! `AppHandle`'s calls that open a screen's live read of the library: each
//! hands back a pull object built in [`crate::screens`], over the services'
//! subscription.

use std::sync::Arc;

use crate::BridgePhoneReleaseFilter;

use super::*;

#[uniffi::export]
impl AppHandle {
    /// Read `list` through its view, which keeps one live window of the list
    /// around the rows from position `first` to position `last` on screen,
    /// and moves it as the screen reports other rows. Fails for a list whose
    /// request names a person by an id that is no member id.
    pub fn subscribe_list_view(
        &self,
        list: BridgeList,
        first: u64,
        last: u64,
    ) -> Result<Arc<crate::ListViewSubscription>, BridgeError> {
        let services = &self.services;
        let reads = match list {
            BridgeList::AlbumGrid { sort, group_by_artist } => {
                services.album_list(BridgeList::album_sort(sort), group_by_artist)
            }
            BridgeList::Artists { sort } => services.artist_list(BridgeList::artist_sort(sort)),
            BridgeList::Composers { sort } => {
                services.composer_list(BridgeList::composer_sort(sort))
            }
            BridgeList::ComposerPage { artist_id } => services.composer_page_list(artist_id),
            BridgeList::PersonSection { artist_id, section } => {
                services.person_section_list(artist_id, section.into_core()?)
            }
            BridgeList::Downloads => services.download_list(),
            BridgeList::Upcoming { shuffled } => services.upcoming_list(shuffled),
            BridgeList::Storage { sort, filter, search } => {
                services.storage_list(sort.into_core(), filter.into_core(), search)
            }
            BridgeList::ArtistSearch { text } => {
                services.artist_search_list(BridgeList::search_query(&text))
            }
            BridgeList::ArtistMerge { artist_id, text } => {
                services.artist_merge_list(artist_id, BridgeList::search_query(&text))
            }
            BridgeList::PersonMerge { artist_id, text } => {
                services.person_merge_list(artist_id, BridgeList::search_query(&text))
            }
            BridgeList::History { person } => {
                services.history_list(BridgeList::history_filter(person)?)
            }
        };
        Ok(crate::screens::list_view(
            services.open_list_view(reads, bae_views::list_view::Visible::new(first, last)),
            self.runtime.clone(),
        ))
    }

    /// Read live the `limit` rows of `list` from position `offset`: core reads
    /// the key of the row at `offset` once, then follows at most `limit` rows
    /// from that key, none for a page past the list's end, again after each
    /// write that changes them.
    pub fn subscribe_list_page(
        &self,
        list: BridgePagedList,
        offset: u64,
        limit: u64,
    ) -> Arc<crate::ListPageSubscription> {
        let services = &self.services;
        let page = bae_store::ListPage { offset, limit };
        let live = match list {
            BridgePagedList::AlbumGrid { sort } => {
                services.subscribe_album_page(&BridgeList::album_sort(sort), page)
            }
            BridgePagedList::Composers { sort } => {
                services.subscribe_composer_page(&BridgeList::composer_sort(sort), page)
            }
            BridgePagedList::ComposerPage { artist_id } => {
                services.subscribe_composer_page_rows(&artist_id, page)
            }
            BridgePagedList::AlbumTracks { album_id } => {
                services.subscribe_album_track_page(&album_id, page)
            }
            BridgePagedList::WorkChildren { work_id } => {
                services.subscribe_work_child_page(&work_id, page)
            }
            BridgePagedList::SearchAlbums { query } => {
                services.subscribe_search_album_page(BridgeList::search_query(&query), page)
            }
        };
        crate::screens::list_page(live, self.runtime.clone())
    }

    /// The sections the page of the person `artist_id` has, with their counts
    /// and how many of their tiles or rows the page shows, for a page that
    /// fits `tiles_per_row` tiles in a row.
    pub fn subscribe_person_sections(
        &self,
        artist_id: String,
        tiles_per_row: u64,
    ) -> Arc<crate::PersonSectionsSubscription> {
        crate::screens::person_sections(
            self.services.subscribe_person_sections(&artist_id, tiles_per_row),
            self.runtime.clone(),
        )
    }

    /// The pictures kept for the person `artist_id`.
    pub fn subscribe_person_pictures(
        &self,
        artist_id: String,
    ) -> Arc<crate::PersonPicturesSubscription> {
        crate::screens::person_pictures(
            self.services.subscribe_person_pictures(&artist_id),
            self.runtime.clone(),
        )
    }

    /// Whether the library keeps a copy of the source picture at `url` for the
    /// person `artist_id`.
    pub fn subscribe_source_picture_kept(
        &self,
        artist_id: String,
        url: String,
    ) -> Arc<crate::SourcePictureKeptSubscription> {
        crate::screens::source_picture_kept(
            self.services.subscribe_source_picture_kept(&artist_id, &url),
            self.runtime.clone(),
        )
    }

    /// What merging the people `first_id` and `second_id` shows before
    /// anything merges.
    pub fn subscribe_merge_preview(
        &self,
        first_id: String,
        second_id: String,
    ) -> Arc<crate::MergePreviewSubscription> {
        crate::screens::merge_preview(
            self.services.subscribe_merge_preview(&first_id, &second_id),
            self.runtime.clone(),
        )
    }

    /// The bio and links the page of the person `artist_id` shows for a
    /// device set to the language `device_language`, a language tag. Fails
    /// for a tag that is no language.
    pub fn subscribe_person_shown_text(
        &self,
        artist_id: String,
        device_language: String,
    ) -> Result<Arc<crate::PersonShownTextSubscription>, BridgeError> {
        Ok(crate::screens::person_shown_text(
            self.services.subscribe_person_shown_text(&artist_id, &device_language).map_err(
                |error| BridgeError::diagnostic(crate::types::BridgeErrorCategory::Config, error),
            )?,
            self.runtime.clone(),
        ))
    }

    /// The text the person editor's fields show, nothing until `set_id` names
    /// the person and the library language.
    pub fn subscribe_person_edit_text(&self) -> Arc<crate::PersonEditTextSubscription> {
        crate::screens::person_edit_text(
            self.services.subscribe_person_edit_text(),
            self.runtime.clone(),
        )
    }

    /// The person page's header read, showing nothing until `set_id`.
    pub fn subscribe_person_head(&self) -> Arc<crate::PersonHeadSubscription> {
        crate::screens::person_head(self.services.subscribe_person_head(), self.runtime.clone())
    }

    /// Read live how many rows the paged list `list` has, with the values its
    /// count carries (`BridgeListCountExtra`).
    pub fn subscribe_list_page_count(
        &self,
        list: BridgePagedList,
    ) -> Arc<crate::ListCountSubscription> {
        let services = &self.services;
        let live = match list {
            BridgePagedList::AlbumGrid { .. } => services.subscribe_album_count(false),
            BridgePagedList::Composers { .. } => services.subscribe_composer_count(),
            BridgePagedList::ComposerPage { artist_id } => services.subscribe_composer_page_count(
                &artist_id,
                bae_views::composer_detail::PageParts::Whole,
            ),
            BridgePagedList::AlbumTracks { album_id } => {
                services.subscribe_album_track_count(&album_id)
            }
            BridgePagedList::WorkChildren { work_id } => {
                services.subscribe_work_child_count(&work_id)
            }
            BridgePagedList::SearchAlbums { query } => {
                services.subscribe_search_album_count(BridgeList::search_query(&query))
            }
        };
        crate::screens::list_count(live, self.runtime.clone())
    }

    /// Read live how many rows `list` has, with the values its count carries
    /// (`BridgeListCountExtra`). Fails for a list whose request names a
    /// person by an id that is no member id.
    pub fn subscribe_list_count(
        &self,
        list: BridgeList,
    ) -> Result<Arc<crate::ListCountSubscription>, BridgeError> {
        let live = match list {
            BridgeList::AlbumGrid { group_by_artist, .. } => {
                self.services.subscribe_album_count(group_by_artist)
            }
            BridgeList::Artists { .. } => self.services.subscribe_artist_count(),
            BridgeList::Composers { .. } => self.services.subscribe_composer_count(),
            BridgeList::ComposerPage { artist_id } => self.services.subscribe_composer_page_count(
                &artist_id,
                bae_views::composer_detail::PageParts::Whole,
            ),
            BridgeList::PersonSection { artist_id, section } => {
                self.services.subscribe_person_section_count(&artist_id, &section.into_core()?)
            }
            BridgeList::Downloads => self.services.subscribe_download_count(),
            BridgeList::Upcoming { shuffled } => self.services.subscribe_upcoming_count(shuffled),
            BridgeList::Storage { filter, search, .. } => {
                self.services.subscribe_storage_count(filter.into_core(), &search)
            }
            BridgeList::ArtistSearch { text } => {
                self.services.subscribe_artist_search_count(BridgeList::search_query(&text))
            }
            BridgeList::ArtistMerge { artist_id, text } => self
                .services
                .subscribe_artist_merge_count(artist_id, BridgeList::search_query(&text)),
            BridgeList::PersonMerge { artist_id, text } => self
                .services
                .subscribe_artist_merge_count(artist_id, BridgeList::search_query(&text)),
            BridgeList::History { person } => {
                self.services.subscribe_history_count(BridgeList::history_filter(person)?)
            }
        };
        Ok(crate::screens::list_count(live, self.runtime.clone()))
    }

    /// The artist sections of the album grid grouped by artist under
    /// `sort_criteria`.
    pub fn subscribe_album_sections(
        &self,
        sort_criteria: Vec<BridgeSortCriterion>,
    ) -> Arc<crate::AlbumSectionsSubscription> {
        let sort: Vec<_> = sort_criteria.into_iter().map(BridgeSortCriterion::into_core).collect();
        crate::screens::album_sections(
            self.services.subscribe_album_sections(&sort),
            self.runtime.clone(),
        )
    }

    /// Where `album_id`'s card is in the album grid under `sort_criteria`,
    /// read live: its card in the group of the artist `section_id` when that
    /// group holds one, else its first card, again after each write that
    /// moves it.
    pub fn subscribe_album_place(
        &self,
        sort_criteria: Vec<BridgeSortCriterion>,
        album_id: String,
        group_by_artist: bool,
        section_id: Option<String>,
    ) -> Arc<crate::AlbumPlaceSubscription> {
        let sort: Vec<_> = sort_criteria.into_iter().map(BridgeSortCriterion::into_core).collect();
        crate::screens::album_place(
            self.services.subscribe_album_place(
                &sort,
                &album_id,
                group_by_artist,
                section_id.as_deref(),
            ),
            self.runtime.clone(),
        )
    }

    /// A read of the album grid's selection that reads no albums until
    /// `set_albums`.
    pub fn subscribe_album_selection(&self) -> Arc<crate::AlbumSelectionSubscription> {
        crate::screens::album_selection(
            self.services.subscribe_album_selection(),
            self.runtime.clone(),
        )
    }

    /// A live library search with no query until `set_query`.
    pub fn subscribe_library_search(&self) -> Arc<crate::LibrarySearchSubscription> {
        crate::screens::library_search(
            self.services.subscribe_library_search(),
            self.runtime.clone(),
        )
    }

    /// The album detail view's read, showing nothing until `set_id`.
    pub fn subscribe_album_detail(&self) -> Arc<crate::AlbumDetailSubscription> {
        crate::screens::album_detail(self.services.subscribe_album_detail(), self.runtime.clone())
    }

    /// The release detail view's read, showing nothing until `set_id`.
    pub fn subscribe_release_detail(&self) -> Arc<crate::ReleaseDetailSubscription> {
        crate::screens::release_detail(
            self.services.subscribe_release_detail(),
            self.runtime.clone(),
        )
    }

    /// An album's Details read, showing nothing until `set_id` names a release.
    pub fn subscribe_release_details(&self) -> Arc<crate::ReleaseDetailsSubscription> {
        crate::screens::release_details(
            self.services.subscribe_release_details(),
            self.runtime.clone(),
        )
    }

    /// A track's Credits read, showing nothing until `set_id` names a track.
    pub fn subscribe_track_credits(&self) -> Arc<crate::TrackCreditsSubscription> {
        crate::screens::track_credits(self.services.subscribe_track_credits(), self.runtime.clone())
    }

    /// The artist detail view's read, showing nothing until `set_id`.
    pub fn subscribe_playlist_detail(&self) -> Arc<crate::PlaylistDetailSubscription> {
        crate::screens::playlist_detail(
            self.services.subscribe_playlist_detail(),
            self.runtime.clone(),
        )
    }

    pub fn subscribe_artist_detail(&self) -> Arc<crate::ArtistDetailSubscription> {
        crate::screens::artist_detail(self.services.subscribe_artist_detail(), self.runtime.clone())
    }

    /// The composer detail view's read, showing nothing until `set_id`.
    pub fn subscribe_composer_detail(&self) -> Arc<crate::ComposerDetailSubscription> {
        crate::screens::composer_detail(
            self.services.subscribe_composer_detail(),
            self.runtime.clone(),
        )
    }

    /// The work detail view's read, showing nothing until `set_id`.
    pub fn subscribe_work_detail(&self) -> Arc<crate::WorkDetailSubscription> {
        crate::screens::work_detail(self.services.subscribe_work_detail(), self.runtime.clone())
    }

    /// Read live the rows of the selected releases that the Storage Manager
    /// list holds under `filter` and `search`, and the storage actions all of
    /// them allow. The read has no selection until `set_selected` names one.
    pub fn subscribe_storage_selection(
        &self,
        filter: BridgeStorageFilter,
        search: String,
    ) -> Arc<crate::StorageSelectionSubscription> {
        crate::screens::storage_selection(
            self.services.subscribe_storage_selection(filter.into_core(), &search),
            self.runtime.clone(),
        )
    }

    /// The releases of the phones' Releases page under `filter`, by album
    /// title.
    pub fn subscribe_phone_releases(
        &self,
        filter: BridgePhoneReleaseFilter,
    ) -> Arc<crate::PhoneReleasesSubscription> {
        crate::screens::phone_releases(
            self.services.subscribe_phone_releases(filter.into_core()),
            self.runtime.clone(),
        )
    }

    /// How many releases the phones' Releases page shows under `filter` and
    /// their files' total size.
    pub fn subscribe_phone_release_counts(
        &self,
        filter: BridgePhoneReleaseFilter,
    ) -> Arc<crate::PhoneReleaseCountsSubscription> {
        crate::screens::phone_release_counts(
            self.services.subscribe_phone_release_counts(filter.into_core()),
            self.runtime.clone(),
        )
    }

    /// The transfer queues holding work, as the Storage Manager shows them.
    pub fn subscribe_storage_queues(&self) -> Arc<crate::StorageQueuesSubscription> {
        crate::screens::storage_queues(
            self.services.subscribe_storage_queues(),
            self.runtime.clone(),
        )
    }

    /// A release's pictures grouped by source, showing nothing until
    /// `set_release` names a release.
    pub fn subscribe_release_gallery(&self) -> Arc<crate::ReleaseGallerySubscription> {
        crate::screens::release_gallery(
            self.services.subscribe_release_gallery(),
            self.runtime.clone(),
        )
    }
}

#[cfg(desktop)]
#[uniffi::export]
impl AppHandle {
    /// An import candidate's detail, showing nothing until `set_id`.
    pub fn subscribe_import_candidate(&self) -> Arc<crate::ImportCandidateSubscription> {
        crate::screens::import_candidate(
            self.services.subscribe_import_candidate(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's detail, showing nothing until `set_id`.
    pub fn subscribe_invalid_candidate(&self) -> Arc<crate::InvalidCandidateSubscription> {
        crate::screens::invalid_candidate(
            self.services.subscribe_invalid_candidate(),
            self.runtime.clone(),
        )
    }
}

// Gated on the target, as the export queue the inspector's transfers include
// is, and as the file table's read is.
#[cfg(desktop)]
#[uniffi::export]
impl AppHandle {
    /// The Storage Manager inspector's read of one release, showing nothing
    /// until `set_id`.
    pub fn subscribe_storage_inspector(&self) -> Arc<crate::StorageInspectorSubscription> {
        crate::screens::storage_inspector(
            self.services.subscribe_storage_inspector(),
            self.runtime.clone(),
        )
    }

    /// The Storage Manager inspector's read of one release file, for its
    /// file details, showing nothing until `set_id`.
    pub fn subscribe_storage_file(&self) -> Arc<crate::StorageFileSubscription> {
        crate::screens::storage_file(self.services.subscribe_storage_file(), self.runtime.clone())
    }

    /// The covers a library release's picker shows, showing nothing until
    /// `set_request` names a release.
    pub fn subscribe_cover_gallery(&self) -> Arc<crate::CoverGallerySubscription> {
        crate::screens::cover_gallery(self.services.subscribe_cover_gallery(), self.runtime.clone())
    }

    /// The images the lightbox of a candidate's folder shows, showing
    /// nothing until `set_request` names a candidate.
    pub fn subscribe_folder_images(&self) -> Arc<crate::FolderImagesSubscription> {
        crate::screens::folder_images(self.services.subscribe_folder_images(), self.runtime.clone())
    }

    /// A release's files in the Storage sheet's order, showing nothing until
    /// `set_request` names a release.
    pub fn subscribe_release_files(&self) -> Arc<crate::ReleaseFilesSubscription> {
        crate::screens::release_files(self.services.subscribe_release_files(), self.runtime.clone())
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod artist_search_tests;

#[cfg(test)]
#[path = "library_search_tests.rs"]
mod library_search_tests;
