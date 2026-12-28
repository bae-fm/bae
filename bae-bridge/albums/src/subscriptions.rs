//! The live subscriptions the apps open through the album area.

use std::sync::Arc;

use crate::lists::{BridgeAlbumsList, BridgeAlbumsPagedList};
use crate::{BridgeAlbums, BridgeSortCriterion};

#[uniffi::export]
impl BridgeAlbums {
    /// Read `list` through its view, which keeps one live window of the list
    /// around the rows from position `first` to position `last` on screen,
    /// and moves it as the screen reports other rows.
    pub fn subscribe_list_view(
        &self,
        list: BridgeAlbumsList,
        rows: bae_bridge_shared::lists::view::BridgeRowsOnScreen,
    ) -> Arc<crate::AlbumsListViewSubscription> {
        let services = &self.services;
        let reads = match list {
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist } => {
                services.album_list(sort, group_by_artist)
            }
            BridgeAlbumsList::Artists { sort } => services.artist_list(sort),
            BridgeAlbumsList::Composers { sort } => services.composer_list(sort),
        };
        crate::screens::list_view(services.open_list_view(reads, rows), self.runtime.clone())
    }

    /// Read live the `limit` rows of `list` from position `offset`: core reads
    /// the key of the row at `offset` once, then follows at most `limit` rows
    /// from that key, none for a page past the list's end, again after each
    /// write that changes them.
    pub fn subscribe_list_page(
        &self,
        list: BridgeAlbumsPagedList,
        offset: u64,
        limit: u64,
    ) -> Arc<crate::AlbumsListPageSubscription> {
        let services = &self.services;
        let page = bae_store::ListPage { offset, limit };
        let live = match list {
            BridgeAlbumsPagedList::AlbumGrid { sort } => services.subscribe_album_page(&sort, page),
            BridgeAlbumsPagedList::Composers { sort } => {
                services.subscribe_composer_page(&sort, page)
            }
            BridgeAlbumsPagedList::AlbumTracks { album_id } => {
                services.subscribe_album_track_page(&album_id, page)
            }
        };
        crate::screens::list_page(live, self.runtime.clone())
    }

    /// Read live how many rows the paged list `list` has, with the values its
    /// count carries (`BridgeAlbumsListCountExtra`).
    pub fn subscribe_list_page_count(
        &self,
        list: BridgeAlbumsPagedList,
    ) -> Arc<crate::AlbumsListCountSubscription> {
        let services = &self.services;
        let live = match list {
            BridgeAlbumsPagedList::AlbumGrid { .. } => services.subscribe_album_count(false),
            BridgeAlbumsPagedList::Composers { .. } => services.subscribe_composer_count(),
            BridgeAlbumsPagedList::AlbumTracks { album_id } => {
                services.subscribe_album_track_count(&album_id)
            }
        };
        crate::screens::list_count(live, self.runtime.clone())
    }

    /// Read live how many rows `list` has, with the values its count carries
    /// (`BridgeAlbumsListCountExtra`).
    pub fn subscribe_list_count(
        &self,
        list: BridgeAlbumsList,
    ) -> Arc<crate::AlbumsListCountSubscription> {
        let live = match list {
            BridgeAlbumsList::AlbumGrid { group_by_artist, .. } => {
                self.services.subscribe_album_count(group_by_artist)
            }
            BridgeAlbumsList::Artists { .. } => self.services.subscribe_artist_count(),
            BridgeAlbumsList::Composers { .. } => self.services.subscribe_composer_count(),
        };
        crate::screens::list_count(live, self.runtime.clone())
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

    /// The title of the page of an album the library lacks, showing nothing until `set_id`
    /// names one by the id its lists give it.
    pub fn subscribe_lacked_album_title(&self) -> Arc<crate::LackedAlbumTitleSubscription> {
        crate::screens::lacked_album_title(
            self.services.subscribe_lacked_album_title(),
            self.runtime.clone(),
        )
    }

    /// The page of an album the library lacks, showing nothing until `set_id` names one by
    /// the id its lists give it.
    pub fn subscribe_lacked_album(&self) -> Arc<crate::LackedAlbumSubscription> {
        crate::screens::lacked_album(self.services.subscribe_lacked_album(), self.runtime.clone())
    }

    /// A track's Credits read, showing nothing until `set_id` names a track.
    pub fn subscribe_track_credits(&self) -> Arc<crate::TrackCreditsSubscription> {
        crate::screens::track_credits(self.services.subscribe_track_credits(), self.runtime.clone())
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
impl BridgeAlbums {
    /// A release's files in the Storage sheet's order, showing nothing until
    /// `set_request` names a release.
    pub fn subscribe_release_files(&self) -> Arc<crate::ReleaseFilesSubscription> {
        crate::screens::release_files(self.services.subscribe_release_files(), self.runtime.clone())
    }
}
