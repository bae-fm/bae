//! Services and stores for opening libraries, running app actions and reading screens.

mod album_details_reads;
mod album_page_reader;
mod album_search;
mod app_service;
mod async_subscription_reader;
mod bootstrap_code_form;
mod bridge_list_queries;
mod cast;
pub mod cast_start;
mod cast_store;
mod cloud_providers;
mod command_answer;
mod common_subscriptions;
mod config_store;
mod detail_reader;
mod device_storage;
mod device_time_zone;
mod downloads;
mod drawn_list_place;
mod elapsed_anchor;
#[cfg(debug_assertions)]
mod fixed_value;
mod history_store;
mod host_wiring;
mod image_content;
mod image_core;
mod image_store;
mod import_list_calls;
mod import_reads;
mod keyed_read;
mod launch_problems;
mod library;
mod library_bootstrap;
mod library_bootstrap_host;
mod library_closing_steps;
mod library_create;
mod library_listing;
mod library_loading;
mod library_open_progress;
mod library_projection_store;
mod library_removals;
mod library_session_opener;
mod library_setup_steps;
mod library_startup;
mod lightbox_failure;
mod list_answers;
mod live_search_results;
pub mod media_session;
mod paginated_list;
mod people_reads;
mod person_edit_draft;
mod person_editor_reads;
mod person_sources;
mod person_writes;
mod picture_tile_grid;
mod picture_tile_source;
mod playback;
mod playback_settings;
mod playback_store;
mod playback_value_handler;
mod playlist_writes;
mod preview_audio;
mod progress_step;
mod queue;
mod release_editing;
mod release_editor;
mod source_menu_model;
mod storage_failure;
mod storage_folder_browser;
mod storage_manager;
mod storage_reads;
mod storage_setup;
mod unpin_ask;
mod waiting;
mod work_page_reader;

pub use album_details_reads::AlbumDetailsReads;
pub use album_page_reader::{AlbumGone, AlbumPageReader, AlbumPageReads};
pub use album_search::{album_search_rows, AlbumSearchOpener};
pub use app_service::{AppService, PlaybackReadings};
pub use async_subscription_reader::AsyncSubscriptionReader;
pub use bootstrap_code_form::{
    BootstrapCodeForm, CodeAction, CodeStep, CodeTarget, FinishAgain, RunningCode,
};
pub use bridge_list_queries::{
    BesideRows, BridgeListQueries, LibraryListCount, ListViewDelivery, ListViewQuery, ListWindow,
    PersonSectionEnd,
};
pub use cast::{cast_toggle_action, Cast, CastToggleAction};
pub use cast_start::CastStart;
pub use cast_store::CastStore;
pub use cloud_providers::{app_cloud_providers, decode_app_code};
pub use command_answer::{
    answer_command, answer_while_current, counted_find, report_command, send_command, SectionLoad,
};
pub use common_subscriptions::{
    read, CancelError, CommonSources, CommonSubscriptions, PlaybackSources, ReadError,
    TransferSources,
};
pub use config_store::ConfigStore;
pub use detail_reader::{
    DetailReader, KeyedDetailDelivery, KeyedDetailQuery, KeyedDetailReader, LibraryProjectionState,
};
pub use device_storage::{DeviceStorageCalls, DeviceStorageStore};
pub use device_time_zone::{read_device_zone, DeviceTimeZone, ReadDeviceZone};
pub use downloads::{AppHandleDownloads, Downloads};
pub use drawn_list_place::DrawnListPlace;
pub use elapsed_anchor::ElapsedAnchor;
#[cfg(debug_assertions)]
pub use fixed_value::fixed_value;
pub use history_store::{HistoryCountExtra, HistoryList, HistoryQueries, HistoryStore};
pub use host_wiring::{BaeHost, HostStartError, HostWiring};
pub use image_content::ImageContent;
pub use image_core::ImageCore;
pub use image_store::{ImageFailure, ImageRequest, ImageResult, ImageStore};
pub use import_list_calls::{
    ActionFeed, ImportAnswer, ImportErrorReporter, ImportKeys, ImportListCalls, ImportListQueries,
    ImportSelectionQuery,
};
pub use import_reads::{
    CandidateIdentifyReads, FolderImagesQuery, ImportCandidateQueries, ImportPictureReads,
    InvalidCandidateQueries, SheetLineQueries,
};
pub use keyed_read::{KeyedRead, Shown};
pub use launch_problems::LaunchProblems;
pub use library::{
    AlbumCard, AlbumGridFacts, AlbumGridQueries, AlbumGrouping, AlbumWrites, BrowseQueries,
    Library, LibraryCalls, PendingHeart, PlaylistReads, TrackListReads,
};
pub use library_bootstrap::{BootstrapFinished, LibraryBootstrap};
pub use library_bootstrap_host::{
    BootstrapFollowing, BootstrapOutcome, BootstrapRun, HostSetup, JoinControl, JoinLibrary,
    LibraryBootstrapHost, PreparedSetup, ResetAnswer, ResetLibrary, RestoreLibrary, SetupAnswer,
    UnfinishedSetup,
};
pub use library_closing_steps::LibraryClosingSteps;
pub use library_create::{CreateLibraryForm, LibrarySetup};
pub use library_listing::{LibraryListing, LibraryStandingRead, WelcomeListings};
pub use library_loading::{CallWork, LibraryLoading, LibraryLoadingObject, RestoreFinishing};
pub use library_open_progress::LibraryOpenProgress;
pub use library_projection_store::{LibraryProjectionStore, LibrarySearch};
pub use library_removals::{
    FailedRemoval, LibraryRemovalFinished, LibraryRemovalHost, LibraryRemovalProgress,
    LibraryRemovals, PendingRemoval, RemovalLoss,
};
pub use library_session_opener::{close_library, LibrarySession, LibrarySessionOpener, Outcome};
pub use library_setup_steps::{LibrarySetupObject, LibrarySetupSteps};
pub use library_startup::{LibraryStartup, OpenAnswer, OpenedHandle, StartupAnswer};
pub use lightbox_failure::LightboxFailure;
pub use live_search_results::{ArtistSearchResults, LiveSearchResults};
pub use paginated_list::{ListAnchor, ListFollowedMarkAnswered, ListReadFailed, PaginatedList};
pub use people_reads::{ListingWindow, PeopleLists, PeopleWindow, PersonReads};
pub use person_edit_draft::PersonEditDraft;
pub use person_editor_reads::PersonEditorReads;
pub use person_sources::PersonSources;
pub use person_writes::PersonWrites;
pub use picture_tile_grid::{PictureTileGrid, PictureTileKey};
pub use picture_tile_source::PictureTileSource;
pub use playback::{AppHandlePlayback, Playback};
pub use playback_settings::PlaybackSettings;
pub use playback_store::{
    CurrentTrack, NowPlaying, PlaybackControls, PlaybackLevel, PlaybackRepeat, PlaybackStore,
    QueueItemsAdded, UpcomingList, UpcomingQueries,
};
pub use playlist_writes::PlaylistWrites;
pub use preview_audio::PreviewAudio;
pub use progress_step::ProgressStep;
pub use queue::Queue;
pub use release_editing::{
    CatalogApply, ReleaseEditForm, ReleaseEditPartCalls, ReleaseEditRead, ReleaseEditing,
    ReleaseFormChange, SavedReleaseEdit,
};
pub use release_editor::ReleaseEditor;
pub use source_menu_model::{SourceMenuAnswer, SourceMenuLine, SourceMenuModel, SourceMenuRow};
pub use storage_folder_browser::{
    StorageFolderBrowser, StorageFolderEvent, StorageFolderListing, StorageFolderOperations,
    StorageFolderProblem, StorageFolderProvider, StorageFolderWork,
};
pub use storage_manager::{
    StorageListRequest, StorageManagerReads, StorageManagerStore, StorageQueues,
    StorageSelectionQuery,
};
pub use storage_reads::{ReleaseFilesReader, SelectedFile, StorageInspector, StorageReads};
pub use storage_setup::{
    StorageSetupEnd, StorageSetupFollowing, StorageSetupRun, StorageSetupRunner,
};
pub use unpin_ask::{UnpinAnswer, UnpinAsk, UnpinStep};
pub use work_page_reader::{WorkPageReader, WorkPageReads, WorkPageValue, WorkReadFailed};

use std::future::Future;
use std::sync::Arc;

use bae_bridge::{
    AppHandle, ArtworkAnalyzerCallback, BridgeAskedLibraryListing, BridgeHost,
    BridgeLibraryClosing, BridgeLibraryLoading, BridgeLibraryOpening, BridgeLibraryRemoval,
    BridgeLibrarySetup, FastValueStream, OpenedLibrary,
};
use bae_bridge_playback::BridgePlayback;
use bae_bridge_shared::{BridgeError, BridgeLibraryStanding, BridgeOpenError};
use bae_gpui_bae_kit::{
    BridgeCancellation, BridgeConfig, BridgeFastValueChange, BridgePlaylists,
    BridgeRecordedStorage, BridgeSaving, BridgeSettings, BridgeTrackBufferedChange,
    BridgeTransfersFastValueChange, TrackBufferedStream, TransfersFastValueStream,
};
use bae_gpui_bae_kit_store::{pulled, FastStream, PulledValues};

/// The host makes the progress objects before the opener starts the blocking work.
pub trait LibraryHost: Send + std::marker::Sync + 'static {
    type Handle: LibrarySessionHandle + LibraryCalls;
    type Opening: LibraryOpening;
    type Setup: LibrarySetupObject;
    type Loading: LibraryLoadingObject<Opening = Self::Opening, Setup = Self::Setup>;

    /// Starts the app: opens the first library on this computer, its unfinished reset or restore
    /// finished first. `cancellation`, or dropping the call, stops finishing a restore.
    fn start_app(
        self: Arc<Self>,
        restore_playback: bool,
        loading: Arc<Self::Loading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = Result<LibraryStartup<OpenAnswer<Self::Handle>>, BridgeError>> + Send;
    /// Opens the library `library_id` as [`Self::start_app`] opens the first one.
    fn open_library(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<Self::Loading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = OpenAnswer<Self::Handle>> + Send;
    /// Signs in to the library's provider again, finishes the reset of `library_id` that stopped
    /// partway through that sign-in, and opens the library. `cancellation`, or dropping the call,
    /// stops the sign-in: a reset under way goes on.
    fn finish_reset_signed_in(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<Self::Loading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> impl Future<Output = OpenAnswer<Self::Handle>> + Send;

    /// The libraries on this computer, and whether they include the one `asked` names.
    fn list_libraries(
        self: Arc<Self>,
        asked: Option<String>,
    ) -> impl Future<Output = Result<BridgeAskedLibraryListing, BridgeError>> + Send;
    fn library_standing(
        self: Arc<Self>,
        library_id: String,
    ) -> impl Future<Output = Result<BridgeLibraryStanding, BridgeError>> + Send;
    fn finish_removals(
        self: Arc<Self>,
        setup: Arc<Self::Setup>,
    ) -> impl Future<Output = BridgeLibraryRemoval> + Send;
    /// A window of the app became active, with a library open or with none: the person may have
    /// changed what bae can reach, which the system tells nobody.
    fn came_to_front(&self);
    fn setup(self: Arc<Self>) -> Arc<Self::Setup>;
    fn opening(self: Arc<Self>) -> Arc<Self::Opening>;
    fn closing(self: Arc<Self>) -> Arc<<Self::Handle as LibrarySessionHandle>::Closing>;
    /// What a call that opens a library is handed.
    fn loading(self: Arc<Self>) -> Arc<Self::Loading>;
}

pub trait LibraryOpening: Send + std::marker::Sync + 'static {
    type Steps: FastStream<Change = BridgeFastValueChange>;
    fn feed_open_steps(&self) -> Arc<Self::Steps>;
}

pub trait LibraryClosing: Send + std::marker::Sync + 'static {
    type Steps: FastStream<Change = BridgeFastValueChange>;
    fn feed_closing_steps(&self) -> Arc<Self::Steps>;
}

/// A create, restore or join has already opened the store.
pub trait PreparedLibrary: Send + std::marker::Sync + 'static {
    type Handle: LibrarySessionHandle;

    fn library_id(&self) -> String;

    /// Blocks while the library starts over the prepared store.
    fn open(&self, restore_playback: bool) -> Result<Arc<Self::Handle>, BridgeOpenError>;
}

pub trait LibrarySessionHandle: Send + std::marker::Sync + 'static {
    type ActivityBars: FastStream<Change = bae_gpui_bae_kit::BridgeFastValueChange>;
    type Transfers: FastStream<Change = BridgeTransfersFastValueChange>;

    fn sync_sources(&self) -> SyncSources<Self::ActivityBars>;
    fn transfer_sources(&self) -> TransferSources<Self::Transfers>;
    type People: PersonReads + PersonEditorReads + PersonSources + PersonWrites + WorkPageReads;
    type Settings: LibrarySettings + DeviceStorageCalls;
    type MembershipReads: MembershipReads + 'static;
    type Closing: LibraryClosing;
    type TrackBuffered: FastStream<Change = BridgeTrackBufferedChange>;
    type Playback: Playback;
    type PreviewAudio: PreviewAudio;
    type Queue: Queue;
    type PlaylistWrites: PlaylistWrites;
    type Cast: Cast;
    type AlbumWrites: AlbumWrites;
    type AlbumPageReads: AlbumPageReads + AlbumDetailsReads;
    type PlaylistReads: PlaylistReads;
    type TrackListReads: TrackListReads;
    type Sync: Sync;
    type Downloads: Downloads;

    fn playback(&self) -> Arc<Self::Playback>;
    fn preview_audio(&self) -> Arc<Self::PreviewAudio>;
    fn queue(&self) -> Arc<Self::Queue>;
    fn playlist_writes(&self) -> Arc<Self::PlaylistWrites>;
    fn cast(&self) -> Arc<Self::Cast>;
    fn album_writes(self: &Arc<Self>) -> Arc<Self::AlbumWrites>;
    fn album_page_reads(&self) -> Arc<Self::AlbumPageReads>;
    fn playlist_reads(self: &Arc<Self>) -> Arc<Self::PlaylistReads>;
    fn track_list_reads(self: &Arc<Self>) -> Arc<Self::TrackListReads>;
    fn sync(&self) -> Arc<Self::Sync>;
    fn downloads(&self) -> Arc<Self::Downloads>;

    fn settings(&self) -> Arc<Self::Settings>;
    fn membership_reads(&self) -> Arc<Self::MembershipReads>;
    fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>);
    fn people(&self) -> Arc<Self::People>;
    fn playback_sources(&self) -> PlaybackSources;
    fn feed_track_buffered(&self) -> Arc<Self::TrackBuffered>;
    fn tell_device_time_zone(&self, zone: DeviceTimeZone) -> Result<(), BridgeError>;
    fn get_uploads_paused(&self) -> impl Future<Output = Result<bool, BridgeError>> + Send;

    fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + Send;
    /// Blocks through shutdown. The handle closes even on failure.
    fn close_library(&self, closing: Option<Arc<Self::Closing>>) -> Result<(), BridgeError>;
}

pub trait LibrarySettings: Send + std::marker::Sync + 'static {
    fn get_saving(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeSaving, BridgeError>> + Send;
    fn get_recorded_storage(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeRecordedStorage, BridgeError>> + Send;
    fn get_config(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeConfig, BridgeError>> + Send;
    fn set_sort_language(
        self: Arc<Self>,
        tag: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn subscribe_config(&self) -> Arc<PulledValues<BridgeConfig>>;
    fn subscribe_saving(&self) -> Arc<PulledValues<BridgeSaving>>;
    fn subscribe_recorded_storage(&self) -> Arc<PulledValues<BridgeRecordedStorage>>;
    fn subscribe_subsonic(&self) -> Arc<PulledValues<bae_gpui_bae_kit::BridgeSubsonicView>>;
    fn get_discogs_token(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Option<String>, BridgeError>> + Send;
    /// Ask Discogs about `token` before storing it, and say how that went.
    fn save_discogs_token(
        self: Arc<Self>,
        token: String,
    ) -> impl Future<Output = Result<bae_gpui_bae_kit::BridgeDiscogsSaveOutcome, BridgeError>> + Send;
    /// Ask Discogs again about a token saved while it could not be reached.
    fn revalidate_discogs_token(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

pub struct LibrarySessionSeed {
    pub uploads_paused: bool,
    pub saving: BridgeSaving,
    pub recorded_storage: BridgeRecordedStorage,
}

impl LibrarySessionSeed {
    pub async fn read(
        uploads_paused: bool,
        settings: Arc<impl LibrarySettings>,
    ) -> Result<Self, BridgeError> {
        let saving = settings.clone().get_saving().await?;
        let recorded_storage = settings.get_recorded_storage().await?;
        Ok(Self { uploads_paused, saving, recorded_storage })
    }
}

impl LibraryHost for BridgeHost {
    type Handle = AppHandle;
    type Opening = BridgeLibraryOpening;
    type Setup = BridgeLibrarySetup;
    type Loading = BridgeLibraryLoading;

    async fn start_app(
        self: Arc<Self>,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> Result<LibraryStartup<OpenAnswer<AppHandle>>, BridgeError> {
        Ok(BridgeHost::start_app(self, restore_playback, loading, cancellation).await?.into())
    }

    async fn open_library(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> OpenAnswer<AppHandle> {
        BridgeHost::open_library(self, library_id, restore_playback, loading, cancellation)
            .await
            .map(Into::into)
    }

    async fn finish_reset_signed_in(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        loading: Arc<BridgeLibraryLoading>,
        cancellation: Arc<BridgeCancellation>,
    ) -> OpenAnswer<AppHandle> {
        BridgeHost::finish_reset_signed_in(
            self,
            library_id,
            restore_playback,
            loading,
            cancellation,
        )
        .await
        .map(Into::into)
    }

    fn list_libraries(
        self: Arc<Self>,
        asked: Option<String>,
    ) -> impl Future<Output = Result<BridgeAskedLibraryListing, BridgeError>> + Send {
        BridgeHost::list_libraries_asking(self, asked)
    }

    fn library_standing(
        self: Arc<Self>,
        library_id: String,
    ) -> impl Future<Output = Result<BridgeLibraryStanding, BridgeError>> + Send {
        BridgeHost::library_standing(self, library_id)
    }

    fn finish_removals(
        self: Arc<Self>,
        setup: Arc<Self::Setup>,
    ) -> impl Future<Output = BridgeLibraryRemoval> + Send {
        BridgeHost::finish_removals(self, setup)
    }

    fn came_to_front(&self) {
        BridgeHost::came_to_front(self);
    }

    fn setup(self: Arc<Self>) -> Arc<Self::Setup> {
        BridgeLibrarySetup::new(self)
    }

    fn opening(self: Arc<Self>) -> Arc<Self::Opening> {
        BridgeLibraryOpening::new(self)
    }

    fn closing(self: Arc<Self>) -> Arc<BridgeLibraryClosing> {
        BridgeLibraryClosing::new(self)
    }

    fn loading(self: Arc<Self>) -> Arc<BridgeLibraryLoading> {
        BridgeLibraryLoading::new(self)
    }
}

impl LibraryOpening for BridgeLibraryOpening {
    type Steps = FastValueStream;

    fn feed_open_steps(&self) -> Arc<Self::Steps> {
        BridgeLibraryOpening::feed_open_steps(self)
    }
}

impl LibraryClosing for BridgeLibraryClosing {
    type Steps = FastValueStream;

    fn feed_closing_steps(&self) -> Arc<Self::Steps> {
        BridgeLibraryClosing::feed_closing_steps(self)
    }
}

impl PreparedLibrary for OpenedLibrary {
    type Handle = AppHandle;

    fn library_id(&self) -> String {
        OpenedLibrary::library_id(self)
    }

    fn open(&self, restore_playback: bool) -> Result<Arc<Self::Handle>, BridgeOpenError> {
        OpenedLibrary::open(self, restore_playback)
    }
}

impl LibrarySessionHandle for AppHandle {
    type ActivityBars = bae_gpui_bae_kit::FastValueStream;
    type Transfers = TransfersFastValueStream;

    fn sync_sources(&self) -> SyncSources<Self::ActivityBars> {
        SyncSources::live(self)
    }

    fn transfer_sources(&self) -> TransferSources<Self::Transfers> {
        TransferSources::live(self)
    }

    type People = bae_bridge_people::BridgePeople;

    fn people(&self) -> Arc<Self::People> {
        AppHandle::people(self)
    }

    type Settings = BridgeSettings;
    type MembershipReads = BridgeSettings;
    type Closing = BridgeLibraryClosing;
    type TrackBuffered = TrackBufferedStream;
    type Playback = AppHandlePlayback;
    type PreviewAudio = BridgePlayback;
    type Queue = BridgePlayback;
    type PlaylistWrites = BridgePlaylists;
    type Cast = BridgePlayback;
    type AlbumWrites = AppHandle;
    type AlbumPageReads = bae_bridge_albums::BridgeAlbums;
    type PlaylistReads = AppHandle;
    type TrackListReads = AppHandle;
    type Sync = AppHandleSync;
    type Downloads = AppHandleDownloads;

    fn membership_reads(&self) -> Arc<Self::MembershipReads> {
        AppHandle::settings(self)
    }

    fn playback(&self) -> Arc<Self::Playback> {
        Arc::new(AppHandlePlayback::new(
            self.playback(),
            self.playlists(),
            AppHandle::settings(self),
        ))
    }

    fn preview_audio(&self) -> Arc<Self::PreviewAudio> {
        self.playback()
    }

    fn queue(&self) -> Arc<Self::Queue> {
        self.playback()
    }

    fn playlist_writes(&self) -> Arc<Self::PlaylistWrites> {
        self.playlists()
    }

    fn cast(&self) -> Arc<Self::Cast> {
        self.playback()
    }

    fn album_writes(self: &Arc<Self>) -> Arc<Self> {
        self.clone()
    }

    fn album_page_reads(&self) -> Arc<Self::AlbumPageReads> {
        self.albums()
    }

    fn playlist_reads(self: &Arc<Self>) -> Arc<Self> {
        self.clone()
    }

    fn track_list_reads(self: &Arc<Self>) -> Arc<Self> {
        self.clone()
    }

    fn sync(&self) -> Arc<Self::Sync> {
        Arc::new(AppHandleSync::new(AppHandle::sync(self), AppHandle::settings(self)))
    }

    fn downloads(&self) -> Arc<Self::Downloads> {
        Arc::new(AppHandleDownloads::new(self.transfers(), AppHandle::settings(self)))
    }

    fn settings(&self) -> Arc<Self::Settings> {
        AppHandle::settings(self)
    }

    fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        AppHandle::register_artwork_analyzer(self, analyzer);
    }

    fn playback_sources(&self) -> PlaybackSources {
        PlaybackSources::live(self.playback())
    }

    fn feed_track_buffered(&self) -> Arc<Self::TrackBuffered> {
        self.playback().feed_track_buffered()
    }

    fn tell_device_time_zone(&self, zone: DeviceTimeZone) -> Result<(), BridgeError> {
        self.playback().set_local_time_zone(Box::new(zone));
        Ok(())
    }

    fn get_uploads_paused(&self) -> impl Future<Output = Result<bool, BridgeError>> + Send {
        self.sync().get_uploads_paused()
    }

    async fn save_playback(&self) -> Result<(), BridgeError> {
        self.playback().save_playback_state().await
    }

    fn close_library(&self, closing: Option<Arc<Self::Closing>>) -> Result<(), BridgeError> {
        AppHandle::close_library(self, closing)
    }
}

impl LibrarySettings for BridgeSettings {
    fn get_saving(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeSaving, BridgeError>> + Send {
        BridgeSettings::get_saving(self)
    }

    fn get_recorded_storage(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeRecordedStorage, BridgeError>> + Send {
        BridgeSettings::get_recorded_storage(self)
    }

    fn get_config(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeConfig, BridgeError>> + Send {
        BridgeSettings::get_config(self)
    }

    fn set_sort_language(
        self: Arc<Self>,
        tag: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send {
        BridgeSettings::set_sort_language(self, tag)
    }

    fn subscribe_config(&self) -> Arc<PulledValues<BridgeConfig>> {
        pulled!(BridgeSettings::subscribe_config(self))
    }

    fn subscribe_saving(&self) -> Arc<PulledValues<BridgeSaving>> {
        pulled!(BridgeSettings::subscribe_saving(self))
    }

    fn subscribe_recorded_storage(&self) -> Arc<PulledValues<BridgeRecordedStorage>> {
        pulled!(BridgeSettings::subscribe_recorded_storage(self))
    }
    fn subscribe_subsonic(&self) -> Arc<PulledValues<bae_gpui_bae_kit::BridgeSubsonicView>> {
        pulled!(BridgeSettings::subscribe_subsonic(self))
    }
    fn get_discogs_token(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Option<String>, BridgeError>> + Send {
        BridgeSettings::get_discogs_token(self)
    }

    fn save_discogs_token(
        self: Arc<Self>,
        token: String,
    ) -> impl Future<Output = Result<bae_gpui_bae_kit::BridgeDiscogsSaveOutcome, BridgeError>> + Send
    {
        BridgeSettings::save_discogs_token(self, token)
    }

    fn revalidate_discogs_token(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send {
        BridgeSettings::revalidate_discogs_token(self)
    }
}

mod add_device_pairing;
mod s3_key_replacement;

pub use add_device_pairing::{
    AddDeviceCalls, AddDeviceFace, AddDeviceFaceChanged, AddDevicePairing, AddDevicePhase,
    StartedPairing,
};
pub use s3_key_replacement::{S3KeyCalls, S3KeyFailure, S3KeyFields, S3KeyLine, S3KeyReplacement};

mod restore_code_reveal;
mod s3_setup_fields;

pub use restore_code_reveal::{RestoreCodeCalls, RestoreCodeReveal, RestoreCodeState};
pub use s3_setup_fields::{S3SetupField, S3SetupFields, S3SetupKeyRejection};

mod device_cut_off_step;
mod membership_store;
mod settings_read;

pub use device_cut_off_step::{
    confirm_device_cut_off_leaving_step, remove_device_leaving_step, DeviceCutOffRefusal,
    DeviceCutOffStep,
};
pub use membership_store::{MembershipStore, ShownInvite};
pub use settings_read::{SettingsAnswer, SettingsRead};

mod activity_problems;

pub use activity_problems::{ActivityProblemId, ActivityProblems, AppProblem};

mod sync;
mod sync_activity_store;
mod sync_status_store;
mod sync_subscriptions;

pub use sync::{AppHandleSync, Sync, SyncNudges};
pub use sync_activity_store::{SyncActivityRead, SyncActivityStore};
pub use sync_status_store::SyncStatusStore;
pub use sync_subscriptions::SyncSources;

mod membership;

pub use membership::{InviteScreenSync, InviteStorage, MembershipReads};
