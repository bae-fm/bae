//! How the fake core starts the app and opens a library: what it says it does meanwhile, and the
//! reset or restore it finishes first.

use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeCancellation, BridgeCloudProvider,
    BridgeError, BridgeFastValue, BridgeLibraryState, BridgeOpenError, BridgeStartWork,
    BridgeStoredAt, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::{
    BootstrapOutcome, LibraryLoadingObject, LibraryStartup, OpenAnswer, OpenedHandle, StartupAnswer,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    progress::Progress, FakeAppHandle, FakeBridgeHost, FakeLibrary, FakeLibrarySetup, FakeOpening,
    OwedAnswers, PullQueue, RecordedCall,
};

/// What a call that opens a library is handed.
pub struct FakeLibraryLoading {
    line: OwedAnswers,
    opening: Arc<FakeOpening>,
    setup: Arc<FakeLibrarySetup>,
    work: Mutex<Weak<PullQueue<BridgeStartWork>>>,
}

impl FakeLibraryLoading {
    pub(super) fn new(line: &OwedAnswers) -> Arc<Self> {
        line.record_infallible("loading");
        Arc::new(Self {
            line: line.clone(),
            opening: Arc::new(FakeOpening(Progress::part(line))),
            setup: FakeLibrarySetup::part(line),
            work: Mutex::default(),
        })
    }

    /// Says that `work` runs from now.
    fn say(&self, work: BridgeStartWork) {
        if let Some(read) = self.work.lock().unwrap().upgrade() {
            read.owe(Ok(work));
        }
    }
}

impl LibraryLoadingObject for FakeLibraryLoading {
    type Opening = FakeOpening;
    type Setup = FakeLibrarySetup;

    fn subscribe_work(&self) -> Arc<PulledValues<BridgeStartWork>> {
        let read = PullQueue::stream(&self.line, "subscribe_work");
        *self.work.lock().unwrap() = Arc::downgrade(&read);
        PulledValues::map(read, std::convert::identity)
    }

    fn opening(&self) -> Arc<FakeOpening> {
        self.opening.clone()
    }

    fn setup(&self) -> Arc<FakeLibrarySetup> {
        self.setup.clone()
    }
}

/// The reset or restore that the fake finishes before it opens a library.
enum Finishing {
    Reset { from: BridgeStoredAt, sign_in: bool },
    Restore,
}

impl Finishing {
    /// What the list of libraries says is unfinished of `library`, whose open core then refuses.
    fn listed(library: &FakeLibrary) -> Option<Self> {
        match &library.library.state {
            BridgeLibraryState::ResetUnfinished { from, .. } => {
                Some(Self::Reset { from: from.clone(), sign_in: false })
            }
            BridgeLibraryState::RestoreUnfinished { .. } => Some(Self::Restore),
            _ => None,
        }
    }

    fn stopped(self, error: BridgeError) -> BridgeOpenError {
        match self {
            Self::Reset { from, .. } => BridgeOpenError::ResetUnfinished { from, error },
            Self::Restore => BridgeOpenError::RestoreUnfinished { error },
        }
    }
}

impl FakeBridgeHost {
    pub(super) async fn start_first(
        &self,
        restore_playback: bool,
        loading: &FakeLibraryLoading,
        cancellation: &Arc<BridgeCancellation>,
    ) -> Result<LibraryStartup<OpenAnswer<FakeAppHandle>>, BridgeError> {
        loading.say(BridgeStartWork::FindingLibraries);
        let mut not_removed = None;
        let found = self
            .line
            .call("start_app", &restore_playback.to_string(), || {
                Ok(self.find_first(&mut not_removed))
            })
            .await?;
        let answer = match found {
            Ok(library) => {
                let library_id = library.library.id.clone();
                let opened =
                    self.open_finished(&library, restore_playback, loading, cancellation).await;
                StartupAnswer::Library { library_id, opened }
            }
            Err(answer) => answer,
        };
        Ok(LibraryStartup { answer, not_removed })
    }

    /// The first library, or what the app shows in place of one. A removal that left its library
    /// on this computer goes into `not_removed`, once, as finding it deletes core's record of it.
    fn find_first(
        &self,
        not_removed: &mut Option<BridgeUnfinishedRemoval>,
    ) -> Result<Arc<FakeLibrary>, StartupAnswer<OpenAnswer<FakeAppHandle>>> {
        match self.unfinished.clone() {
            Err(error) => return Err(StartupAnswer::LibrariesNotFound(error)),
            Ok(Some(removal)) if removal.files_remain => {
                return Err(StartupAnswer::RemovalUnfinished(removal))
            }
            Ok(Some(removal)) => {
                if self.told_not_removed.set(()).is_ok() {
                    *not_removed = Some(removal);
                }
            }
            Ok(None) => {}
        }
        let libraries = self.found_libraries().map_err(StartupAnswer::LibrariesNotFound)?;
        let first = libraries.into_iter().next().ok_or(StartupAnswer::NoLibrary)?;
        match &first.library.state {
            BridgeLibraryState::Unreadable { error } => Err(StartupAnswer::Unreadable {
                library_id: first.library.id.clone(),
                error: error.clone(),
            }),
            _ => Ok(first),
        }
    }

    /// Opens `library`, its unfinished reset or restore finished first.
    pub(super) async fn open_finished(
        &self,
        library: &Arc<FakeLibrary>,
        restore_playback: bool,
        loading: &FakeLibraryLoading,
        cancellation: &Arc<BridgeCancellation>,
    ) -> OpenAnswer<FakeAppHandle> {
        loading.say(BridgeStartWork::Opening);
        let request = RecordedCall::new(
            "open_library",
            &format!("{}, {restore_playback}", library.library.id),
        );
        let session = self.open_session(request, library, &loading.opening).await;
        let finishing = match Finishing::listed(library) {
            Some(finishing) => {
                if let Ok(session) = session {
                    session.close();
                }
                finishing
            }
            None => match library.start(session) {
                Ok(library) => return Ok(OpenedHandle { library, warning: None }),
                Err(BridgeOpenError::ResetUnfinished { from, .. }) => {
                    Finishing::Reset { from, sign_in: false }
                }
                Err(BridgeOpenError::RestoreUnfinished { .. }) => Finishing::Restore,
                Err(error) => return Err(error),
            },
        };
        self.finish(library, finishing, restore_playback, loading, cancellation).await
    }

    /// The session that the open `request` of `library` starts, with the steps of the open.
    pub(super) async fn open_session(
        &self,
        request: RecordedCall,
        library: &FakeLibrary,
        opening: &FakeOpening,
    ) -> Result<OwedAnswers, BridgeError> {
        let steps = library.open_steps.iter().cloned();
        opening.0.publish(steps.map(|progress| BridgeFastValue::OpenProgress { progress }));
        let session = self.line.answer_open(request).await;
        if !library.open_steps.is_empty() {
            opening.0.clear();
        }
        session
    }

    /// Signs in again, finishes the reset of `library`, then opens it.
    pub(super) async fn finish_signed_in(
        &self,
        library: &Arc<FakeLibrary>,
        restore_playback: bool,
        loading: &FakeLibraryLoading,
        cancellation: &Arc<BridgeCancellation>,
    ) -> OpenAnswer<FakeAppHandle> {
        let from = library.reset_from.lock().unwrap().clone();
        let from = from.expect("the fixture's library has a reset to finish");
        let finishing = Finishing::Reset { from, sign_in: true };
        self.finish(library, finishing, restore_playback, loading, cancellation).await
    }

    /// Finishes the reset or restore of `library` with what the test gave [`FakeBootstrap`], then
    /// opens the library that it made.
    ///
    /// [`FakeBootstrap`]: crate::FakeBootstrap
    async fn finish(
        &self,
        library: &Arc<FakeLibrary>,
        finishing: Finishing,
        restore_playback: bool,
        loading: &FakeLibraryLoading,
        cancellation: &Arc<BridgeCancellation>,
    ) -> OpenAnswer<FakeAppHandle> {
        let library_id = &library.library.id;
        let cancelled = cancellation.signal();
        self.bootstrap.follow_cancel(cancellation.clone());
        let (name, work) = match &finishing {
            Finishing::Reset { from, sign_in } => {
                *library.reset_from.lock().unwrap() = Some(from.clone());
                let name = if *sign_in { "finish_reset_signed_in" } else { "finish_reset" };
                (name, BridgeStartWork::FinishingReset { from: from.clone() })
            }
            Finishing::Restore => (
                "finish_restore",
                BridgeStartWork::FinishingRestore { library_id: library_id.clone() },
            ),
        };
        loading.say(work);
        // A cancel that came while the library opened asks for no finishing.
        if *cancelled.borrow() {
            return Err(finishing.stopped(BridgeError::Cancelled));
        }
        self.bootstrap.follow_finishing(&loading.setup);
        if let Finishing::Reset { sign_in: true, .. } = &finishing {
            loading.setup.deliver_state(BridgeBootstrapState {
                status: BridgeBootstrapStatus::SigningIn { provider: BridgeCloudProvider::Dropbox },
                cancellable: true,
                unanswered: false,
            });
        }
        let outcome = self.bootstrap.run(&self.line, name, library_id).await;
        // A cancelled finishing ends as cancelled, whatever answer it was owed.
        let outcome = if *cancelled.borrow() { Err(BridgeError::Cancelled) } else { outcome };
        let (made, warning) = match outcome {
            Ok(BootstrapOutcome::Prepared { library, warning }) => (library, warning),
            Ok(_) => self.line.unexpected(RecordedCall::new(name, library_id)),
            Err(error) => return Err(finishing.stopped(error)),
        };
        loading.say(BridgeStartWork::Opening);
        let request = RecordedCall::new("open", &restore_playback.to_string());
        let session = self.line.answer_open(request).await;
        made.start(session).map(|library| OpenedHandle { library, warning })
    }
}
