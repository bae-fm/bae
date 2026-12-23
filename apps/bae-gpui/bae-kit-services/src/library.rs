use std::{future::Future, sync::Arc};

use bae_bridge::{BridgeList, BridgeTrackChoice};
use bae_bridge_albums::{
    BridgeAlbumPlace, BridgeAlbumSelectionSnapshot, BridgeAlbumsList, BridgeArtistSortCriterion,
    BridgeComposerSortCriterion, BridgeLibraryBrowseSection, BridgeReleaseGallery,
    BridgeReleaseGalleryRequest, BridgeReleaseGallerySnapshot,
};
use bae_bridge_people::BridgeArtistSearchResult;
use bae_bridge_shared::{
    BridgeAlbumAppearance, BridgeArtistSummary, BridgeComposerSummary, BridgeSortCriterion,
};
use bae_gpui_bae_kit::{
    AppHandle, BridgeAlbumHeadDetail, BridgeError, BridgeImportFastValueChange, BugReporter,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    bridge_list_queries::values, list_answers, AlbumCard, BridgeListQueries, HistoryQueries,
    KeyedDetailDelivery, KeyedDetailQuery, LibrarySearch, LibrarySessionHandle, PersonReads,
};

#[path = "album_writes.rs"]
mod album_writes;
#[path = "playlist_reads.rs"]
mod playlist_reads;
#[path = "track_list_reads.rs"]
mod track_list_reads;

pub use album_writes::{AlbumWrites, PendingHeart};
pub use playlist_reads::PlaylistReads;
pub use track_list_reads::TrackListReads;

pub type BrowseQueries<Row, Extra = ()> =
    BridgeListQueries<Row, Extra, Vec<BridgeLibraryBrowseSection>>;

/// What the album grid's count says of its rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlbumGridFacts {
    /// Whether the grid groups its rows by artist.
    pub grouped: bool,
    /// Whether every card of the flat grid shows an artist line.
    pub every_card_shows_artist_line: bool,
}

/// The reads of the album grid's list.
pub type AlbumGridQueries = BrowseQueries<BridgeAlbumAppearance, AlbumGridFacts>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlbumGrouping {
    pub by_artist: bool,
}

/// One live read for the album IDs the grid has picked.
pub struct AlbumSelectionQuery {
    pub set_albums: Box<dyn Fn(Vec<String>) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeAlbumSelectionSnapshot>>,
}

/// The calls that the Mac's `Library` has as closures. The open library's handle answers them.
pub trait LibraryCalls {
    fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        reporter: Arc<dyn BugReporter>,
    ) -> AlbumGridQueries;

    fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>>;

    fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;

    fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;

    fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
        reporter: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeComposerSummary>;

    fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
        reporter: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeArtistSummary>;

    fn library_search(&self) -> LibrarySearch;

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>;

    fn album_selection(&self) -> AlbumSelectionQuery;

    fn history_list(
        self: &Arc<Self>,
        member: Option<String>,
        reporter: Arc<dyn BugReporter>,
    ) -> HistoryQueries;

    fn track_ids_of_choices(
        self: &Arc<Self>,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;

    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<Self>;

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<Self>;
}

impl LibraryCalls for AppHandle {
    fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        reporter: Arc<dyn BugReporter>,
    ) -> AlbumGridQueries {
        BridgeListQueries::albums(
            self.albums(),
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist },
            reporter,
            list_answers::albums,
            list_answers::album_grid_facts,
        )
    }

    fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        values!(
            self.albums().subscribe_album_place(
                sort,
                card.album_id,
                grouping.by_artist,
                card.section_id,
            ),
            std::convert::identity
        )
    }

    fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.albums().album_ids_between(
            sort,
            grouping.by_artist,
            from.album_id,
            from.section_id,
            to.album_id,
            to.section_id,
        )
    }

    fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.albums().release_ids_in_browse_order(sort, albums, grouping.by_artist)
    }

    fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
        reporter: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        BridgeListQueries::albums(
            self.albums(),
            BridgeAlbumsList::Composers { sort },
            reporter,
            list_answers::composers,
            list_answers::no_facts,
        )
    }

    fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
        reporter: Arc<dyn BugReporter>,
    ) -> BrowseQueries<BridgeArtistSummary> {
        BridgeListQueries::albums(
            self.albums(),
            BridgeAlbumsList::Artists { sort },
            reporter,
            list_answers::artists,
            list_answers::no_facts,
        )
    }

    fn library_search(&self) -> LibrarySearch {
        let source = self.search().subscribe_library_search();
        let control = source.clone();
        LibrarySearch {
            set_query: Box::new(move |query| control.set_query(query)),
            values: values!(source, std::convert::identity),
        }
    }

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>
    {
        let source = self.albums().subscribe_release_gallery();
        source.set_release(Some(request.release_id), request.focus)?;
        let target = source.clone();
        Ok(KeyedDetailQuery {
            set_id: Box::new(move |request| {
                target.set_release(Some(request.release_id), request.focus)
            }),
            values: values!(source, |value: BridgeReleaseGallerySnapshot| KeyedDetailDelivery {
                id: Some(value.request),
                value: value.gallery
            }),
        })
    }

    fn album_selection(&self) -> AlbumSelectionQuery {
        let source = self.albums().subscribe_album_selection();
        let target = source.clone();
        AlbumSelectionQuery {
            set_albums: Box::new(move |ids| target.set_albums(ids)),
            values: values!(source, std::convert::identity),
        }
    }

    fn history_list(
        self: &Arc<Self>,
        member: Option<String>,
        reporter: Arc<dyn BugReporter>,
    ) -> HistoryQueries {
        BridgeListQueries::history(
            self.clone(),
            BridgeList::History { member },
            reporter,
            list_answers::history,
        )
    }

    fn track_ids_of_choices(
        self: &Arc<Self>,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        // The bridge's inherent method, which takes the handle by value.
        self.clone().track_ids_of_choices(choices, sort, grouped)
    }

    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.settings().set_library_full_width(enabled)
    }

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.settings().set_album_head_detail(detail)
    }
}

/// The open library's reads and writes.
pub struct Library<H: LibrarySessionHandle> {
    handle: Arc<H>,
    /// Takes the bugs that the library's list reads find.
    reporter: Arc<dyn BugReporter>,
    people: Arc<H::People>,
    playback: Arc<H::Playback>,
    preview_audio: Arc<H::PreviewAudio>,
    queue: Arc<H::Queue>,
    playlist_writes: Arc<H::PlaylistWrites>,
    cast: Arc<H::Cast>,
    sync: Arc<H::Sync>,
    downloads: Arc<H::Downloads>,
    album_writes: Arc<H::AlbumWrites>,
    album_page_reads: Arc<H::AlbumPageReads>,
    playlist_reads: Arc<H::PlaylistReads>,
    track_list_reads: Arc<H::TrackListReads>,
    album_head_writes: Arc<tokio::sync::Mutex<()>>,
}

impl<H: LibrarySessionHandle> Library<H> {
    pub fn new(handle: Arc<H>, reporter: Arc<dyn BugReporter>) -> Self {
        Self {
            reporter,
            people: handle.people(),
            playback: handle.playback(),
            preview_audio: handle.preview_audio(),
            queue: handle.queue(),
            playlist_writes: handle.playlist_writes(),
            cast: handle.cast(),
            sync: handle.sync(),
            downloads: handle.downloads(),
            album_writes: handle.album_writes(),
            album_page_reads: handle.album_page_reads(),
            playlist_reads: handle.playlist_reads(),
            track_list_reads: handle.track_list_reads(),
            album_head_writes: Arc::default(),
            handle,
        }
    }

    pub fn playback(&self) -> Arc<impl crate::Playback> {
        self.playback.clone()
    }

    pub fn preview_audio(&self) -> Arc<impl crate::PreviewAudio> {
        self.preview_audio.clone()
    }

    pub fn queue(&self) -> Arc<impl crate::Queue> {
        self.queue.clone()
    }

    pub fn playlist_writes(&self) -> Arc<impl crate::PlaylistWrites> {
        self.playlist_writes.clone()
    }

    pub fn cast(&self) -> Arc<impl crate::Cast> {
        self.cast.clone()
    }

    pub fn sync(&self) -> Arc<impl crate::Sync<Run = <H::Sync as crate::Sync>::Run>> {
        self.sync.clone()
    }

    pub fn downloads(&self) -> Arc<impl crate::Downloads> {
        self.downloads.clone()
    }

    pub fn album_writes(&self) -> Arc<impl AlbumWrites> {
        self.album_writes.clone()
    }

    pub fn album_page_reads(&self) -> Arc<impl crate::AlbumPageReads + crate::AlbumDetailsReads> {
        self.album_page_reads.clone()
    }

    pub fn playlist_reads(&self) -> Arc<impl PlaylistReads> {
        self.playlist_reads.clone()
    }

    pub fn track_list_reads(&self) -> Arc<impl TrackListReads> {
        self.track_list_reads.clone()
    }

    pub fn person_reads(&self) -> Arc<impl PersonReads> {
        self.people.clone()
    }

    pub fn work_page_reads(&self) -> Arc<impl crate::WorkPageReads> {
        self.people.clone()
    }

    pub fn artist_search(&self, text: String) -> BridgeListQueries<BridgeArtistSearchResult> {
        self.people.clone().artist_search(text, self.reporter.clone())
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> Library<H> {
    pub fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
    ) -> AlbumGridQueries {
        self.handle.album_list(sort, grouping, self.reporter.clone())
    }

    pub fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        self.handle.album_place_reads(sort, grouping, card)
    }

    pub fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<H> {
        self.handle.album_ids_between(sort, grouping, from, to)
    }

    pub fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<H> {
        self.handle.release_ids_in_browse_order(sort, grouping, albums)
    }

    pub fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        self.handle.composer_list(sort, self.reporter.clone())
    }

    pub fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
    ) -> BrowseQueries<BridgeArtistSummary> {
        self.handle.artist_list(sort, self.reporter.clone())
    }

    pub fn library_search(&self) -> LibrarySearch {
        self.handle.library_search()
    }

    pub fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>
    {
        self.handle.release_gallery(request)
    }

    pub fn album_selection(&self) -> AlbumSelectionQuery {
        self.handle.album_selection()
    }

    pub fn history_list(&self, member: Option<String>) -> HistoryQueries {
        self.handle.history_list(member, self.reporter.clone())
    }

    pub fn track_ids_of_choices(
        &self,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<H> {
        self.handle.track_ids_of_choices(choices, sort, grouped)
    }

    pub fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<H> {
        self.handle.set_library_full_width(enabled)
    }

    /// Detail writes run in the order they were asked for.
    pub fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<H> {
        let line = self.album_head_writes.clone();
        let handle = self.handle.clone();
        async move {
            let _turn = line.lock().await;
            handle.set_album_head_detail(detail).await
        }
    }
}

impl Library<AppHandle> {
    pub fn membership(
        &self,
    ) -> Arc<impl crate::MembershipReads<InviteHold = crate::InviteScreenSync>> {
        self.handle.settings()
    }

    pub fn library_name(&self) -> crate::LibraryNameStore {
        crate::LibraryNameStore::new(self.handle.settings())
    }

    pub fn automation(&self) -> crate::Automation {
        crate::Automation::new(self.handle.settings())
    }

    pub fn subsonic(&self) -> crate::SubsonicServer {
        crate::SubsonicServer::new(self.handle.settings())
    }

    pub fn rating_systems_calls(&self) -> Arc<impl crate::RatingSystemsCalls> {
        self.handle.settings()
    }

    pub fn cloud_sync_setup(&self) -> crate::CloudSyncSetup {
        crate::CloudSyncSetup::new(self.handle.sync())
    }

    pub fn import_list(&self, reporter: Arc<dyn BugReporter>) -> crate::ImportListHandle {
        crate::ImportListHandle::bridge(self.handle.import().import_list(), reporter)
    }

    pub fn import_folders(&self) -> crate::ImportFoldersHandle {
        crate::ImportFoldersHandle::bridge(self.handle.import())
    }

    /// The stream of each running import's percent.
    pub fn feed_import_percents(
        &self,
    ) -> Arc<impl bae_gpui_bae_kit_store::FastStream<Change = BridgeImportFastValueChange>> {
        self.handle.import().feed_import_percents()
    }

    /// The reads of the candidates the import pane shows.
    pub fn import_candidate_reads(
        &self,
    ) -> Arc<
        impl crate::ImportCandidateReads
            + crate::InvalidCandidateReads
            + crate::CandidateIdentifyReads
            + crate::ImportPictureReads,
    > {
        self.handle.import()
    }

    pub fn import_candidates(&self) -> crate::ImportCandidateHandle {
        crate::ImportCandidateHandle::bridge(self.handle.import())
    }

    /// The library release editor's commands and live reads.
    pub fn release_editing(
        &self,
    ) -> impl crate::ReleaseEditing<Form = Arc<bae_gpui_bae_kit::BridgeReleaseEditForm>> {
        self.handle.editing()
    }

    pub fn storage_manager_reads(&self) -> crate::StorageManagerReads {
        crate::StorageManagerReads::bridge(self.handle.transfers(), self.reporter.clone())
    }

    pub fn storage_reads(&self) -> crate::StorageReads {
        crate::StorageReads::bridge(self.handle.transfers(), self.handle.albums())
    }

    /// The release editor's commands that move releases between this device and the cloud.
    pub fn release_editor(&self) -> Arc<impl crate::ReleaseEditor> {
        self.handle.transfers()
    }

    pub fn device_storage(&self) -> crate::DeviceStorage {
        crate::DeviceStorage::bridge(self.handle.settings())
    }

    pub fn outputs(&self, host: Arc<bae_gpui_bae_kit::BridgeHost>) -> crate::Outputs {
        crate::Outputs::bridge(self.handle.transfers(), self.handle.settings(), host)
    }

    pub fn rename_profile(
        &self,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.handle.settings().rename_profile(name)
    }
}
