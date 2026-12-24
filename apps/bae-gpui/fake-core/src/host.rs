use std::{
    rc::Rc,
    sync::{Arc, Mutex, OnceLock, Weak},
};

use crate::membership::MemberView;
use crate::receivers::FakeReceivers;
use crate::session_read::SessionRead;

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    album_search_rows, AlbumSearchOpener, CandidateIdentifyReads, DeviceTimeZone, ImageCore,
    ImportAnswer, ImportCandidateQueries, ImportListHandle, ImportPictureReads,
    InvalidCandidateQueries, LaunchProblems, LibraryHost, LibrarySessionHandle, LibrarySessionSeed,
    PlaybackSources, PreparedLibrary, StorageManagerReads, StorageReads, SyncSources,
    TransferSources,
};
use bae_gpui_services::{desktop_services::DesktopServices, desktop_subscriptions::DesktopSources};

use crate::progress::Progress;
use crate::FakeImages;
use crate::{
    fake_alone, fake_config, fake_library, fake_seed, FakeAlbumBrowse, FakeAlbumCommands,
    FakeAlbums, FakeAnswers, FakeCast, FakeCastSettingWrites, FakeClosing, FakeOpening, FakePeople,
    FakePeopleFixtures, FakePlayback, FakePlaylistWrites, FakePlaylists, FakePreviewAudio,
    FakeQueue, FakeSearch, FakeSettings, FakeTrackLists, FakeUpcoming, OwedAnswers, RecordedCall,
};

use crate::{storage::StockStorage, FakeStream};
use bae_gpui_bae_kit_store::PulledValues;

pub struct FakeBridgeHost {
    pub line: OwedAnswers,
    pub libraries: Vec<Arc<FakeLibrary>>,
    pub discovery: Result<(), BridgeError>,
    pub unfinished: Result<Option<BridgeUnfinishedRemoval>, BridgeError>,
    pub finish_removal: Result<(), BridgeError>,
    pub removals: crate::FakeLibraryRemovals,
    pub bootstrap: crate::FakeBootstrap,
    /// What the app's launch found wrong.
    pub launch_problems: LaunchProblems,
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
            launch_problems: LaunchProblems::default(),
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

    /// The settings of the library that is open, whose answers a test sets.
    pub fn opened_settings(&self) -> Arc<FakeSettings> {
        self.opened_library().settings.clone()
    }

    /// The session of the library that is open, whose reads a test answers.
    pub fn opened_library(&self) -> Arc<FakeAppHandle> {
        let opened = |library: &Arc<FakeLibrary>| library.session.lock().unwrap().upgrade();
        self.libraries.iter().find_map(opened).expect("a library is open")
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
    /// What the library's sync answers, which its sync takes when it is made.
    pub sync_replies: Mutex<crate::FakeSyncReplies>,
    pub config: Result<BridgeConfig, BridgeError>,
    pub config_edit: Result<(), BridgeError>,
    /// The release the release editor opens on and the form it opens with, for a test that
    /// opens the editor.
    pub release_edit: Mutex<Option<(String, crate::FakeReleaseEditSnapshot)>>,
    pub(super) config_refusals: Arc<Mutex<Vec<BridgeError>>>,
    pub(super) download_counts: Mutex<SessionRead<BridgeDownloadCounts>>,
    pub(super) device_storage: Arc<Mutex<SessionRead<BridgeDeviceStorage>>>,
    /// The stored key and Discogs' answers, which a test changes while the library is open.
    pub discogs: Arc<Mutex<crate::FakeDiscogs>>,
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
    pub(super) members: Arc<Mutex<MemberView>>,
    receivers: Mutex<FakeReceivers>,
    /// Whether a receiver's owner decides whether to accept a cast, which a test holds in a
    /// `receiver_decision` call.
    pub receiver_owner_decides: bool,
    /// How a cast to a receiver ends.
    pub cast_outcome: Result<(), BridgeError>,
    artwork_analyzers: Mutex<Vec<Arc<dyn ArtworkAnalyzerCallback>>>,
    /// The session that opened this library last.
    session: Mutex<Weak<FakeAppHandle>>,
    pub people: Arc<FakePeopleFixtures>,
    pub images: FakeImages,
    pub membership: Result<BridgeMembership, BridgeError>,
    pub browse: FakeAlbumBrowse,
    pub albums: FakeAlbums,
    pub galleries: Arc<FakeAnswers<BridgeReleaseGalleryRequest, Option<BridgeReleaseGallery>>>,
    pub album_writes: FakeAlbumCommands,
    pub playlists: FakePlaylists,
    pub history: Arc<crate::FakeHistory>,
    pub servers: Arc<crate::FakeServers>,
    pub track_lists: FakeTrackLists,
    pub tracks_of_choices: Option<Result<Vec<String>, BridgeError>>,
    /// What each start of playback answers.
    pub play: Option<Result<BridgePlayOutcome, BridgeError>>,
    /// What each write of a playback setting answers.
    pub playback_write: Option<Result<(), BridgeError>>,
    /// What the playback read answers first.
    pub playback: BridgePlaybackValueState,
    /// What the buffered values of the playing track say first.
    pub buffered: Vec<BridgeTrackBufferedChange>,
    /// What each add to the queue answers.
    pub queue_add: Option<Result<Option<std::num::NonZeroU32>, BridgeError>>,
    /// What each other write of the queue answers, and what a reorder answers.
    pub queue_edit: Option<Result<(), BridgeError>>,
    pub queue_move: Option<Result<Option<u64>, BridgeError>>,
    /// The context's upcoming entries, which the upcoming list reads, reversed
    /// while shuffled, or what its reads fail with; without them opening the
    /// list fails the test.
    pub upcoming: Option<Result<Vec<BridgeQueueEntry>, BridgeError>>,
    /// How many of `upcoming`'s entries read, and what the read of the rest fails with.
    pub upcoming_fails_after: Option<(usize, BridgeError)>,
    /// What playback plays from, `None` for a queue with no context.
    pub playing_from: Option<BridgePlaybackContext>,
    /// What making a playlist answers: the new playlist's id.
    pub playlist_create: Option<Result<String, BridgeError>>,
    /// The entries that a test gives the upcoming list in place of `upcoming`.
    pub upcoming_given: FakeUpcoming,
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
    /// The restore code that the library makes, which its settings take as it opens.
    pub restore_code: Mutex<BridgeRestoreCodeShare>,
    /// Fills the open library's storage, which otherwise has no releases.
    pub storage: Option<StockStorage>,
    /// Gives the save formats' fake the answers a test scripts, as the library opens.
    pub script_saving: Option<fn(&crate::FakeStoredSettings)>,
}

impl FakeLibrary {
    /// Core's answer to the read of the download counts: an empty queue that
    /// is held back by the wait, or why the read failed.
    pub fn answer_download_counts(&self, answer: Result<Option<BridgeQueueWait>, BridgeError>) {
        let counts = answer.map(|wait| BridgeDownloadCounts {
            total: BridgeDownloadProgress { queued: 0, active: 0, failed: 0 },
            has_entries: false,
            has_failures: false,
            paused: wait == Some(BridgeQueueWait::Paused),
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
            sync_replies: Mutex::default(),
            config: Ok(fake_config(id)),
            config_edit: Ok(()),
            release_edit: Mutex::default(),
            config_refusals: Arc::default(),
            download_counts: Mutex::new(SessionRead::new(Ok(BridgeDownloadCounts {
                total: BridgeDownloadProgress { queued: 0, active: 0, failed: 0 },
                has_entries: false,
                has_failures: false,
                wait: None,
                paused: false,
            }))),
            device_storage: Arc::new(Mutex::new(SessionRead::new(Err(BridgeError::internal(
                "The fixture needs device storage usage",
            ))))),
            discogs: Arc::default(),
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
                add_targets_failure: None,
                can_create: BridgeCanCreatePlaylist { can_create: false },
                pages: Arc::default(),
            },
            track_lists: FakeTrackLists { line: OwedAnswers::default(), range: None },
            history: Arc::default(),
            servers: Arc::default(),
            tracks_of_choices: None,
            play: None,
            playback_write: None,
            playback: BridgePlaybackValueState::Stopped,
            buffered: Vec::new(),
            queue_add: None,
            queue_edit: None,
            queue_move: None,
            upcoming: None,
            upcoming_fails_after: None,
            playing_from: None,
            playlist_create: None,
            upcoming_given: FakeUpcoming::default(),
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
            restore_code: Mutex::new(BridgeRestoreCodeShare {
                code: "SETU-PCOD-E001".into(),
                masked_groups: vec!["SETU".into(), "••••".into(), "E001".into()],
                qr_text: "SETU-PCOD-E001".into(),
            }),
            storage: None,
            script_saving: None,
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
            cast_outcome: Ok(()),
            session: Mutex::default(),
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

    /// Has core say the volume is `volume`.
    pub fn publish_volume(&self, volume: f32) {
        self.receivers.lock().unwrap().set_volume(volume);
    }

    /// Has core say the preview is in `state`.
    pub fn publish_preview(&self, state: BridgePreviewState) {
        self.receivers.lock().unwrap().set_preview(state);
    }

    /// Has core say playback is in `state`.
    pub fn publish_playback(&self, state: BridgePlaybackValueState) {
        self.receivers.lock().unwrap().set_state(state);
    }

    /// Has core say the lines of what plays and previews are `timeline`.
    pub fn publish_timeline(&self, timeline: BridgePlaybackTimeline) {
        self.receivers.lock().unwrap().set_timeline(timeline);
    }

    /// Has core say playback failed for `failure`.
    pub fn publish_playback_failure(&self, failure: Option<BridgePlaybackErrorReason>) {
        self.receivers.lock().unwrap().set_failure(failure);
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
        let handle = Arc::new(FakeAppHandle {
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
        });
        *self.session.lock().unwrap() = Arc::downgrade(&handle);
        Ok(handle)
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
        let fails_after = library.upcoming_fails_after.clone();
        let upcoming = library
            .upcoming
            .clone()
            .map(|rows| library.upcoming_given.reads(&line, rows, fails_after));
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
            outcome: Some(self.settings.library.cast_outcome.clone()),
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
            self.settings.library.playing_from.clone(),
            self.settings.library.repeat_mode.clone(),
            &mut self.settings.library.receivers.lock().unwrap(),
        )
    }

    fn feed_track_buffered(&self) -> Arc<Self::TrackBuffered> {
        let buffered = FakeStream::new(&self.settings.line, "feed_track_buffered");
        let first = self.settings.library.buffered.clone();
        if !first.is_empty() {
            buffered.owe(Ok(first));
        }
        buffered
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
        slot: BridgePictureSlot,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.images.fetch_library_image_bytes(image, slot).await
    }

    async fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        slot: BridgePictureSlot,
    ) -> Result<Vec<u8>, BridgeError> {
        self.images.fetch_release_image_bytes(release_id, source, slot).await
    }

    async fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        slot: BridgePictureSlot,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.images.fetch_remote_image_bytes(image, slot).await
    }

    async fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> Result<Vec<u8>, BridgeError> {
        self.images.picture(source, slot, turn).await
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
    type Outputs = crate::outputs::FakeOutputs;
    type Automation = FakeSettings;
    type SubsonicServer = FakeSettings;
    type Export = FakeAlbumCommands;
    type CloudSyncSetup = crate::FakeSync;
    type RatingSystems = crate::FakeRatingSystems;
    type LibraryName = FakeSettings;
    type Importer = crate::FakeImporter;
    type ReleaseEditor = crate::FakeReleaseEditor;
    type ReleaseEditing = crate::FakeReleaseEditing;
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

    fn outputs(&self) -> Arc<Self::Outputs> {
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

    fn release_editing(&self) -> Rc<crate::FakeReleaseEditing> {
        let line = self.settings.line.clone();
        let given =
            self.settings.library.release_edit.lock().expect("the fake library's release editor");
        crate::FakeReleaseEditing::over(line, given.clone(), |form, _| Ok(form.clone()))
    }

    fn identify_reads(&self) -> Rc<dyn CandidateIdentifyReads> {
        Rc::new(crate::import_candidates::FakeCandidateSearch::new(self.settings.line.clone()))
    }

    fn import_pictures(&self) -> Rc<dyn ImportPictureReads> {
        Rc::new(crate::import_candidates::FakeImportPictures::new(self.settings.line.clone()))
    }

    fn album_search(self: &Arc<Self>, reporter: Arc<dyn BugReporter>) -> AlbumSearchOpener {
        let line = self.settings.line.clone();
        Rc::new(move |_| {
            let pages = crate::PullQueue::new(&line, "subscribe_list_page");
            pages.owe(Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }));
            let pages = PulledValues::map(pages, std::convert::identity);
            album_search_rows(pages, reporter.clone())
        })
    }

    fn change_cover(&self, release: String, selection: BridgeCoverSelection) -> ImportAnswer<()> {
        let line = self.settings.line.clone();
        Box::pin(async move {
            line.write("change_cover", &format!("{release}, {selection:?}"), || Ok(())).await
        })
    }

    fn read_release_document(&self, release: String, file: String) -> ImportAnswer<String> {
        let line = self.settings.line.clone();
        Box::pin(async move {
            line.call("read_document", &format!("{release}, {file}"), || Ok(String::new())).await
        })
    }
}

fn no_rows(list: BridgeAlbumsList) -> BridgeAlbumsListRows {
    match list {
        BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums { rows: Vec::new() },
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    }
}
