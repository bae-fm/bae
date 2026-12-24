use std::sync::{Arc, Mutex, OnceLock};

use crate::membership::MemberView;
use crate::receivers::FakeReceivers;
use crate::session_read::SessionRead;

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, ImageCore, ImportCandidateQueries, ImportListHandle, InvalidCandidateQueries,
    LibraryHost, LibraryListCount, LibrarySessionHandle, LibrarySessionSeed, LibrarySettings,
    PlaybackSources, PreparedLibrary, StorageManagerReads, StorageReads, SyncSources,
    TransferSources, UpcomingQueries,
};
use bae_gpui_services::{desktop_services::DesktopServices, desktop_subscriptions::DesktopSources};

use crate::list_reads::list_reads;
use crate::progress::Progress;
use crate::FakeImages;
use crate::{
    fake_alone, fake_config, fake_library, fake_seed, FakeAlbumBrowse, FakeAlbumCommands,
    FakeAlbums, FakeAnswers, FakeCast, FakeCastSettingWrites, FakeClosing, FakeOpening, FakePeople,
    FakePeopleFixtures, FakePlayback, FakePlaylistWrites, FakePlaylists, FakePreviewAudio,
    FakeQueue, FakeSearch, FakeTrackLists, OwedAnswers, RecordedCall,
};

use bae_gpui_bae_kit_store::PulledValues;

use crate::{storage::StockStorage, FakeStream};

pub struct FakeBridgeHost {
    pub line: OwedAnswers,
    pub libraries: Vec<Arc<FakeLibrary>>,
    pub discovery: Result<(), BridgeError>,
    pub unfinished: Result<Option<BridgeUnfinishedRemoval>, BridgeError>,
    pub finish_removal: Result<(), BridgeError>,
    pub removals: crate::FakeLibraryRemovals,
    pub bootstrap: crate::FakeBootstrap,
    pub(super) creations: crate::library_setup::FakeLibraryCreations,
    lost_discovery: OnceLock<BridgeError>,
}

impl FakeBridgeHost {
    pub fn empty_device() -> Self {
        Self {
            line: OwedAnswers::default(),
            libraries: Vec::new(),
            discovery: Ok(()),
            unfinished: Ok(None),
            finish_removal: Ok(()),
            removals: crate::FakeLibraryRemovals::default(),
            bootstrap: crate::FakeBootstrap::default(),
            creations: Default::default(),
            lost_discovery: Default::default(),
        }
    }

    /// Fails each later read of the libraries.
    pub fn lose_discovery(&self, error: BridgeError) {
        self.lost_discovery.set(error).expect("the libraries are lost once");
    }

    pub fn device_with_a_library() -> Self {
        Self::with_library(FakeLibrary::new("library-1"))
    }

    pub fn with_library(library: FakeLibrary) -> Self {
        Self { libraries: vec![Arc::new(library)], ..Self::empty_device() }
    }

    pub fn prepared(&self, library: Arc<FakeLibrary>) -> FakePreparedLibrary {
        FakePreparedLibrary { line: self.line.clone(), library }
    }
}

impl LibraryHost for FakeBridgeHost {
    type Handle = FakeAppHandle;
    type Opening = FakeOpening;
    type Setup = crate::FakeLibrarySetup;

    async fn list_libraries(
        self: Arc<Self>,
        asked: Option<String>,
    ) -> Result<BridgeAskedLibraryListing, BridgeError> {
        self.line
            .call("list_libraries", "", || {
                self.discovery.clone()?;
                if let Some(error) = self.lost_discovery.get() {
                    return Err(error.clone());
                }
                let created = self.creations.created();
                let libraries: Vec<_> = self
                    .libraries
                    .iter()
                    .chain(&created)
                    .filter(|library| !self.removals.is_removed(&library.library.id))
                    .map(|library| library.library.clone())
                    .collect();
                let listing = BridgeLibraryListing {
                    has_libraries: !libraries.is_empty(),
                    libraries,
                    active_neighbors: None,
                };
                let asked = asked.map(|id| BridgeAskedLibrary {
                    listed: listing.libraries.iter().any(|library| library.id == id),
                    id,
                });
                Ok(BridgeAskedLibraryListing { listing, asked })
            })
            .await
    }

    async fn unfinished_removal(
        self: Arc<Self>,
    ) -> Result<Option<BridgeUnfinishedRemoval>, BridgeError> {
        self.line.call("unfinished_removal", "", || self.unfinished.clone()).await
    }

    async fn library_standing(
        self: Arc<Self>,
        id: String,
    ) -> Result<BridgeLibraryStanding, BridgeError> {
        self.line
            .call("library_standing", &id, || {
                let created = self.creations.created();
                self.libraries
                    .iter()
                    .chain(&created)
                    .find(|library| library.library.id == id)
                    .expect("The fixture supplies the selected library")
                    .standing
                    .clone()
            })
            .await
    }

    async fn finish_removals(self: Arc<Self>, setup: Arc<Self::Setup>) -> Result<(), BridgeError> {
        setup.deliver_step(BridgeFastValue::SetupProgress {
            progress: BridgeSetupProgress::new(BridgeSetupStep::FinishingRemovals, 0, 0),
        });
        let result = self
            .line
            .call("finish_removals", "", || {
                self.removals.next_finishing().unwrap_or_else(|| self.finish_removal.clone())
            })
            .await;
        setup.clear_steps();
        result
    }

    fn setup(self: Arc<Self>) -> Arc<Self::Setup> {
        let setup = crate::FakeLibrarySetup::new(&self.line);
        self.bootstrap.follow_setup(&setup);
        setup
    }

    fn opening(self: Arc<Self>) -> Arc<FakeOpening> {
        Arc::new(FakeOpening(Progress::new(&self.line, "opening")))
    }

    fn closing(self: Arc<Self>) -> Arc<FakeClosing> {
        Arc::new(FakeClosing(Progress::new(&self.line, "closing")))
    }

    async fn open_library(
        self: Arc<Self>,
        library_id: String,
        restore_playback: bool,
        opening: Arc<FakeOpening>,
        _: &gpui::BackgroundExecutor,
    ) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        let request =
            RecordedCall::new("open_library", &format!("{library_id}, {restore_playback}"));
        let created = self.creations.created();
        let Some(library) =
            self.libraries.iter().chain(&created).find(|fixture| fixture.library.id == library_id)
        else {
            self.line.unexpected(request);
        };
        opening.0.publish(
            library
                .open_steps
                .iter()
                .cloned()
                .map(|progress| BridgeFastValue::OpenProgress { progress }),
        );
        let session = self.line.answer_open(request).await;
        if !library.open_steps.is_empty() {
            opening.0.clear();
        }
        library.start(session)
    }
}

pub struct FakePreparedLibrary {
    line: OwedAnswers,
    library: Arc<FakeLibrary>,
}

impl PreparedLibrary for FakePreparedLibrary {
    type Handle = FakeAppHandle;

    fn library_id(&self) -> String {
        self.library.library.id.clone()
    }

    fn open(&self, restore_playback: bool) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        self.library.start(
            self.line.begin_session(&RecordedCall::new("open", &restore_playback.to_string())),
        )
    }
}

pub struct FakeLibrary {
    pub library: BridgeLibrary,
    pub standing: Result<BridgeLibraryStanding, BridgeError>,
    /// What the sync status read answers first.
    pub sync_shown: BridgeSyncShown,
    pub config: Result<BridgeConfig, BridgeError>,
    pub config_edit: Result<(), BridgeError>,
    config_refusals: Arc<Mutex<Vec<BridgeError>>>,
    pub(super) download_counts: Mutex<SessionRead<BridgeDownloadCounts>>,
    pub(super) device_storage: Arc<Mutex<SessionRead<BridgeDeviceStorage>>>,
    pub seed: Result<LibrarySessionSeed, BridgeError>,
    pub open: Result<(), BridgeOpenError>,
    /// What the next open fails with; the opens after it answer `open`.
    pub first_open: Mutex<Option<BridgeOpenError>>,
    pub close: Result<(), BridgeError>,
    /// What each save of playback answers. Core handles a save before it shuts playback down, so
    /// a refused one answers even when the library closed meanwhile.
    pub save_playback: Result<(), BridgeError>,
    pub open_steps: Vec<BridgeOpenProgress>,
    pub closing_steps: Vec<BridgeClosingProgress>,
    members: Arc<Mutex<MemberView>>,
    receivers: Mutex<FakeReceivers>,
    /// Whether a receiver's owner decides whether to accept a cast, which a test holds in a
    /// `receiver_decision` call.
    pub receiver_owner_decides: bool,
    artwork_analyzers: Mutex<Vec<Arc<dyn ArtworkAnalyzerCallback>>>,
    pub people: Arc<FakePeopleFixtures>,
    pub images: FakeImages,
    pub membership: Result<BridgeMembership, BridgeError>,
    pub browse: FakeAlbumBrowse,
    pub albums: FakeAlbums,
    pub galleries: Arc<FakeAnswers<BridgeReleaseGalleryRequest, Option<BridgeReleaseGallery>>>,
    pub album_writes: FakeAlbumCommands,
    pub playlists: FakePlaylists,
    pub history: Arc<crate::FakeHistory>,
    pub track_lists: FakeTrackLists,
    pub tracks_of_choices: Option<Result<Vec<String>, BridgeError>>,
    /// What each start of playback answers.
    pub play: Option<Result<BridgePlayOutcome, BridgeError>>,
    /// What each write of a playback setting answers.
    pub playback_write: Option<Result<(), BridgeError>>,
    /// What the playback read answers first.
    pub playback: BridgePlaybackValueState,
    /// What each add to the queue answers.
    pub queue_add: Option<Result<Option<std::num::NonZeroU32>, BridgeError>>,
    /// What each other write of the queue answers, and what a reorder answers.
    pub queue_edit: Option<Result<(), BridgeError>>,
    pub queue_move: Option<Result<bool, BridgeError>>,
    /// The context's upcoming entries, which the upcoming list reads, reversed
    /// while shuffled, or what its reads fail with; without them opening the
    /// list fails the test.
    pub upcoming: Option<Result<Vec<BridgeQueueEntry>, BridgeError>>,
    /// What making a playlist answers: the new playlist's id.
    pub playlist_create: Option<Result<String, BridgeError>>,
    /// The tracks that the upcoming list's reads opened from now on answer in
    /// place of `upcoming`, once a test gives them.
    pub upcoming_again: Arc<Mutex<Option<Vec<BridgeQueueEntry>>>>,
    /// What each other write of a playlist answers.
    pub playlist_write: Option<Result<(), BridgeError>>,
    /// The error with which core refuses to queue a pin.
    pub pin_refusal: Option<BridgeError>,
    /// What the Up Next read answers first.
    pub up_next: Result<Vec<BridgeQueueEntry>, BridgeError>,
    /// The repeat mode the queue is in as the library opens.
    pub repeat_mode: BridgeRepeatMode,
    /// What the import list's reads and calls answer.
    pub import_list: crate::import_list::FakeImportListFixtures,
    /// What the rating systems read answers first.
    pub ratings: Result<BridgeRatingSystems, BridgeError>,
    /// What each rename of the library answers.
    pub rename: Result<(), BridgeError>,
    /// The admin changes that show with the library's name.
    pub admin_changes: BridgeAdminChanges,
    /// The pairing that Add device starts.
    pub pairing: BridgeAddDevice,
    /// Fills the open library's storage, which otherwise has no releases.
    pub storage: Option<StockStorage>,
}

impl FakeLibrary {
    /// Core's answer to the read of the download counts: an empty queue that
    /// is held back by the wait, or why the read failed.
    pub fn answer_download_counts(&self, answer: Result<Option<BridgeQueueWait>, BridgeError>) {
        let counts = answer.map(|wait| BridgeDownloadCounts {
            total: BridgeDownloadProgress { queued: 0, active: 0, failed: 0 },
            has_entries: false,
            has_failures: false,
            wait,
        });
        self.download_counts.lock().unwrap().deliver(counts);
    }

    /// What this computer keeps for the library, or why core could not
    /// measure it.
    pub fn publish_device_storage(&self, storage: Result<BridgeDeviceStorage, BridgeError>) {
        self.device_storage.lock().unwrap().deliver(storage);
    }

    /// Fails the open measurements, and answers a new one as before.
    pub fn fail_device_storage(&self, error: BridgeError) {
        self.device_storage.lock().unwrap().fail(error);
    }

    pub fn new(id: &str) -> Self {
        let person = BridgeMemberRef {
            member: "member-1".into(),
            name: "First".into(),
            initials: "F".into(),
            avatar_version: None,
        };
        let people = fake_alone(person);
        Self {
            library: fake_library(id),
            standing: Ok(crate::library_setup::local_standing()),
            sync_shown: crate::sync::not_synced(),
            config: Ok(fake_config(id)),
            config_edit: Ok(()),
            config_refusals: Arc::default(),
            download_counts: Mutex::new(SessionRead::new(Ok(BridgeDownloadCounts {
                total: BridgeDownloadProgress { queued: 0, active: 0, failed: 0 },
                has_entries: false,
                has_failures: false,
                wait: None,
            }))),
            device_storage: Arc::new(Mutex::new(SessionRead::new(Err(BridgeError::internal(
                "The fixture needs device storage usage",
            ))))),
            seed: Ok(fake_seed()),
            open: Ok(()),
            first_open: Mutex::new(None),
            close: Ok(()),
            save_playback: Ok(()),
            open_steps: Vec::new(),
            closing_steps: Vec::new(),
            artwork_analyzers: Mutex::default(),
            people: Arc::default(),
            images: FakeImages::default(),
            browse: FakeAlbumBrowse::new(OwedAnswers::default(), no_rows, Vec::new()),
            albums: FakeAlbums::default(),
            galleries: Arc::default(),
            album_writes: FakeAlbumCommands {
                line: OwedAnswers::default(),
                write: None,
                suggested_name: None,
            },
            playlists: FakePlaylists {
                readers: Default::default(),
                line: OwedAnswers::default(),
                rows: Vec::new(),
                add_targets: Vec::new(),
                can_create: BridgeCanCreatePlaylist { can_create: false },
                pages: Arc::default(),
            },
            track_lists: FakeTrackLists { line: OwedAnswers::default(), range: None },
            history: Arc::default(),
            tracks_of_choices: None,
            play: None,
            playback_write: None,
            playback: BridgePlaybackValueState::Stopped,
            queue_add: None,
            queue_edit: None,
            queue_move: None,
            upcoming: None,
            playlist_create: None,
            upcoming_again: Arc::default(),
            playlist_write: None,
            pin_refusal: None,
            up_next: Ok(Vec::new()),
            repeat_mode: BridgeRepeatMode::Off,
            import_list: crate::import_list::FakeImportListFixtures::empty_library(),
            ratings: Ok(BridgeRatingSystems {
                albums: BridgeRatingSystem::Stars,
                tracks: BridgeRatingSystem::Stars,
                can_change: false,
            }),
            rename: Ok(()),
            admin_changes: BridgeAdminChanges { changes: Vec::new(), any: false },
            pairing: BridgeAddDevice {
                id: "1".into(),
                code: "PAIR-CODE".into(),
                qr_text: "PAIR-CODE".into(),
            },
            storage: None,
            membership: Ok(BridgeMembership {
                members: vec![people
                    .own
                    .as_ref()
                    .expect("The fixture has an owner")
                    .membership
                    .clone()],
                self_is_admin: true,
            }),
            receivers: Mutex::default(),
            receiver_owner_decides: false,
            members: Arc::new(Mutex::new(MemberView::new(
                Some(Ok(people)),
                Ok(BridgeMembership { members: Vec::new(), self_is_admin: false }),
            ))),
        }
    }

    pub fn artwork_analyzers(&self) -> Vec<Arc<dyn ArtworkAnalyzerCallback>> {
        self.artwork_analyzers.lock().unwrap().clone()
    }

    /// Has the next settings write to return fail with `refusal`, and the ones after it succeed.
    pub fn refuse_next_settings_write(&self, refusal: BridgeError) {
        self.config_refusals.lock().unwrap().push(refusal);
    }

    /// Has core list `receivers`, playback on the one marked as cast to.
    pub fn set_receivers(&self, receivers: Vec<BridgeListedCastReceiver>) {
        self.receivers.lock().unwrap().publish(receivers);
    }

    pub fn delay_members(&mut self) {
        self.members.lock().unwrap().current = None;
    }

    /// What the membership reads that start from now on answer. The reads already running hear
    /// nothing of it.
    pub fn answer_next_membership(&self, answer: Result<BridgeMembership, BridgeError>) {
        self.members.lock().unwrap().answer_next_membership(answer);
    }

    pub fn set_members(&self, answer: Result<BridgeMembersView, BridgeError>) {
        self.members.lock().unwrap().publish(answer);
    }

    fn start(
        self: &Arc<Self>,
        session: Result<OwedAnswers, BridgeError>,
    ) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        let session = session.map_err(|error| BridgeOpenError::Failed { error })?;
        let first = self.first_open.lock().unwrap().take();
        if let Some(error) = first.map_or_else(|| self.open.clone().err(), Some) {
            session.close();
            return Err(error);
        }
        let settings = Arc::new(FakeSettings::new(session.clone(), self.clone()));
        Ok(Arc::new(FakeAppHandle {
            importer: crate::FakeImporter::for_settings(settings.clone()),
            desktop: crate::FakeDesktopReads::new(session.clone()),
            browse: self.browse.for_session(session.clone()),
            search: Arc::new(FakeSearch::new(session.clone())),
            albums: self.albums.for_session(session.clone()),
            album_writes: self.album_writes.for_session(session.clone()),
            playlists: self.playlists.for_session(session.clone()),
            track_lists: self.track_lists.for_session(session.clone()),
            people: Arc::new(FakePeople::new(session.clone(), self.people.clone())),
            images: self.images.for_session(session.clone()),
            history: self.history.clone(),
            storage: crate::FakeStorage::stocked(session.clone(), self.storage.as_ref()),
            settings,
        }))
    }
}

pub struct FakeAppHandle {
    pub(super) browse: Arc<FakeAlbumBrowse>,
    pub(super) search: Arc<FakeSearch>,
    albums: Arc<FakeAlbums>,
    album_writes: Arc<FakeAlbumCommands>,
    playlists: Arc<FakePlaylists>,
    track_lists: Arc<FakeTrackLists>,
    pub(super) people: Arc<FakePeople>,
    pub(super) history: Arc<crate::FakeHistory>,
    pub(super) settings: Arc<FakeSettings>,
    storage: crate::FakeStorage,
    images: Arc<FakeImages>,
    importer: Arc<crate::FakeImporter>,
    desktop: Arc<crate::FakeDesktopReads>,
}

impl FakeAppHandle {
    /// The reads that the desktop subscriptions follow, for the test to answer.
    pub fn desktop(&self) -> &crate::FakeDesktopReads {
        &self.desktop
    }

    #[cfg(test)]
    pub(super) fn answers(&self) -> &OwedAnswers {
        &self.settings.line
    }

    /// The search that `library_search` opens, for the test to answer.
    pub fn search(&self) -> &FakeSearch {
        &self.search
    }

    pub fn sync(&self) -> Arc<crate::FakeSync> {
        self.settings.sync()
    }
}

impl FakeAppHandle {
    pub(super) async fn answer_removal(
        &self,
        removals: &crate::FakeLibraryRemovals,
        closing: &FakeClosing,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        let library = &self.settings.library;
        closing.0.publish(
            library
                .closing_steps
                .iter()
                .cloned()
                .map(|progress| BridgeFastValue::ClosingStep { progress }),
        );
        let result = self
            .settings
            .line
            .call("remove_library", &library.library.id, || removals.remove(&library.library.id))
            .await;
        closing.0.clear();
        if result.is_ok() {
            self.settings.line.close();
        }
        result
    }
}

impl LibrarySessionHandle for FakeAppHandle {
    type ActivityBars = FakeStream<BridgeFastValueChange>;
    type Transfers = FakeStream<BridgeTransfersFastValueChange>;

    fn sync_sources(&self) -> SyncSources<Self::ActivityBars> {
        self.sync().sync_sources()
    }

    fn transfer_sources(&self) -> TransferSources<Self::Transfers> {
        let line = &self.settings.line;
        let outbox = crate::FakeOutbox::new(line);
        let download_releases = FakeStream::new(line, "feed_download_transfers");
        self.storage.transfers.start_library(&outbox, &download_releases);
        TransferSources {
            uploads_paused: self.sync().subscribe_uploads_paused(),
            download_counts: self
                .settings
                .library
                .download_counts
                .lock()
                .unwrap()
                .subscribe(line, "subscribe_download_counts"),
            upload_releases: outbox.releases,
            upload_total: outbox.total,
            download_releases,
        }
    }

    type People = FakePeople;

    fn people(&self) -> Arc<Self::People> {
        self.people.clone()
    }

    type Settings = FakeSettings;
    type MembershipReads = crate::FakeMemberSettings;
    type Closing = FakeClosing;
    type TrackBuffered = FakeStream<BridgeTrackBufferedChange>;
    type Playback = FakePlayback;
    type PreviewAudio = FakePreviewAudio;
    type Queue = FakeQueue;
    type PlaylistWrites = FakePlaylistWrites;
    type Cast = FakeCast;
    type Sync = crate::FakeAppHandleSync;
    type Downloads = crate::FakeAppHandleDownloads;

    fn membership_reads(&self) -> Arc<Self::MembershipReads> {
        self.settings.members.clone()
    }

    fn playback(&self) -> Arc<FakePlayback> {
        let library = &self.settings.library;
        Arc::new(FakePlayback {
            line: self.settings.line.clone(),
            write: library.playback_write.clone(),
            play: library.play.clone(),
            settings: Some(self.settings.clone()),
        })
    }

    fn preview_audio(&self) -> Arc<FakePreviewAudio> {
        Arc::new(FakePreviewAudio { line: self.settings.line.clone(), ..Default::default() })
    }

    fn queue(&self) -> Arc<FakeQueue> {
        let library = &self.settings.library;
        let line = self.settings.line.clone();
        let again = library.upcoming_again.clone();
        let upcoming =
            library.upcoming.clone().map(|rows| upcoming_reads(line.clone(), rows, again));
        Arc::new(FakeQueue {
            line,
            add: library.queue_add.clone(),
            edit: library.queue_edit.clone(),
            move_entry: library.queue_move.clone(),
            upcoming,
        })
    }

    fn playlist_writes(&self) -> Arc<FakePlaylistWrites> {
        let create = self.settings.library.playlist_create.clone();
        let write = self.settings.library.playlist_write.clone();
        Arc::new(FakePlaylistWrites { line: self.settings.line.clone(), create, write })
    }

    fn cast(&self) -> Arc<FakeCast> {
        Arc::new(FakeCast {
            line: self.settings.line.clone(),
            setting_writes: Some(FakeCastSettingWrites::Library(self.settings.clone())),
            owner_decides: self.settings.library.receiver_owner_decides,
            outcome: Some(Ok(())),
            ..Default::default()
        })
    }

    type AlbumWrites = FakeAlbumCommands;
    type AlbumPageReads = FakeAlbums;
    type PlaylistReads = FakePlaylists;
    type TrackListReads = FakeTrackLists;

    fn album_writes(self: &Arc<Self>) -> Arc<FakeAlbumCommands> {
        self.album_writes.clone()
    }

    fn album_page_reads(&self) -> Arc<FakeAlbums> {
        self.albums.clone()
    }

    fn playlist_reads(self: &Arc<Self>) -> Arc<FakePlaylists> {
        self.playlists.clone()
    }

    fn track_list_reads(self: &Arc<Self>) -> Arc<FakeTrackLists> {
        self.track_lists.clone()
    }

    fn sync(&self) -> Arc<Self::Sync> {
        Arc::new(crate::FakeAppHandleSync::new(self.settings.clone()))
    }

    fn downloads(&self) -> Arc<Self::Downloads> {
        Arc::new(crate::FakeAppHandleDownloads::new(self.settings.clone()))
    }

    fn settings(&self) -> Arc<FakeSettings> {
        self.settings.line.record_infallible("settings");
        self.settings.clone()
    }

    fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        self.settings.library.artwork_analyzers.lock().unwrap().push(Arc::from(analyzer));
    }

    fn playback_sources(&self) -> PlaybackSources {
        crate::fake_playback::opening_sources(
            &self.settings.line,
            self.settings.library.playback.clone(),
            self.settings.library.up_next.clone(),
            self.settings.library.repeat_mode.clone(),
            &mut self.settings.library.receivers.lock().unwrap(),
        )
    }

    fn feed_track_buffered(&self) -> Arc<Self::TrackBuffered> {
        FakeStream::new(&self.settings.line, "feed_track_buffered")
    }

    fn tell_device_time_zone(&self, _: DeviceTimeZone) -> Result<(), BridgeError> {
        self.settings.line.record(&RecordedCall::new("set_local_time_zone", ""))
    }

    async fn get_uploads_paused(&self) -> Result<bool, BridgeError> {
        self.settings
            .line
            .call("get_uploads_paused", "", || {
                if let Some(sync) = self.settings.sync.get() {
                    sync.uploads_paused()
                } else {
                    Ok(self.settings.seed()?.uploads_paused)
                }
            })
            .await
    }

    async fn save_playback(&self) -> Result<(), BridgeError> {
        let answered = self.settings.line.call("save_playback", "", || Ok(())).await;
        self.settings.library.save_playback.clone().and(answered)
    }

    fn close_library(&self, closing: Option<Arc<FakeClosing>>) -> Result<(), BridgeError> {
        let request = RecordedCall::new("close_library", &closing.is_some().to_string());
        self.settings.line.record(&request)?;
        if let Some(closing) = closing {
            closing.0.publish(
                self.settings
                    .library
                    .closing_steps
                    .iter()
                    .cloned()
                    .map(|progress| BridgeFastValue::ClosingStep { progress }),
            );
            if !self.settings.library.closing_steps.is_empty() {
                closing.0.clear();
            }
        }
        self.settings.line.close();
        self.settings.library.close.clone()
    }
}

impl ImageCore for FakeAppHandle {
    async fn fetch_library_image_bytes(
        self: &Arc<Self>,
        image: BridgeImageRef,
        pixels: u32,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.images.fetch_library_image_bytes(image, pixels).await
    }

    async fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        pixels: u32,
    ) -> Result<Vec<u8>, BridgeError> {
        self.images.fetch_release_image_bytes(release_id, source, pixels).await
    }

    async fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        pixels: u32,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.images.fetch_remote_image_bytes(image, pixels).await
    }

    async fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        pixels: u32,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> Result<Vec<u8>, BridgeError> {
        self.images.picture(source, pixels, turn).await
    }

    async fn fetch_avatar_bytes(
        self: &Arc<Self>,
        member: String,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.images.fetch_avatar_bytes(member).await
    }

    async fn picture_tiles(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
    ) -> Result<BridgePictureTiles, BridgeError> {
        self.images.picture_tiles(source).await
    }

    async fn picture_tile(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        level: u32,
        x: u32,
        y: u32,
    ) -> Result<Vec<u8>, BridgeError> {
        self.images.picture_tile(source, level, x, y).await
    }
}

impl DesktopServices for FakeAppHandle {
    type Host = FakeBridgeHost;
    type Outputs = crate::outputs::FakeOutputs;
    type Automation = FakeSettings;
    type SubsonicServer = FakeSettings;
    type Export = FakeAlbumCommands;
    type CloudSyncSetup = crate::FakeSync;
    type RatingSystems = crate::FakeRatingSystems;
    type LibraryName = FakeSettings;
    type Importer = crate::FakeImporter;
    type ReleaseEditor = crate::FakeReleaseEditor;
    type ImportPercents = FakeStream<BridgeImportFastValueChange>;

    fn desktop_sources(
        &self,
    ) -> DesktopSources<FakeStream<BridgeTransfersFastValueChange>, Self::ImportPercents> {
        let sources = self.desktop.sources(self.settings.config.subscribe_subsonic());
        self.storage.transfers.start_desktop(&sources);
        sources
    }

    fn import_list(&self, _: Arc<dyn BugReporter>) -> ImportListHandle {
        crate::import_list::FakeImportList::new(
            self.settings.line.clone(),
            self.settings.library.import_list.clone(),
        )
        .handle()
    }

    fn candidate_queries(&self) -> Arc<dyn ImportCandidateQueries> {
        Arc::new(crate::import_candidates::FakeImportCandidateQueries::new(
            self.settings.line.clone(),
        ))
    }

    fn invalid_candidate_queries(&self) -> Arc<dyn InvalidCandidateQueries> {
        Arc::new(crate::import_candidates::FakeInvalidCandidateQueries::new(
            self.settings.line.clone(),
        ))
    }

    fn storage_reads(&self) -> StorageReads {
        self.storage.reads()
    }

    fn storage_manager_reads(&self, _: Arc<dyn BugReporter>) -> StorageManagerReads {
        self.storage.manager_reads()
    }

    fn release_editor(&self) -> Arc<crate::FakeReleaseEditor> {
        Arc::new(crate::FakeReleaseEditor::new(self.settings.line.clone()))
    }

    fn outputs(&self, _: Arc<FakeBridgeHost>) -> Arc<Self::Outputs> {
        Arc::new(crate::outputs::FakeOutputs::new(self.settings.clone()))
    }

    fn automation(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn subsonic(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn export(&self) -> Arc<FakeAlbumCommands> {
        self.album_writes.clone()
    }

    fn cloud_sync_setup(&self) -> Arc<crate::FakeSync> {
        self.sync()
    }

    fn rating_systems_calls(&self) -> Arc<crate::FakeRatingSystems> {
        self.settings.personal.ratings.clone()
    }

    fn library_name_calls(&self) -> Arc<FakeSettings> {
        self.settings.clone()
    }

    fn importer(&self) -> Arc<crate::FakeImporter> {
        self.importer.clone()
    }
}

pub struct FakeSettings {
    pub(super) line: OwedAnswers,
    pub(super) library: Arc<FakeLibrary>,
    recorded_storage: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
    pub config: crate::FakeConfigSettings,
    pub stored: crate::FakeStoredSettings,
    pub members: Arc<crate::FakeMemberSettings>,
    pub personal: crate::FakePersonalSettings,
    sync: OnceLock<Arc<crate::FakeSync>>,
}

impl FakeSettings {
    pub(super) fn new(line: OwedAnswers, library: Arc<FakeLibrary>) -> Self {
        let storage =
            library.seed.as_ref().map(|seed| seed.recorded_storage.clone()).map_err(Clone::clone);
        let saving = library.seed.as_ref().map(|seed| seed.saving.clone()).map_err(Clone::clone);
        library.members.lock().unwrap().seed_membership(library.membership.clone());
        let personal = crate::FakePersonalSettings::new(line.clone(), &library);
        let mut member_reads = crate::FakeMemberReads::default();
        member_reads
            .admin_changes
            .set(BridgeAdminChangePlace::Library, vec![Ok(library.admin_changes.clone())]);
        Self {
            config: crate::FakeConfigSettings::new(
                line.clone(),
                library.config.clone(),
                library.config_edit.clone(),
                library.config_refusals.clone(),
            ),
            stored: crate::FakeStoredSettings::new(line.clone(), saving),
            members: Arc::new(crate::FakeMemberSettings::for_library(
                line.clone(),
                member_reads,
                personal.pairing.clone(),
                library.members.clone(),
            )),
            personal,
            line,
            library,
            recorded_storage: Arc::new(Mutex::new(SessionRead::new(storage))),
            sync: OnceLock::new(),
        }
    }

    /// The library's sync, made on the first call, so a library nobody asks for its sync opens
    /// none of the sync's reads.
    pub(super) fn sync(&self) -> Arc<crate::FakeSync> {
        self.sync
            .get_or_init(|| {
                Arc::new(crate::FakeSync::for_library(
                    &self.line,
                    self.recorded_storage.clone(),
                    self.seed().map(|seed| seed.uploads_paused),
                    self.library.sync_shown.clone(),
                ))
            })
            .clone()
    }

    fn seed(&self) -> Result<&LibrarySessionSeed, BridgeError> {
        self.library.seed.as_ref().map_err(Clone::clone)
    }
}

impl LibrarySettings for FakeSettings {
    async fn get_saving(self: Arc<Self>) -> Result<BridgeSaving, BridgeError> {
        self.stored.get_saving().await
    }

    async fn get_recorded_storage(self: Arc<Self>) -> Result<BridgeRecordedStorage, BridgeError> {
        self.line
            .call("get_recorded_storage", "", || self.recorded_storage.lock().unwrap().get())
            .await
    }

    async fn get_config(self: Arc<Self>) -> Result<BridgeConfig, BridgeError> {
        self.config.get_config().await
    }

    async fn set_sort_language(self: Arc<Self>, tag: String) -> Result<(), BridgeError> {
        self.config.set_sort_language(tag).await
    }

    fn subscribe_config(&self) -> Arc<PulledValues<BridgeConfig>> {
        self.config.subscribe_config()
    }

    fn subscribe_saving(&self) -> Arc<PulledValues<BridgeSaving>> {
        self.stored.subscribe_saving()
    }

    fn subscribe_recorded_storage(&self) -> Arc<PulledValues<BridgeRecordedStorage>> {
        self.recorded_storage.lock().unwrap().subscribe(&self.line, "subscribe_recorded_storage")
    }
    fn subscribe_subsonic(&self) -> Arc<PulledValues<BridgeSubsonicView>> {
        self.config.subscribe_subsonic()
    }
    async fn get_discogs_token(self: Arc<Self>) -> Result<Option<String>, BridgeError> {
        self.config.get_discogs_token().await
    }
    async fn save_discogs_token(
        self: Arc<Self>,
        token: String,
    ) -> Result<BridgeDiscogsSaveOutcome, BridgeError> {
        self.config.save_discogs_token(token).await
    }
    async fn revalidate_discogs_token(self: Arc<Self>) -> Result<(), BridgeError> {
        self.config.revalidate_discogs_token().await
    }
}

fn no_rows(list: BridgeAlbumsList) -> BridgeAlbumsListRows {
    match list {
        BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums { rows: Vec::new() },
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    }
}

/// The upcoming list's queries over `rows`, in each order.
fn upcoming_reads(
    line: OwedAnswers,
    rows: Result<Vec<BridgeQueueEntry>, BridgeError>,
    again: Arc<Mutex<Option<Vec<BridgeQueueEntry>>>>,
) -> Box<dyn Fn(bool) -> UpcomingQueries + Send + Sync> {
    Box::new(move |shuffled| {
        let mut rows = again.lock().unwrap().clone().map_or_else(|| rows.clone(), Ok);
        if let (true, Ok(rows)) = (shuffled, &mut rows) {
            rows.reverse();
        }
        let count = rows.as_ref().map(|rows| rows.len()).map_err(Clone::clone);
        let count = count.map(|rows| LibraryListCount { rows, items: rows, extra: () });
        list_reads(&line, "upcoming", format!("upcoming {shuffled}"), rows, count, None)
    })
}
