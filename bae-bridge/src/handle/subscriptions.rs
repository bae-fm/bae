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
            BridgeList::Upcoming { shuffled } => services.upcoming_list(shuffled),
            BridgeList::History { member } => {
                services.history_list(bae_bridge_shared::from_app::history_filter(member)?)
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
            BridgePagedList::SearchAlbums { query } => {
                services.subscribe_search_album_page(BridgeList::search_query(&query), page)
            }
        };
        crate::screens::list_page(live, self.runtime.clone())
    }

    /// Read live how many rows the paged list `list` has, with the values its
    /// count carries (`BridgeListCountExtra`).
    pub fn subscribe_list_page_count(
        &self,
        list: BridgePagedList,
    ) -> Arc<crate::ListCountSubscription> {
        let services = &self.services;
        let live = match list {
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
            BridgeList::Upcoming { shuffled } => self.services.subscribe_upcoming_count(shuffled),
            BridgeList::History { member } => self
                .services
                .subscribe_history_count(bae_bridge_shared::from_app::history_filter(member)?),
        };
        Ok(crate::screens::list_count(live, self.runtime.clone()))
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
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod artist_search_tests;
