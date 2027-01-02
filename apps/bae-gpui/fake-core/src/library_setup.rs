use std::{
    collections::{BTreeSet, VecDeque},
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeBeforeRemoval, BridgeBootstrapState, BridgeError, BridgeFastValue, BridgeLibraryRemoval,
    BridgeLibraryStanding, BridgeOpenError, BridgeSetupProgress, BridgeSetupStep,
    BridgeStandingState,
};
use bae_gpui_bae_kit_services::{
    BootstrapFollowing, LibraryRemovalHost, LibrarySetup, LibrarySetupObject,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    progress::Progress, FakeAppHandle, FakeBridgeHost, FakeClosing, FakeLibrary, FakeOpening,
    FakePreparedLibrary, FakeSteps, OwedAnswers, PullQueue, RecordedCall,
};

pub(super) fn local_standing() -> BridgeLibraryStanding {
    BridgeLibraryStanding {
        state: BridgeStandingState::Sync { shown: crate::sync::not_synced() },
        last_synced: None,
    }
}

#[derive(Default)]
struct RemovalAnswers {
    before: VecDeque<Result<BridgeBeforeRemoval, BridgeError>>,
    removals: VecDeque<Result<BridgeLibraryRemoval, BridgeError>>,
    finishes: VecDeque<BridgeLibraryRemoval>,
    removed: BTreeSet<String>,
}

#[derive(Default)]
pub struct FakeLibraryRemovals(Mutex<RemovalAnswers>);

impl FakeLibraryRemovals {
    /// What core finds before the next removal, in place of nothing lost.
    pub fn answer_before(&self, answer: Result<BridgeBeforeRemoval, BridgeError>) {
        self.0.lock().unwrap().before.push_back(answer);
    }

    pub fn answer_removal(&self, answer: Result<BridgeLibraryRemoval, BridgeError>) {
        self.0.lock().unwrap().removals.push_back(answer);
    }

    pub fn answer_finishing(&self, answer: BridgeLibraryRemoval) {
        self.0.lock().unwrap().finishes.push_back(answer);
    }

    pub(super) fn next_finishing(&self) -> Option<BridgeLibraryRemoval> {
        self.0.lock().unwrap().finishes.pop_front()
    }

    /// Another program removed the library `id`: the next listing leaves it out.
    pub fn remove_elsewhere(&self, id: &str) {
        self.0.lock().unwrap().removed.insert(id.to_owned());
    }

    pub(super) fn is_removed(&self, id: &str) -> bool {
        self.0.lock().unwrap().removed.contains(id)
    }

    pub(super) fn remove(&self, id: &str) -> Result<BridgeLibraryRemoval, BridgeError> {
        let mut answers = self.0.lock().unwrap();
        let result = answers.removals.pop_front().unwrap_or(Ok(BridgeLibraryRemoval::Removed));
        if result.is_ok() {
            answers.removed.insert(id.to_owned());
        }
        result
    }
}

pub struct FakeLibrarySetup {
    steps: Progress,
    line: OwedAnswers,
    states: Mutex<Weak<PullQueue<BridgeBootstrapState>>>,
    /// Whether the call it is made for says where it stands: an open may have nothing to finish.
    says_state: bool,
    /// What the next read of the states answers first.
    first_state: Mutex<Option<BridgeBootstrapState>>,
}

type Creation = Result<Arc<FakeLibrary>, BridgeError>;

#[derive(Default)]
pub(super) struct FakeLibraryCreations {
    answers: Mutex<VecDeque<Creation>>,
    created: Mutex<Vec<Arc<FakeLibrary>>>,
}

impl FakeLibraryCreations {
    pub(super) fn created(&self) -> Vec<Arc<FakeLibrary>> {
        self.created.lock().unwrap().clone()
    }
}

impl FakeBridgeHost {
    pub fn queue_creation(&self, answer: Creation) {
        self.creations.answers.lock().unwrap().push_back(answer);
    }
}

impl LibrarySetupObject for FakeLibrarySetup {
    type Steps = FakeSteps;

    fn feed_setup_steps(&self) -> Arc<Self::Steps> {
        self.steps.feed("feed_setup_steps")
    }
}

impl BootstrapFollowing for FakeLibrarySetup {
    fn subscribe_states(&self) -> Arc<PulledValues<BridgeBootstrapState>> {
        let read = match self.says_state {
            true => PullQueue::new(&self.line, "subscribe_states"),
            false => PullQueue::stream(&self.line, "subscribe_states"),
        };
        *self.states.lock().unwrap() = Arc::downgrade(&read);
        if let Some(state) = self.first_state.lock().unwrap().take() {
            read.owe(Ok(state));
        }
        PulledValues::map(read, std::convert::identity)
    }
}

impl FakeLibrarySetup {
    pub(super) fn new(line: &OwedAnswers) -> Arc<Self> {
        Self::made(line, Progress::new(line, "setup"), true)
    }

    /// The setup of an open, which may have a reset or a restore to finish.
    pub(super) fn part(line: &OwedAnswers) -> Arc<Self> {
        Self::made(line, Progress::part(line), false)
    }

    fn made(line: &OwedAnswers, steps: Progress, says_state: bool) -> Arc<Self> {
        Arc::new(Self {
            steps,
            line: line.clone(),
            states: Mutex::default(),
            says_state,
            first_state: Mutex::default(),
        })
    }

    pub(super) fn say_first(&self, state: Option<BridgeBootstrapState>) {
        *self.first_state.lock().unwrap() = state;
    }

    pub(super) fn clear_steps(&self) {
        self.steps.clear();
    }

    pub(super) fn deliver_state(&self, state: BridgeBootstrapState) {
        self.states
            .lock()
            .unwrap()
            .upgrade()
            .expect("The screen follows bootstrap states")
            .owe(Ok(state));
    }

    pub(super) fn deliver_step(&self, value: BridgeFastValue) {
        self.steps.publish(std::iter::once(value));
    }
}

impl LibraryRemovalHost for FakeBridgeHost {
    async fn open_to_remove(
        self: Arc<Self>,
        id: String,
        opening: Arc<FakeOpening>,
        _: &gpui::BackgroundExecutor,
    ) -> Result<Arc<FakeAppHandle>, BridgeOpenError> {
        let request = RecordedCall::new("init_app", &id);
        let Some(library) = self.library(&id) else {
            self.line.unexpected(request);
        };
        library.start(self.open_session(request, &library, &opening).await)
    }

    async fn before_removal(
        self: Arc<Self>,
        id: String,
        _opening: Arc<FakeOpening>,
    ) -> Result<BridgeBeforeRemoval, BridgeError> {
        self.line
            .call("before_removal", &id, || {
                let before = self.removals.0.lock().unwrap().before.pop_front();
                before
                    .unwrap_or(Ok(BridgeBeforeRemoval { holds_unsent: false, computer_away: None }))
            })
            .await
    }

    async fn remove_library(
        &self,
        handle: Arc<FakeAppHandle>,
        closing: Arc<FakeClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        handle.answer_removal(&self.removals, &closing).await
    }

    async fn remove_unopenable_library(
        self: Arc<Self>,
        id: String,
        closing: Arc<FakeClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        let Some(library) = self.library(&id) else {
            self.line.unexpected(RecordedCall::new("remove_unopenable_library", &id));
        };
        closing.write_steps(&library.closing_steps);
        let result =
            self.line.call("remove_unopenable_library", &id, || self.removals.remove(&id)).await;
        closing.0.clear();
        result
    }

    async fn finish_deletion(
        self: Arc<Self>,
        id: String,
        _closing: Arc<FakeClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        self.line.call("finish_deletion", &id, || self.removals.remove(&id)).await
    }
}

impl LibrarySetup for FakeBridgeHost {
    type Prepared = FakePreparedLibrary;

    async fn create_library(
        self: Arc<Self>,
        creator: String,
        device_name: String,
        setup: Arc<Self::Setup>,
    ) -> Result<Arc<Self::Prepared>, BridgeError> {
        setup.deliver_step(BridgeFastValue::SetupProgress {
            progress: BridgeSetupProgress::new(BridgeSetupStep::CreatingLibrary, 0, 0),
        });
        let arguments = format!("{creator}, {device_name}");
        let result = self
            .line
            .call("create_library", &arguments, || {
                let staged = self.creations.answers.lock().unwrap().pop_front();
                let library = staged.unwrap_or_else(|| {
                    self.line.unexpected(RecordedCall::new("create_library", &arguments))
                })?;
                self.creations.created.lock().unwrap().push(library.clone());
                Ok(Arc::new(self.prepared(library)))
            })
            .await;
        setup.steps.clear();
        result
    }
}
