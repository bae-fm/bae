use std::{future::Future, sync::Arc};

use bae_bridge::{BridgeList, BridgeListRows, BridgeTrackChoice};
use bae_bridge_people::{
    BridgeArtistSearchResult, BridgeCatalogPeopleState, BridgeCatalogSearchState, BridgeKeptName,
    BridgeMergeCandidate, BridgeMergePreview, BridgePersonEditText, BridgePersonEditTextRequest,
    BridgePersonHead, BridgePersonMember, BridgePersonPicture, BridgePersonPictures,
    BridgePersonSectionKind, BridgePersonSections, BridgePersonShownText, BridgePersonSourceMenus,
    BridgePersonSourcePictures, BridgePersonWork, BridgeWorkReleaseSummary, BridgeWorkSections,
};
use bae_bridge_shared::{
    BridgeAlbumAppearance, BridgeLookupCatalog, BridgeSortCriterion, BridgeTrackList,
    BridgeTrackRow, BridgeWorkSummary,
};
use bae_gpui_bae_kit::strings::{DesktopTimeZone, PlaybackTimeZone};
use bae_gpui_bae_kit::{
    AppHandle, ArtworkAnalyzerCallback, BridgeError, BridgeImportFastValueChange, BugReporter,
};
use bae_gpui_bae_kit::{BridgeCoverImageSource, ImageTurn};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use gpui::BackgroundExecutor;
use gpui::RenderImage;
use gpui::Task;
use gpui::{App, Entity};

use crate::{
    media_session::{MediaError, MediaEvent, MediaOccurrences, MediaPublication, MediaSession},
    ImageContent, ImageCore, ImageRequest, ImageStore, PictureTileSource, PlaybackMirrors,
};
use crate::{
    BridgeListQueries, HistoryQueries, KeyedDetailQuery, LibrarySessionHandle, LibrarySessionSeed,
    LibrarySettings, PersonEditDraft, PersonEditorReads, PersonReads, PersonSources, PersonWrites,
    WorkPageReads,
};

#[path = "album_browse.rs"]
mod album_browse;
#[path = "album_writes.rs"]
mod album_writes;
#[path = "playlist_reads.rs"]
mod playlist_reads;
#[path = "track_list_reads.rs"]
mod track_list_reads;

pub use album_browse::{AlbumBrowseReads, AlbumGrouping, AlbumSelectionQuery, BrowseQueries};
pub use album_writes::{AlbumDisplayWrites, AlbumWrites, PendingHeart};
pub use playlist_reads::PlaylistReads;
pub use track_list_reads::TrackListReads;

pub struct Library<H: LibrarySessionHandle> {
    handle: Arc<H>,
    people: Arc<H::People>,
    settings: Arc<H::Settings>,
    playback: Arc<H::Playback>,
    preview_audio: Arc<H::PreviewAudio>,
    queue: Arc<H::Queue>,
    playlist_writes: Arc<H::PlaylistWrites>,
    cast: Arc<H::Cast>,
    seed: LibrarySessionSeed,
    config: bae_gpui_bae_kit::BridgeConfig,
    images: ImageStore<H>,
    playback_zone: PlaybackTimeZone,
    zone_error: Option<BridgeError>,
    initial_sort_language: String,
    album_head_writes: Arc<tokio::sync::Mutex<()>>,
}

impl<H: LibrarySessionHandle> Library<H> {
    pub(crate) async fn read(
        handle: &Arc<H>,
        background: &BackgroundExecutor,
        sort_language: String,
    ) -> Result<Self, BridgeError> {
        let uploads_paused = handle.get_uploads_paused().await?;
        let settings = handle.settings();
        let seed = LibrarySessionSeed::read(uploads_paused, settings.clone()).await?;
        let config = settings.clone().get_config().await?;
        settings.clone().set_sort_language(sort_language.clone()).await?;
        let playback_zone = PlaybackTimeZone::default();
        let zone_error = match read_device_zone(background).await {
            Ok(zone) => {
                playback_zone.set(Some(zone));
                None
            }
            Err(error) => Some(error),
        };
        handle.install_playback_time_zone(playback_zone.clone())?;
        Ok(Self {
            handle: handle.clone(),
            people: handle.people(),
            playback: handle.playback(),
            preview_audio: handle.preview_audio(),
            queue: handle.queue(),
            playlist_writes: handle.playlist_writes(),
            cast: handle.cast(),
            settings,
            seed,
            config,
            images: ImageStore::new(handle.clone(), background.clone()),
            playback_zone,
            zone_error,
            initial_sort_language: sort_language,
            album_head_writes: Arc::default(),
        })
    }

    pub fn initial_sort_language(&self) -> &str {
        &self.initial_sort_language
    }

    pub fn set_sort_language(
        &self,
        tag: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        self.settings.clone().set_sort_language(tag)
    }

    pub fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        self.handle.register_artwork_analyzer(analyzer);
    }

    pub fn edit_config(
        &self,
        edit: crate::ConfigEdit,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        self.settings.clone().edit_config(edit)
    }

    pub fn discogs_token(
        &self,
    ) -> impl Future<Output = Result<Option<String>, BridgeError>> + use<H> {
        self.settings.clone().get_discogs_token()
    }

    pub fn save_discogs_token(
        &self,
        token: String,
    ) -> impl Future<Output = Result<bae_gpui_bae_kit::BridgeDiscogsSaveOutcome, BridgeError>> + use<H>
    {
        self.settings.clone().save_discogs_token(token)
    }

    pub fn revalidate_discogs_token(
        &self,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        self.settings.clone().revalidate_discogs_token()
    }

    pub fn start_config(
        &self,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> crate::ConfigStore {
        crate::ConfigStore::new(
            self.settings.as_ref(),
            self.config.clone(),
            &self.seed,
            unanswered,
            on_error,
            cx,
        )
    }

    pub fn start_sync(
        &self,
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (crate::SyncStatusStore, crate::SyncActivityStore) {
        self.handle.sync_subscriptions().start(unanswered, reporter, on_error, cx)
    }

    pub fn start_subsonic(
        &self,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> crate::SubsonicStore {
        crate::SubsonicStore::new(self.settings.as_ref(), unanswered, on_error, cx)
    }

    pub fn start_membership(
        &self,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> crate::MembershipStore {
        crate::MembershipStore::new(self.settings.as_ref(), unanswered, on_error, cx)
    }

    /// The command that takes a chosen folder into the library.
    pub fn watched_folder_adder(&self) -> impl Fn(Vec<u8>) -> crate::ImportAnswer<()> + use<H> {
        let handle = self.handle.clone();
        move |path| {
            let handle = handle.clone();
            Box::pin(async move { handle.add_watched_folder(path).await })
        }
    }

    pub fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let handle = self.handle.clone();
        async move { handle.save_playback().await }
    }

    pub fn take_playback_zone_error(&mut self) -> Option<BridgeError> {
        self.zone_error.take()
    }

    pub fn playback_zone(&self) -> PlaybackTimeZone {
        self.playback_zone.clone()
    }

    pub fn playback_sources(&self) -> crate::PlaybackSources {
        self.handle.playback_sources()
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

    pub fn feed_track_buffered(&self) -> Arc<H::TrackBuffered> {
        self.handle.feed_track_buffered()
    }

    pub async fn close(
        self,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        Self::close_handle(self.handle, background, closing).await
    }

    pub(crate) async fn close_handle(
        handle: Arc<H>,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        background.spawn(async move { handle.close_library(closing) }).await
    }
}

impl<H: LibrarySessionHandle + ImageCore> Library<H> {
    pub fn images(&self) -> LibraryImages<H> {
        LibraryImages(self.images.clone())
    }

    pub fn unanswered_images(&self) -> usize {
        self.images.unanswered_images()
    }
}

/// The open library's picture reads, over its shared image store.
pub struct LibraryImages<H>(ImageStore<H>);

impl<H> Clone for LibraryImages<H> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<H: ImageCore> LibraryImages<H> {
    #[cfg(feature = "test-utils")]
    pub fn from_test_store(store: ImageStore<H>) -> Self {
        Self(store)
    }

    pub fn same_library(&self, other: &Self) -> bool {
        self.0.same_store(&other.0)
    }

    pub fn cached_image(&self, content: &ImageContent, pixels: u32) -> Option<Arc<RenderImage>> {
        self.0.cached_image(content, pixels)
    }

    pub fn request_image(
        &self,
        content: ImageContent,
        pixels: u32,
        turn: ImageTurn,
    ) -> ImageRequest<H> {
        self.0.request(content, pixels, turn)
    }

    pub fn picture_tile_source(&self, picture: BridgeCoverImageSource) -> PictureTileSource<H> {
        PictureTileSource::new(picture, self.0.clone())
    }
}

pub fn read_device_zone(
    background: &BackgroundExecutor,
) -> Task<Result<DesktopTimeZone, BridgeError>> {
    background.spawn(async { DesktopTimeZone::try_system().map_err(BridgeError::config) })
}

impl crate::LibrarySearchReads for Library<AppHandle> {
    fn library_search(&self) -> crate::LibrarySearch {
        let source = self.handle.search().subscribe_library_search();
        let control = source.clone();
        crate::LibrarySearch {
            set_query: Box::new(move |query| control.set_query(query)),
            values: crate::bridge_list_queries::values!(source, std::convert::identity),
        }
    }
}

impl Library<AppHandle> {
    pub fn follow_media_controls(
        &self,
        mirrors: &PlaybackMirrors,
        occurrences: MediaOccurrences,
        events: async_channel::Receiver<MediaEvent>,
        publish: impl FnMut(MediaPublication, &mut App) + 'static,
        raise: impl Fn(&mut App) + 'static,
        report: impl Fn(MediaError, &mut App) + 'static,
        cx: &mut App,
    ) -> Entity<MediaSession> {
        MediaSession::follow(
            mirrors,
            self.images.clone(),
            self.playback(),
            self.preview_audio(),
            occurrences,
            events,
            publish,
            raise,
            report,
            cx,
        )
    }

    pub fn album_page_reads(&self) -> Arc<impl crate::AlbumPageReads + crate::AlbumDetailsReads> {
        self.handle.albums()
    }

    pub fn membership(&self) -> crate::Membership {
        crate::Membership::bridge(self.settings.clone())
    }

    pub fn library_name(&self) -> crate::LibraryNameStore {
        crate::LibraryNameStore::new(self.settings.clone())
    }

    pub fn automation(&self) -> crate::Automation {
        crate::Automation::new(self.settings.clone())
    }

    pub fn subsonic(&self) -> crate::SubsonicServer {
        crate::SubsonicServer::new(self.settings.clone())
    }

    pub fn rating_systems_calls(&self) -> Arc<impl crate::RatingSystemsCalls> {
        self.settings.clone()
    }

    pub fn cloud_sync_setup(&self) -> crate::CloudSyncSetup {
        crate::CloudSyncSetup::new(self.handle.sync())
    }

    pub fn sync(&self) -> crate::Sync {
        crate::Sync::new(self.handle.sync(), self.settings.clone())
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
        crate::StorageManagerReads::bridge(self.handle.transfers())
    }

    pub fn storage_reads(&self) -> crate::StorageReads {
        crate::StorageReads::bridge(self.handle.transfers(), self.handle.albums())
    }

    pub fn downloads(&self) -> crate::Downloads {
        crate::Downloads::bridge(self.handle.transfers(), self.settings.clone())
    }

    pub fn device_storage(&self) -> crate::DeviceStorage {
        crate::DeviceStorage::bridge(self.settings.clone())
    }

    pub fn outputs(&self, host: Arc<bae_gpui_bae_kit::BridgeHost>) -> crate::Outputs {
        crate::Outputs::bridge(self.handle.transfers(), self.settings.clone(), host)
    }

    pub fn start_transfer_stores(
        &self,
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (Entity<DownloadStore>, Entity<OutboxStore>, crate::OutputStore) {
        crate::transfer_stores::start(
            &self.handle,
            self.seed.uploads_paused,
            unanswered,
            reporter,
            on_error,
            cx,
        )
    }

    pub fn picked_tracks_in_order(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + use<> {
        self.handle.clone().picked_tracks_in_order(list, tracks)
    }

    pub fn track_ids_of_choices(
        &self,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        group_by_artist: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + use<> {
        self.handle.clone().track_ids_of_choices(choices, sort, group_by_artist)
    }

    pub fn history_queries(&self) -> impl Fn(Option<String>) -> HistoryQueries + use<> {
        let handle = self.handle.clone();
        move |member| {
            BridgeListQueries::history(handle.clone(), BridgeList::History { member }, |rows| {
                match rows {
                    BridgeListRows::History { rows } => rows,
                    BridgeListRows::SearchAlbums { .. } => {
                        unreachable!("the history subscription returns history rows")
                    }
                }
            })
        }
    }

    pub fn rename_profile(
        &self,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.settings.clone().rename_profile(name)
    }
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
impl Library<AppHandle> {
    pub fn work_counts(&self) -> (u64, u64) {
        (
            bae_gpui_bae_kit::core_work_count(self.handle.clone()),
            bae_gpui_bae_kit::undelivered_live_query_changes(self.handle.clone()),
        )
    }
}

macro_rules! work_reads {
    ($($method:ident => $value:ty),+ $(,)?) => {
        impl<H: LibrarySessionHandle> WorkPageReads for Library<H> {
            $(
                fn $method(&self, id: String) -> Result<KeyedDetailQuery<String, $value>, BridgeError> {
                    self.people.$method(id)
                }
            )+
        }
    };
}

work_reads! {
    subscribe_work_head => BridgeWorkSummary,
    subscribe_work_parts => Vec<BridgeWorkSummary>,
    subscribe_work_releases => Vec<BridgeWorkReleaseSummary>,
    subscribe_work_tracks => Vec<BridgeTrackRow>,
    subscribe_work_sections => BridgeWorkSections,
}

macro_rules! people_calls {
    (
        reads { $(fn $read:ident($($arg:ident: $ty:ty),*) -> $value:ty;)+ }
        lists { $(fn $list:ident($($list_arg:ident: $list_ty:ty),*) -> $row:ty;)+ }
        calls { $(fn $call:ident($($call_arg:ident: $call_ty:ty),*) -> $result:ty;)+ }
    ) => {
        impl<H: LibrarySessionHandle> Library<H> {
            $(
                pub fn $read(&self, $($arg: $ty),*) -> Result<$value, BridgeError> {
                    self.people.$read($($arg),*)
                }
            )+
            $(
                pub fn $list(&self, $($list_arg: $list_ty),*) -> BridgeListQueries<$row> {
                    self.people.clone().$list($($list_arg),*)
                }
            )+
            $(
                pub fn $call(&self, $($call_arg: $call_ty),*) -> impl Future<Output = Result<$result, BridgeError>> + Send + use<H> {
                    let people = self.people.clone();
                    async move { people.$call($($call_arg),*).await }
                }
            )+

            pub fn save_person(
                &self,
                id: String,
                draft: &PersonEditDraft,
                pending_name: Option<String>,
            ) -> impl Future<Output = Result<(), BridgeError>> + Send + use<H> {
                self.people.clone().save(id, draft, pending_name)
            }
        }
    };
}

people_calls! {
    reads {
        fn person_head(id: String) -> KeyedDetailQuery<String, BridgePersonHead>;
        fn person_sections(id: String, tiles_per_row: u64) -> Arc<PulledValues<BridgePersonSections>>;
        fn person_shown_text(id: String, language: String) -> Arc<PulledValues<BridgePersonShownText>>;
        fn person_edit_text(request: BridgePersonEditTextRequest) -> KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>;
        fn person_pictures(id: String) -> Arc<PulledValues<BridgePersonPictures>>;
        fn person_picture(id: String, picture_id: String) -> Arc<PulledValues<Option<BridgePersonPicture>>>;
        fn source_picture_kept(id: String, url: String) -> Arc<PulledValues<bool>>;
        fn merge_preview(id: String, other_id: String) -> Arc<PulledValues<Option<BridgeMergePreview>>>;
    }
    lists {
        fn artist_search(text: String) -> BridgeArtistSearchResult;
        fn person_albums(id: String, section: BridgePersonSectionKind) -> BridgeAlbumAppearance;
        fn person_members(id: String, section: BridgePersonSectionKind) -> BridgePersonMember;
        fn person_works(id: String) -> BridgePersonWork;
        fn merge_finder(id: String, text: String) -> BridgeMergeCandidate;
    }
    calls {
        fn source_menus(id: String, language: Option<String>) -> Arc<PulledValues<BridgePersonSourceMenus>>;
        fn source_pictures(id: String) -> Arc<PulledValues<BridgePersonSourcePictures>>;
        fn catalog_artist_search(catalog: BridgeLookupCatalog, name: String) -> Arc<PulledValues<BridgeCatalogSearchState>>;
        fn catalog_people(name: String) -> Arc<PulledValues<BridgeCatalogPeopleState>>;
        fn picture_bytes(url: String) -> Vec<u8>;
        fn keep_person_picture(id: String, bytes: Vec<u8>) -> String;
        fn set_main_person_picture(id: String, picture: String) -> ();
        fn remove_person_picture(id: String, picture: String) -> ();
        fn link_person_catalog_record(id: String, catalog: BridgeLookupCatalog, record: String) -> ();
        fn keep_person_source_picture(id: String, url: String) -> String;
        fn merge_people(id: String, other: String, kept: BridgeKeptName) -> ();
    }
}
