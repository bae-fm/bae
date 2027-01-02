use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails, AppHandle, BridgeBeforeRemoval, BridgeError, BridgeHost,
    BridgeLibrary, BridgeLibraryClosing, BridgeLibraryOpening, BridgeLibraryRemoval,
    BridgeLibraryState, BridgeOpenError, BridgeUnfinishedRemoval,
};
use gpui::{App, BackgroundExecutor, Context, EventEmitter, Task};

use crate::{
    HostWiring, LibraryClosingSteps, LibraryHost, LibraryOpenProgress, LibrarySessionHandle,
    LibrarySetupSteps,
};

type Closing<H> = <<H as LibraryHost>::Handle as LibrarySessionHandle>::Closing;

pub trait LibraryRemovalHost: LibraryHost {
    /// What the person should know before the library `id` is removed, which opening it finds.
    fn before_removal(
        self: Arc<Self>,
        id: String,
        opening: Arc<Self::Opening>,
    ) -> impl Future<Output = Result<BridgeBeforeRemoval, BridgeError>> + Send;
    /// Opens the library `id`, which the person confirmed the removal of, so that
    /// [`Self::remove_library`] can remove it.
    fn open_to_remove(
        self: Arc<Self>,
        id: String,
        opening: Arc<Self::Opening>,
        background: &BackgroundExecutor,
    ) -> impl Future<Output = Result<Arc<Self::Handle>, BridgeOpenError>> + Send;
    fn remove_library(
        &self,
        handle: Arc<Self::Handle>,
        closing: Arc<Closing<Self>>,
    ) -> impl Future<Output = Result<BridgeLibraryRemoval, BridgeError>> + Send;
    fn remove_unopenable_library(
        self: Arc<Self>,
        id: String,
        closing: Arc<Closing<Self>>,
    ) -> impl Future<Output = Result<BridgeLibraryRemoval, BridgeError>> + Send;
    fn finish_deletion(
        self: Arc<Self>,
        id: String,
        closing: Arc<Closing<Self>>,
    ) -> impl Future<Output = Result<BridgeLibraryRemoval, BridgeError>> + Send;
}

impl LibraryRemovalHost for BridgeHost {
    async fn before_removal(
        self: Arc<Self>,
        id: String,
        opening: Arc<BridgeLibraryOpening>,
    ) -> Result<BridgeBeforeRemoval, BridgeError> {
        BridgeHost::before_removal(self, id, opening).await
    }

    fn open_to_remove(
        self: Arc<Self>,
        id: String,
        opening: Arc<BridgeLibraryOpening>,
        background: &BackgroundExecutor,
    ) -> impl Future<Output = Result<Arc<AppHandle>, BridgeOpenError>> + Send {
        background.spawn(async move { bae_bridge::init_app(id, self, opening) })
    }

    async fn remove_library(
        &self,
        handle: Arc<AppHandle>,
        closing: Arc<BridgeLibraryClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        handle.remove_library(Some(closing)).await
    }

    async fn remove_unopenable_library(
        self: Arc<Self>,
        id: String,
        closing: Arc<BridgeLibraryClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        BridgeHost::remove_unopenable_library(self, id, Some(closing)).await
    }

    async fn finish_deletion(
        self: Arc<Self>,
        id: String,
        closing: Arc<BridgeLibraryClosing>,
    ) -> Result<BridgeLibraryRemoval, BridgeError> {
        BridgeHost::finish_deletion(self, id, Some(closing)).await
    }
}

/// What removing a library that is not open loses, which also decides how the confirmed removal
/// runs.
#[derive(Clone, Debug, PartialEq)]
pub enum RemovalLoss {
    /// The library opens, and opening it found this.
    Counted(BridgeBeforeRemoval),
    /// The library does not open, so bae cannot count what this computer has not sent, and the
    /// removal loses all of it.
    Uncounted,
}

/// A removal waiting for the person to confirm what it loses.
pub struct PendingRemoval {
    pub library: BridgeLibrary,
    pub loss: RemovalLoss,
}

#[derive(Clone)]
enum RemovalAction {
    Remove(RemovalLoss),
    FinishDeletion,
}

#[derive(Clone)]
enum Retry {
    Ask,
    Run(RemovalAction),
}

pub struct FailedRemoval {
    pub library: BridgeLibrary,
    pub error: BridgeError,
    retry: Retry,
}

impl FailedRemoval {
    pub fn confirmed_loss(&self) -> Option<RemovalLoss> {
        match &self.retry {
            Retry::Run(RemovalAction::Remove(loss)) => Some(loss.clone()),
            _ => None,
        }
    }
}

pub enum LibraryRemovalProgress {
    Counting {
        library: BridgeLibrary,
        opening: LibraryOpenProgress,
    },
    Removing {
        library: BridgeLibrary,
        opening: Option<LibraryOpenProgress>,
        closing: LibraryClosingSteps,
    },
    FinishingFiles(LibrarySetupSteps),
}

enum RemovalState {
    Idle,
    Confirming(PendingRemoval),
    Failed(FailedRemoval),
    Running { progress: LibraryRemovalProgress, task: Task<()> },
}

pub struct LibraryRemovals<H: LibraryRemovalHost> {
    wiring: HostWiring<H>,
    state: RemovalState,
    leftover: Option<BridgeUnfinishedRemoval>,
    report_error: Rc<dyn Fn(BridgeError)>,
}

pub struct LibraryRemovalFinished;

impl<H: LibraryRemovalHost> EventEmitter<LibraryRemovalFinished> for LibraryRemovals<H> {}

impl<H: LibraryRemovalHost> LibraryRemovals<H> {
    pub fn new(wiring: HostWiring<H>, report_error: impl Fn(BridgeError) + 'static) -> Self {
        Self {
            wiring,
            state: RemovalState::Idle,
            leftover: None,
            report_error: Rc::new(report_error),
        }
    }

    pub fn record_unfinished(&mut self, removal: Option<BridgeUnfinishedRemoval>) {
        self.leftover = removal;
    }

    pub fn leftover(&self) -> Option<&BridgeUnfinishedRemoval> {
        self.leftover.as_ref()
    }

    pub fn failure(&self) -> Option<&FailedRemoval> {
        match &self.state {
            RemovalState::Failed(failure) => Some(failure),
            _ => None,
        }
    }

    pub fn confirmation(&self) -> Option<&PendingRemoval> {
        match &self.state {
            RemovalState::Confirming(confirmation) => Some(confirmation),
            _ => None,
        }
    }

    pub fn progress(&self) -> Option<&LibraryRemovalProgress> {
        match &self.state {
            RemovalState::Running { progress, .. } => Some(progress),
            _ => None,
        }
    }

    /// Whether a removal runs, which a count before one is not.
    pub fn removing(&self) -> bool {
        matches!(
            self.progress(),
            Some(
                LibraryRemovalProgress::Removing { .. } | LibraryRemovalProgress::FinishingFiles(_)
            )
        )
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if !self.removing() {
            self.state = RemovalState::Idle;
            cx.notify();
        }
    }

    /// Drop a count or a question not yet confirmed, as the screen that asked goes away or asks
    /// about something else. A failed removal stays to be said.
    pub fn withdraw(&mut self, cx: &mut Context<Self>) {
        if self.failure().is_none() {
            self.dismiss(cx);
        }
    }

    pub fn ask(&mut self, library: BridgeLibrary, cx: &mut Context<Self>) {
        if self.removing() {
            return;
        }
        if !matches!(library.state, BridgeLibraryState::Openable { .. }) {
            self.state =
                RemovalState::Confirming(PendingRemoval { library, loss: RemovalLoss::Uncounted });
            cx.notify();
            return;
        }
        let host = self.wiring.host.clone();
        let (opening, steps) = self.wiring.open_progress(self.progress_error(), cx);
        let count = host.before_removal(library.id.clone(), opening);
        let progress =
            LibraryRemovalProgress::Counting { library: library.clone(), opening: steps };
        self.run(
            progress,
            count,
            move |model, answer, _| {
                model.state = match answer {
                    Ok(before) => RemovalState::Confirming(PendingRemoval {
                        library,
                        loss: RemovalLoss::Counted(before),
                    }),
                    Err(error) if error.is_silent() => RemovalState::Idle,
                    Err(error) => {
                        error.log_failure("Could not count what a removal would lose");
                        RemovalState::Failed(FailedRemoval { library, error, retry: Retry::Ask })
                    }
                };
            },
            cx,
        );
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        if let Some(confirmation) = self.confirmation() {
            let action = RemovalAction::Remove(confirmation.loss.clone());
            self.remove(confirmation.library.clone(), action, cx);
        }
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(failed) = self.failure() {
            match failed.retry.clone() {
                Retry::Ask => self.ask(failed.library.clone(), cx),
                Retry::Run(action) => self.remove(failed.library.clone(), action, cx),
            }
        }
    }

    pub fn finish_deletion(&mut self, library: BridgeLibrary, cx: &mut Context<Self>) {
        if matches!(library.state, BridgeLibraryState::DeletionUnfinished { .. }) {
            self.remove(library, RemovalAction::FinishDeletion, cx);
        }
    }

    pub fn finish_files(&mut self, cx: &mut Context<Self>) {
        if self.removing() || !self.leftover.as_ref().is_some_and(|removal| removal.can_retry) {
            return;
        }
        let (setup, steps) = self.wiring.setup_steps(self.progress_error(), cx);
        let finishing = self.wiring.host.clone().finish_removals(setup);
        self.run(
            LibraryRemovalProgress::FinishingFiles(steps),
            finishing,
            |model, result, cx| {
                model.leftover = match result {
                    BridgeLibraryRemoval::Removed => None,
                    BridgeLibraryRemoval::Unfinished { removal } => {
                        removal.error.log_failure("Could not delete a removed library's files");
                        Some(removal)
                    }
                };
                model.state = RemovalState::Idle;
                cx.emit(LibraryRemovalFinished);
            },
            cx,
        );
    }

    fn remove(&mut self, library: BridgeLibrary, action: RemovalAction, cx: &mut Context<Self>) {
        if self.removing() {
            return;
        }
        let wiring = self.wiring.clone();
        let host = wiring.host.clone();
        let (closing, closing_progress) = wiring.closing_steps(self.progress_error(), cx);
        let (opening, opening_progress) =
            matches!(action, RemovalAction::Remove(RemovalLoss::Counted(_)))
                .then(|| wiring.open_progress(self.progress_error(), cx))
                .unzip();
        let background = cx.background_executor().clone();
        let id = library.id.clone();
        let confirmed = action.clone();
        self.run(
            LibraryRemovalProgress::Removing {
                library: library.clone(),
                opening: opening_progress,
                closing: closing_progress,
            },
            async move {
                match confirmed {
                    RemovalAction::FinishDeletion => host.finish_deletion(id, closing).await,
                    RemovalAction::Remove(RemovalLoss::Uncounted) => {
                        host.remove_unopenable_library(id, closing).await
                    }
                    RemovalAction::Remove(RemovalLoss::Counted(_)) => {
                        let opening = opening.expect("A counted removal opens the library");
                        let handle = host
                            .clone()
                            .open_to_remove(id, opening, &background)
                            .await
                            .map_err(open_error)?;
                        let result = host.remove_library(handle.clone(), closing).await;
                        if result.is_err() {
                            if let Err(error) =
                                background.spawn(async move { handle.close_library(None) }).await
                            {
                                error.log_failure(
                                    "Could not close the library after its removal failed",
                                );
                            }
                        }
                        result
                    }
                }
            },
            move |model, result, cx| {
                model.state = match result {
                    Ok(BridgeLibraryRemoval::Removed) => RemovalState::Idle,
                    Ok(BridgeLibraryRemoval::Unfinished { removal }) => {
                        removal.error.log_failure("The library's removal is unfinished");
                        model.leftover = Some(removal);
                        RemovalState::Idle
                    }
                    Err(error) => {
                        error.log_failure("Could not remove the library");
                        RemovalState::Failed(FailedRemoval {
                            library,
                            error,
                            retry: Retry::Run(action),
                        })
                    }
                };
                cx.emit(LibraryRemovalFinished);
            },
            cx,
        );
    }

    fn progress_error(&self) -> impl FnMut(BridgeError, &mut App) + 'static {
        let report_error = self.report_error.clone();
        move |error, _| report_error(error)
    }

    fn run<T: 'static>(
        &mut self,
        progress: LibraryRemovalProgress,
        removal: impl Future<Output = T> + 'static,
        apply: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let mut command = self.wiring.unanswered().command();
        let task = cx.spawn(async move |owner, cx| {
            let result = command.run(removal).await;
            owner.update_unless_released(cx, |model, cx| {
                apply(model, result, cx);
                cx.notify();
            });
            drop(command);
        });
        self.state = RemovalState::Running { progress, task };
        cx.notify();
    }
}

impl<H: LibraryRemovalHost> Drop for LibraryRemovals<H> {
    fn drop(&mut self) {
        if self.removing() {
            if let RemovalState::Running { task, .. } =
                std::mem::replace(&mut self.state, RemovalState::Idle)
            {
                task.detach();
            }
        }
    }
}

fn open_error(error: BridgeOpenError) -> BridgeError {
    match error {
        BridgeOpenError::ResetOffered { error, .. }
        | BridgeOpenError::ResetUnfinished { error, .. }
        | BridgeOpenError::RestoreUnfinished { error }
        | BridgeOpenError::DeletionUnfinished { error }
        | BridgeOpenError::KeychainLocked { error }
        | BridgeOpenError::Failed { error } => error,
    }
}
