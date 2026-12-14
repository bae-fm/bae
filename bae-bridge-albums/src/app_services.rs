//! The album area's calls on the open library.

mod detail_reads;
mod list_reads;
#[cfg(desktop)]
mod release_files_reads;
mod release_gallery_reads;

#[derive(Clone)]
pub struct AlbumsServices {
    library: bae_app_base::OpenLibrary,
}

impl AlbumsServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        Self { library }
    }

    /// The artist sections of the album grid grouped by artist under `sort`:
    /// every artist's heading and where its albums start, the first value at
    /// once, then a new value after each write that changes the albums or
    /// artists the query reads.
    pub fn subscribe_album_sections(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeLibraryBrowseSection>> {
        self.library.manager().values_until_closed(
            crate::reads::album_grid::subscribe_album_sections(self.library.store(), sort),
        )
    }

    /// Where the album `album_id`'s card is in the grid under `sort`: its
    /// card in the group of the artist `section` when that group holds one,
    /// else its first card. The first value comes at once, then one after
    /// each write that moves the card.
    pub fn subscribe_album_place(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        album_id: &str,
        group_by_artist: bool,
        section: Option<&str>,
    ) -> bae_store::live_query::LiveValues<Option<crate::types::BridgeAlbumPlace>> {
        self.library.manager().values_until_closed(crate::reads::album_grid::subscribe_album_place(
            self.library.store(),
            sort,
            album_id,
            group_by_artist,
            section,
        ))
    }

    /// Which of the albums the grid has selected are gone from the library,
    /// as one live query whose ids move in place as the selection changes; it
    /// starts with none.
    pub fn subscribe_album_selection(&self) -> crate::live_reads::LiveAlbumSelection {
        let manager = self.library.manager();
        crate::live_reads::LiveAlbumSelection::new(
            manager.until_closed(crate::reads::album_grid::subscribe_album_selection(
                self.library.store(),
                std::collections::BTreeSet::new(),
            )),
            |read, gone| {
                Some(crate::live_reads::AlbumSelectionSnapshot {
                    requested: read.request.clone(),
                    gone,
                })
            },
        )
    }

    /// The albums of the grid's cards from the card `from` to the card `to`,
    /// both included, each album once, in the grid's order under `sort` and
    /// `group_by_artist`.
    pub async fn album_ids_between(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        group_by_artist: bool,
        from: crate::reads::album_grid::AlbumCard<'_>,
        to: crate::reads::album_grid::AlbumCard<'_>,
    ) -> Result<Vec<String>, bae_store::DbError> {
        crate::reads::album_grid::album_ids_between(
            self.library.store(),
            sort,
            group_by_artist,
            from,
            to,
        )
        .await
    }
    /// The primary release of each album of `album_ids` the grid lists, each
    /// album once, in the grid's order under `sort` and `group_by_artist`.
    pub async fn release_ids_in_browse_order(
        &self,
        sort: &[crate::types::BridgeSortCriterion],
        album_ids: Vec<String>,
        group_by_artist: bool,
    ) -> Result<Vec<String>, bae_store::DbError> {
        let rows = crate::reads::album_grid::album_tracks_in_browse_order(
            self.library.store(),
            sort,
            album_ids,
            group_by_artist,
        )
        .await?;
        let mut releases: Vec<String> = rows.into_iter().map(|row| row.release_id).collect();
        releases.dedup();
        Ok(releases)
    }
    /// The album `album_id` as a media browser's item shows it; `None` when
    /// the album grid doesn't list it.
    pub async fn find_album_item(
        &self,
        album_id: &str,
    ) -> Result<Option<crate::types::BridgeAlbum>, bae_store::DbError> {
        crate::reads::album_grid::find_album_item(self.library.store(), album_id).await
    }
    /// The track `track_id` of the release `release_id` as a media browser's
    /// item shows it; `None` when the release has no such track.
    pub async fn find_release_track(
        &self,
        release_id: &str,
        track_id: &str,
    ) -> Result<Option<crate::types::BridgeListedTrack>, bae_store::DbError> {
        crate::reads::browse_tracks::find_release_track(self.library.store(), release_id, track_id)
            .await
    }
    /// The composer `person_id` as a media browser's item shows it; `None`
    /// when the composer list doesn't show it.
    pub async fn find_composer_item(
        &self,
        person_id: &str,
    ) -> Result<Option<crate::types::BridgeComposerSummary>, bae_store::DbError> {
        crate::reads::composer_list::find_composer_item(self.library.store(), person_id).await
    }
    #[cfg(desktop)]
    pub(crate) async fn read_release_document(
        &self,
        release_id: &str,
        file_id: &str,
    ) -> Result<String, bae_app_base::LibraryError> {
        self.library.manager().read_release_document(release_id, file_id).await
    }

    #[cfg(desktop)]
    pub(crate) async fn change_cover(
        &self,
        release_id: &str,
        selection: bae_app_base::CoverSelection,
    ) -> Result<(), bae_app_base::LibraryError> {
        self.library.manager().change_cover(release_id, selection).await
    }

    pub(crate) async fn set_album_primary_release(
        &self,
        album_id: &str,
        primary_release_id: &str,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().set_album_primary_release(album_id, primary_release_id).await?)
    }

    pub(crate) async fn delete_release(
        &self,
        release_id: &str,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().delete_requested_release(release_id).await?)
    }

    pub(crate) async fn delete_album(
        &self,
        album_id: &str,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().delete_requested_album(album_id).await?)
    }
}
