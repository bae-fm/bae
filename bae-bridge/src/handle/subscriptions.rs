//! `AppHandle`'s calls that open a screen's live read of the library: each
//! hands back a pull object built in [`crate::screens`], over the services'
//! subscription.

use std::sync::Arc;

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
                services.album_list(sort, group_by_artist)
            }
            BridgeList::Artists { sort } => services.artist_list(sort),
            BridgeList::Composers { sort } => services.composer_list(sort),
            BridgeList::ComposerPage { person_id } => services.composer_page_list(person_id),
            BridgeList::PersonSection { person_id, section } => {
                services.person_section_list(person_id, section.into_core()?)
            }
            BridgeList::Downloads => services.download_list(),
            BridgeList::Upcoming { shuffled } => services.upcoming_list(shuffled),
            BridgeList::Storage { sort, filter, search } => {
                services.storage_list(sort, filter, search)
            }
            BridgeList::PhoneReleases { filter } => services.phone_release_list(filter),
            BridgeList::ArtistSearch { text } => {
                services.artist_search_list(BridgeList::search_query(&text))
            }
            BridgeList::PersonMerge { person_id, text } => {
                services.person_merge_list(person_id, BridgeList::search_query(&text))
            }
            BridgeList::History { member } => {
                services.history_list(BridgeList::history_filter(member)?)
            }
        };
        Ok(crate::screens::list_view(
            services
                .open_list_view(reads, bae_bridge_shared::lists::view::Visible::new(first, last)),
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
            BridgePagedList::AlbumGrid { sort } => services.subscribe_album_page(&sort, page),
            BridgePagedList::Composers { sort } => services.subscribe_composer_page(&sort, page),
            BridgePagedList::ComposerPage { person_id } => {
                services.subscribe_composer_page_rows(&person_id, page)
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

    /// The sections the page of the person `person_id` has, with their counts
    /// and how many of their tiles or rows the page shows, for a page that
    /// fits `tiles_per_row` tiles in a row.
    pub fn subscribe_person_sections(
        &self,
        person_id: String,
        tiles_per_row: u64,
    ) -> Arc<crate::PersonSectionsSubscription> {
        crate::screens::person_sections(
            self.services.subscribe_person_sections(&person_id, tiles_per_row),
            self.runtime.clone(),
        )
    }

    /// The pictures kept for the person `person_id`.
    pub fn subscribe_person_pictures(
        &self,
        person_id: String,
    ) -> Arc<crate::PersonPicturesSubscription> {
        crate::screens::person_pictures(
            self.services.subscribe_person_pictures(&person_id),
            self.runtime.clone(),
        )
    }

    /// The picture `picture_id` kept for the person `person_id`.
    pub fn subscribe_person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Arc<crate::PersonPictureSubscription> {
        crate::screens::person_picture(
            self.services.subscribe_person_picture(&person_id, &picture_id),
            self.runtime.clone(),
        )
    }

    /// Whether the library keeps a copy of the source picture at `url` for the
    /// person `person_id`.
    pub fn subscribe_source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Arc<crate::SourcePictureKeptSubscription> {
        crate::screens::source_picture_kept(
            self.services.subscribe_source_picture_kept(&person_id, &url),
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

    /// The bio and links the page of the person `person_id` shows for a
    /// device set to the language `device_language`, a language tag. Fails
    /// for a tag that is no language.
    pub fn subscribe_person_shown_text(
        &self,
        person_id: String,
        device_language: String,
    ) -> Result<Arc<crate::PersonShownTextSubscription>, BridgeError> {
        Ok(crate::screens::person_shown_text(
            self.services.subscribe_person_shown_text(&person_id, &device_language).map_err(
                |error| {
                    BridgeError::diagnostic(bae_bridge_shared::BridgeErrorCategory::Config, error)
                },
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
            BridgePagedList::ComposerPage { person_id } => services.subscribe_composer_page_count(
                &person_id,
                crate::reads::composer_page::PageParts::Whole,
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
            BridgeList::ComposerPage { person_id } => self.services.subscribe_composer_page_count(
                &person_id,
                crate::reads::composer_page::PageParts::Whole,
            ),
            BridgeList::PersonSection { person_id, section } => {
                self.services.subscribe_person_section_count(&person_id, &section.into_core()?)
            }
            BridgeList::Downloads => self.services.subscribe_download_count(),
            BridgeList::Upcoming { shuffled } => self.services.subscribe_upcoming_count(shuffled),
            BridgeList::Storage { filter, search, .. } => {
                self.services.subscribe_storage_count(filter, &search)
            }
            BridgeList::PhoneReleases { filter } => {
                self.services.subscribe_phone_release_count(filter)
            }
            BridgeList::ArtistSearch { text } => {
                self.services.subscribe_artist_search_count(BridgeList::search_query(&text))
            }
            BridgeList::PersonMerge { person_id, text } => self
                .services
                .subscribe_person_merge_count(person_id, BridgeList::search_query(&text)),
            BridgeList::History { member } => {
                self.services.subscribe_history_count(BridgeList::history_filter(member)?)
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
        crate::screens::album_sections(
            self.services.subscribe_album_sections(&sort_criteria),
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
        crate::screens::album_place(
            self.services.subscribe_album_place(
                &sort_criteria,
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

    /// The album page head's read, showing nothing until `set_id`.
    pub fn subscribe_album_head(&self) -> Arc<crate::AlbumHeadSubscription> {
        crate::screens::album_head(self.services.subscribe_album_head(), self.runtime.clone())
    }

    /// The album page's release choices read, showing nothing until
    /// `set_id`.
    pub fn subscribe_album_release_choices(&self) -> Arc<crate::AlbumReleaseChoicesSubscription> {
        crate::screens::album_release_choices(
            self.services.subscribe_album_release_choices(),
            self.runtime.clone(),
        )
    }

    /// The read of the release the album page shows, showing nothing until
    /// `set_id`.
    pub fn subscribe_album_release(&self) -> Arc<crate::AlbumReleaseSubscription> {
        crate::screens::album_release(self.services.subscribe_album_release(), self.runtime.clone())
    }

    /// The album page's track list read, showing nothing until `set_id`.
    pub fn subscribe_album_track_list(&self) -> Arc<crate::AlbumTrackListSubscription> {
        crate::screens::album_track_list(
            self.services.subscribe_album_track_list(),
            self.runtime.clone(),
        )
    }

    /// A release's storage read, for the Mac's Storage sheet and a phone's
    /// album page, showing nothing until `set_id` names a release.
    pub fn subscribe_release_storage_band(&self) -> Arc<crate::ReleaseStorageBandSubscription> {
        crate::screens::release_storage_band(
            self.services.subscribe_release_storage_band(),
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

    /// The playlist page head's read, showing nothing until `set_id`.
    pub fn subscribe_playlist_head(&self) -> Arc<crate::PlaylistHeadSubscription> {
        crate::screens::playlist_head(self.services.subscribe_playlist_head(), self.runtime.clone())
    }

    /// The playlist page entries' read, showing nothing until `set_id`.
    pub fn subscribe_playlist_entries(&self) -> Arc<crate::PlaylistEntriesSubscription> {
        crate::screens::playlist_entries(
            self.services.subscribe_playlist_entries(),
            self.runtime.clone(),
        )
    }

    /// The work page's head read, showing nothing until `set_id`.
    pub fn subscribe_work_head(&self) -> Arc<crate::WorkHeadSubscription> {
        crate::screens::work_head(self.services.subscribe_work_head(), self.runtime.clone())
    }

    /// The work page's parts read, showing nothing until `set_id`.
    pub fn subscribe_work_parts(&self) -> Arc<crate::WorkPartsSubscription> {
        crate::screens::work_parts(self.services.subscribe_work_parts(), self.runtime.clone())
    }

    /// The work page's releases read, showing nothing until `set_id`.
    pub fn subscribe_work_releases(&self) -> Arc<crate::WorkReleasesSubscription> {
        crate::screens::work_releases(self.services.subscribe_work_releases(), self.runtime.clone())
    }

    /// The work page's tracks read, showing nothing until `set_id`.
    pub fn subscribe_work_tracks(&self) -> Arc<crate::WorkTracksSubscription> {
        crate::screens::work_tracks(self.services.subscribe_work_tracks(), self.runtime.clone())
    }

    /// The work page's sections read, showing nothing until `set_id`.
    pub fn subscribe_work_sections(&self) -> Arc<crate::WorkSectionsSubscription> {
        crate::screens::work_sections(self.services.subscribe_work_sections(), self.runtime.clone())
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
            self.services.subscribe_storage_selection(filter, &search),
            self.runtime.clone(),
        )
    }

    /// The upload queue the Storage Manager shows, while it holds a file.
    pub fn subscribe_storage_upload_queue(&self) -> Arc<crate::StorageUploadQueueSubscription> {
        crate::screens::storage_upload_queue(
            self.services.subscribe_storage_upload_queue(),
            self.runtime.clone(),
        )
    }

    /// The download queue the Storage Manager shows, while it holds work.
    pub fn subscribe_storage_download_queue(&self) -> Arc<crate::StorageDownloadQueueSubscription> {
        crate::screens::storage_download_queue(
            self.services.subscribe_storage_download_queue(),
            self.runtime.clone(),
        )
    }

    /// The export and save queue the Storage Manager shows, while it holds
    /// work.
    pub fn subscribe_storage_output_queue(&self) -> Arc<crate::StorageOutputQueueSubscription> {
        crate::screens::storage_output_queue(
            self.services.subscribe_storage_output_queue(),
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
    /// Where an import candidate stands, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_head(&self) -> Arc<crate::ImportCandidateHeadSubscription> {
        crate::screens::import_candidate_head(
            self.services.subscribe_import_candidate_head(),
            self.runtime.clone(),
        )
    }

    /// The summary of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_summary(
        &self,
    ) -> Arc<crate::ImportCandidateSummarySubscription> {
        crate::screens::import_candidate_summary(
            self.services.subscribe_import_candidate_summary(),
            self.runtime.clone(),
        )
    }

    /// The album artists of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_album_artists(
        &self,
    ) -> Arc<crate::ImportCandidateAlbumArtistsSubscription> {
        crate::screens::import_candidate_album_artists(
            self.services.subscribe_import_candidate_album_artists(),
            self.runtime.clone(),
        )
    }

    /// The track table of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_tracks(
        &self,
    ) -> Arc<crate::ImportCandidateTracksSubscription> {
        crate::screens::import_candidate_tracks(
            self.services.subscribe_import_candidate_tracks(),
            self.runtime.clone(),
        )
    }

    /// The files of an import candidate's folder that no track plays from, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_files(&self) -> Arc<crate::ImportCandidateFilesSubscription> {
        crate::screens::import_candidate_files(
            self.services.subscribe_import_candidate_files(),
            self.runtime.clone(),
        )
    }

    /// The images of an import candidate's folder, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_images(
        &self,
    ) -> Arc<crate::ImportCandidateImagesSubscription> {
        crate::screens::import_candidate_images(
            self.services.subscribe_import_candidate_images(),
            self.runtime.clone(),
        )
    }

    /// The album an import of an import candidate's draft files under, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_filed_album(
        &self,
    ) -> Arc<crate::ImportCandidateFiledAlbumSubscription> {
        crate::screens::import_candidate_filed_album(
            self.services.subscribe_import_candidate_filed_album(),
            self.runtime.clone(),
        )
    }

    /// The audio an import of an import candidate's draft leaves out, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_left_out(
        &self,
    ) -> Arc<crate::ImportCandidateLeftOutSubscription> {
        crate::screens::import_candidate_left_out(
            self.services.subscribe_import_candidate_left_out(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's head, showing nothing until `set_id`.
    pub fn subscribe_invalid_candidate_head(&self) -> Arc<crate::InvalidCandidateHeadSubscription> {
        crate::screens::invalid_candidate_head(
            self.services.subscribe_invalid_candidate_head(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's images, showing nothing until `set_id`.
    pub fn subscribe_invalid_candidate_images(
        &self,
    ) -> Arc<crate::InvalidCandidateImagesSubscription> {
        crate::screens::invalid_candidate_images(
            self.services.subscribe_invalid_candidate_images(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's files besides its images, showing nothing
    /// until `set_id`.
    pub fn subscribe_invalid_candidate_files(
        &self,
    ) -> Arc<crate::InvalidCandidateFilesSubscription> {
        crate::screens::invalid_candidate_files(
            self.services.subscribe_invalid_candidate_files(),
            self.runtime.clone(),
        )
    }
}

// Gated on the target, as the export queue the inspector's transfers include
// is, and as the Storage sheet's reads are.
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
