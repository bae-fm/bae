use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumHeadDetail, BridgeAlbumPlace, BridgeArtistSortCriterion,
    BridgeArtistSummary, BridgeComposerSortCriterion, BridgeComposerSummary, BridgeError,
    BridgeListCountExtra, BridgeReleaseGallery, BridgeReleaseGalleryRequest, BridgeSortCriterion,
    BridgeTrackChoice, BugReporter,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGrouping, AlbumSelectionQuery, BrowseQueries, HistoryQueries, KeyedDetailQuery,
    LibraryCalls, LibrarySearch,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{albums::keyed_detail, list_reads::list_reads, FakeAppHandle, RecordedCall};

impl LibraryCalls for FakeAppHandle {
    fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        _: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeAlbumAppearance> {
        self.browse.album_list(sort, grouping)
    }

    fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        self.browse.album_place_reads(sort, grouping, card)
    }

    fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.browse.album_ids_between(sort, grouping, from, to)
    }

    fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.browse.release_ids_in_browse_order(sort, grouping, albums)
    }

    fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
        _: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        self.browse.composer_list(sort)
    }

    fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
        _: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeArtistSummary> {
        self.browse.artist_list(sort)
    }

    fn library_search(&self) -> LibrarySearch {
        self.search.library_search()
    }

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>
    {
        keyed_detail(
            &self.settings.line,
            "subscribe_release_gallery",
            request,
            self.settings.library.galleries.clone(),
        )
    }

    fn album_selection(&self) -> AlbumSelectionQuery {
        self.browse.album_selection()
    }

    fn history_list(
        self: &Arc<Self>,
        member: Option<String>,
        _: Arc<dyn BugReporter>,
    ) -> HistoryQueries {
        let plays = self.settings.library.history.clone().unwrap_or_else(|| {
            self.settings.line.unexpected(RecordedCall::new("history_list", &format!("{member:?}")))
        });
        let items = plays.as_ref().map_or(0, Vec::len);
        list_reads(
            &self.settings.line,
            "history_list_view",
            format!("history {member:?}"),
            plays,
            items,
            BridgeListCountExtra::None,
            None,
        )
    }

    fn track_ids_of_choices(
        self: &Arc<Self>,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        let line = self.settings.line.clone();
        let result = self.settings.library.tracks_of_choices.clone();
        async move {
            line.answer(
                "track_ids_of_choices",
                &format!("{choices:?}, {sort:?}, {grouped}"),
                &result,
            )
            .await
        }
    }

    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        let settings = self.settings.clone();
        async move { settings.config.set_library_full_width(enabled).await }
    }

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        let settings = self.settings.clone();
        async move { settings.config.set_album_head_detail(detail).await }
    }
}
