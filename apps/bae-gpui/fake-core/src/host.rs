use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    LibraryClosing, LibraryHost, LibraryOpening, LibrarySessionHandle, LibrarySessionSeed,
    LibrarySettings, PreparedLibrary,
};
use bae_gpui_bae_kit_store::{FastStream, PulledSubscription};

use crate::{
    fake_alone, fake_config, fake_library, fake_seed, FakePeople, FakePeopleFixtures, OwedAnswers,
    PullQueue, RecordedCall,
};

pub struct FakeBridgeHost {
    pub line: OwedAnswers,
    pub libraries: Vec<Arc<FakeLibrary>>,
    pub discovery: Result<(), BridgeError>,
    pub unfinished: Result<Option<BridgeUnfinishedRemoval>, BridgeError>,
    pub finish_removal: Result<(), BridgeError>,
}

impl FakeBridgeHost {
    pub fn empty_device() -> Self {
        Self {
            line: OwedAnswers::default(),
            libraries: Vec::new(),
            discovery: Ok(()),
            unfinished: Ok(None),
            finish_removal: Ok(()),
        }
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

    async fn list_libraries(self: Arc<Self>) -> Result<BridgeLibraryListing, BridgeError> {
        self.line
            .call("list_libraries", "", || {
                self.discovery.clone()?;
                Ok(BridgeLibraryListing {
                    libraries: self
                        .libraries
                        .iter()
                        .map(|library| library.library.clone())
                        .collect(),
                    has_libraries: !self.libraries.is_empty(),
                    active_neighbors: None,
                })
            })
            .await
    }

    async fn unfinished_removal(
        self: Arc<Self>,
    ) -> Result<Option<BridgeUnfinishedRemoval>, BridgeError> {
        self.line.call("unfinished_removal", "", || self.unfinished.clone()).await
    }

    async fn finish_removals(self: Arc<Self>) -> Result<(), BridgeError> {
        self.line.call("finish_removals", "", || self.finish_removal.clone()).await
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
        let Some(library) = self.libraries.iter().find(|fixture| fixture.library.id == library_id)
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

    fn open(&self, restore_playback: bool) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        self.library.start(
            self.line.begin_session(&RecordedCall::new("open", &restore_playback.to_string())),
        )
    }
}

pub struct FakeLibrary {
    pub library: BridgeLibrary,
    pub config: Result<BridgeConfig, BridgeError>,
    pub seed: Result<LibrarySessionSeed, BridgeError>,
    pub open: Result<(), BridgeOpenError>,
    pub close: Result<(), BridgeError>,
    pub open_steps: Vec<BridgeOpenProgress>,
    pub closing_steps: Vec<BridgeClosingProgress>,
    members: Mutex<Members>,
    artwork_analyzers: Mutex<Vec<Arc<dyn ArtworkAnalyzerCallback>>>,
    pub people: Arc<FakePeopleFixtures>,
}

struct Members {
    current: Option<Result<BridgeMembersView, BridgeError>>,
    reads: Vec<Weak<PullQueue<BridgeMembersView>>>,
}

impl FakeLibrary {
    pub fn new(id: &str) -> Self {
        let person = BridgeMemberRef {
            member: "member-1".into(),
            name: "First".into(),
            initials: "F".into(),
            avatar_version: None,
        };
        Self {
            library: fake_library(id),
            config: Ok(fake_config(id)),
            seed: Ok(fake_seed()),
            open: Ok(()),
            close: Ok(()),
            open_steps: Vec::new(),
            closing_steps: Vec::new(),
            artwork_analyzers: Mutex::default(),
            people: Arc::default(),
            members: Mutex::new(Members {
                current: Some(Ok(fake_alone(person))),
                reads: Vec::new(),
            }),
        }
    }

    pub fn artwork_analyzers(&self) -> Vec<Arc<dyn ArtworkAnalyzerCallback>> {
        self.artwork_analyzers.lock().unwrap().clone()
    }

    pub fn delay_members(&mut self) {
        self.members.get_mut().unwrap().current = None;
    }

    pub fn set_members(&self, answer: Result<BridgeMembersView, BridgeError>) {
        let mut members = self.members.lock().unwrap();
        members.reads.retain(|weak| {
            if let Some(read) = weak.upgrade() {
                read.owe(answer.clone());
                true
            } else {
                false
            }
        });
        members.current = Some(answer);
    }

    fn start(
        self: &Arc<Self>,
        session: Result<OwedAnswers, BridgeError>,
    ) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        let session = session.map_err(|error| BridgeOpenError::Failed { error })?;
        if let Err(error) = &self.open {
            session.close();
            return Err(error.clone());
        }
        Ok(Arc::new(FakeAppHandle {
            people: Arc::new(FakePeople::new(session.clone(), self.people.clone())),
            settings: Arc::new(FakeSettings { line: session, library: self.clone() }),
        }))
    }
}

pub struct FakeAppHandle {
    people: Arc<FakePeople>,
    settings: Arc<FakeSettings>,
}

impl LibrarySessionHandle for FakeAppHandle {
    type People = FakePeople;

    fn people(&self) -> Arc<Self::People> {
        self.people.clone()
    }

    type Settings = FakeSettings;
    type Closing = FakeClosing;

    fn settings(&self) -> Arc<FakeSettings> {
        self.settings.line.record_infallible("settings");
        self.settings.clone()
    }

    fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        self.settings.library.artwork_analyzers.lock().unwrap().push(Arc::from(analyzer));
    }

    async fn get_uploads_paused(&self) -> Result<bool, BridgeError> {
        self.settings
            .line
            .call("get_uploads_paused", "", || Ok(self.settings.seed()?.uploads_paused))
            .await
    }

    async fn save_playback(&self) -> Result<(), BridgeError> {
        self.settings.line.call("save_playback", "", || Ok(())).await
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

pub struct FakeSettings {
    line: OwedAnswers,
    library: Arc<FakeLibrary>,
}

impl FakeSettings {
    fn seed(&self) -> Result<&LibrarySessionSeed, BridgeError> {
        self.library.seed.as_ref().map_err(Clone::clone)
    }
}

impl LibrarySettings for FakeSettings {
    type Members = PullQueue<BridgeMembersView>;

    async fn get_saving(self: Arc<Self>) -> Result<BridgeSaving, BridgeError> {
        self.line.call("get_saving", "", || Ok(self.seed()?.saving.clone())).await
    }

    async fn get_recorded_storage(self: Arc<Self>) -> Result<BridgeRecordedStorage, BridgeError> {
        self.line
            .call("get_recorded_storage", "", || Ok(self.seed()?.recorded_storage.clone()))
            .await
    }

    async fn get_config(self: Arc<Self>) -> Result<BridgeConfig, BridgeError> {
        self.line.call("get_config", "", || self.library.config.clone()).await
    }

    fn subscribe_members_view(&self) -> Arc<Self::Members> {
        let mut members = self.library.members.lock().unwrap();
        let read = PullQueue::new(&self.line, "subscribe_members_view");
        if let Some(answer) = &members.current {
            read.owe(answer.clone());
        }
        members.reads.push(Arc::downgrade(&read));
        read
    }
}

pub struct FakeOpening(Progress);
pub struct FakeClosing(Progress);
pub struct FakeSteps(Arc<PullQueue<Vec<BridgeFastValueChange>>>);

impl LibraryOpening for FakeOpening {
    type Steps = FakeSteps;

    fn feed_open_steps(&self) -> Arc<Self::Steps> {
        self.0.feed("feed_open_steps")
    }
}

impl LibraryClosing for FakeClosing {
    type Steps = FakeSteps;

    fn feed_closing_steps(&self) -> Arc<Self::Steps> {
        self.0.feed("feed_closing_steps")
    }
}

struct Progress {
    line: OwedAnswers,
    latest: Mutex<Weak<FakeSteps>>,
}

impl Progress {
    fn new(line: &OwedAnswers, name: &str) -> Self {
        line.record_infallible(name);
        Self { line: line.clone(), latest: Mutex::default() }
    }

    fn feed(&self, name: &str) -> Arc<FakeSteps> {
        let stream = Arc::new(FakeSteps(PullQueue::stream(&self.line, name)));
        *self.latest.lock().unwrap() = Arc::downgrade(&stream);
        stream
    }

    fn publish(&self, values: impl Iterator<Item = BridgeFastValue>) {
        if let Some(stream) = self.latest.lock().unwrap().upgrade() {
            for value in values {
                stream
                    .0
                    .owe(Ok(vec![BridgeFastValueChange { key: Vec::new(), value: Some(value) }]));
            }
        }
    }

    fn clear(&self) {
        if let Some(stream) = self.latest.lock().unwrap().upgrade() {
            stream.0.owe(Ok(vec![BridgeFastValueChange { key: Vec::new(), value: None }]));
        }
    }
}

impl FastStream for FakeSteps {
    type Change = BridgeFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<BridgeFastValueChange>, BridgeError> {
        self.0.clone().next().await
    }

    fn cancel(&self) {
        self.0.cancel_stream();
    }
}
