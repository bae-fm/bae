use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    AppHandle, BridgeError, BridgeFastValueChange, BridgeHost, BridgeLibrary, BridgeLibraryClosing,
    BridgeLibraryOpening, BridgeLibraryRemoval, BridgeLibrarySetup, BridgeLibraryState,
    BridgeOpenError, BridgeUnfinishedRemoval, FastValueStream,
};
use bae_gpui_bae_kit_store::{FastStream, LibraryProgress, UnansweredCount};
use gpui::{App, Context, EventEmitter, Task};

use crate::{LibraryClosing, LibraryHost, LibraryOpening, LibrarySessionHandle};

pub trait LibrarySetupSteps: Send + Sync + 'static {
    type Steps: FastStream<Change = BridgeFastValueChange>;

    fn feed_setup_steps(&self) -> Arc<Self::Steps>;
}

impl LibrarySetupSteps for BridgeLibrarySetup {
    type Steps = FastValueStream;

    fn feed_setup_steps(&self) -> Arc<Self::Steps> {
        BridgeLibrarySetup::feed_setup_steps(self)
    }
}

type Closing<H> = <<H as LibraryHost>::Handle as LibrarySessionHandle>::Closing;

pub trait LibraryRemovalHost: LibraryHost {
    fn unsent_before_removal(
        self: Arc<Self>,
        id: String,
        opening: Arc<Self::Opening>,
    ) -> impl Future<Output = Result<bool, BridgeError>> + Send;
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
    async fn unsent_before_removal(
        self: Arc<Self>,
        id: String,
        opening: Arc<BridgeLibraryOpening>,
    ) -> Result<bool, BridgeError> {
        BridgeHost::unsent_before_removal(self, id, opening).await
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemovalLoss {
    Counted { holds_unsent: bool },
    Uncounted,
}

/// A removal waiting for the person to confirm what it loses.
pub struct PendingRemoval {
    pub library: BridgeLibrary,
    pub loss: RemovalLoss,
}

#[derive(Clone, Copy)]
enum RemovalAction {
    Remove(RemovalLoss),
    FinishDeletion,
}

#[derive(Clone, Copy)]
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
        match self.retry {
            Retry::Run(RemovalAction::Remove(loss)) => Some(loss),
            _ => None,
        }
    }
}

pub enum LibraryRemovalProgress {
    Counting { library_id: String, opening: LibraryProgress },
    Removing { library_id: String, opening: Option<LibraryProgress>, closing: LibraryProgress },
    FinishingFiles(LibraryProgress),
}

enum RemovalState {
    Idle,
    Confirming(PendingRemoval),
    Failed(FailedRemoval),
    Running { progress: LibraryRemovalProgress, task: Task<()> },
}

pub struct LibraryRemovals<H: LibraryRemovalHost> {
    host: Arc<H>,
    state: RemovalState,
    leftover: Option<BridgeUnfinishedRemoval>,
    unanswered: UnansweredCount,
    report_error: Rc<dyn Fn(BridgeError)>,
}

pub struct LibraryRemovalFinished;

impl<H: LibraryRemovalHost> EventEmitter<LibraryRemovalFinished> for LibraryRemovals<H> {}

impl<H: LibraryRemovalHost> LibraryRemovals<H> {
    pub fn new(
        host: Arc<H>,
        unanswered: UnansweredCount,
        report_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            host,
            state: RemovalState::Idle,
            leftover: None,
            unanswered,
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

    fn removing(&self) -> bool {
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
        let host = self.host.clone();
        let opening = host.clone().opening();
        let progress = LibraryRemovalProgress::Counting {
            library_id: library.id.clone(),
            opening: LibraryProgress::opening(opening.feed_open_steps(), self.progress_error(), cx),
        };
        self.run(
            progress,
            host.unsent_before_removal(library.id.clone(), opening),
            move |model, answer, _| {
                model.state = match answer {
                    Ok(holds_unsent) => RemovalState::Confirming(PendingRemoval {
                        library,
                        loss: RemovalLoss::Counted { holds_unsent },
                    }),
                    Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => RemovalState::Idle,
                    Err(error) => {
                        RemovalState::Failed(FailedRemoval { library, error, retry: Retry::Ask })
                    }
                };
            },
            cx,
        );
    }

    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        if let Some(confirmation) = self.confirmation() {
            self.remove(confirmation.library.clone(), RemovalAction::Remove(confirmation.loss), cx);
        }
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if let Some(failed) = self.failure() {
            match failed.retry {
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
        if self.removing() || !self.leftover.as_ref().is_some_and(|removal| removal.files_remain) {
            return;
        }
        let setup = self.host.clone().setup();
        let steps = LibraryProgress::setup(setup.feed_setup_steps(), self.progress_error(), cx);
        self.run(
            LibraryRemovalProgress::FinishingFiles(steps),
            self.host.clone().finish_removals(setup),
            |model, result, cx| {
                match result {
                    Ok(()) => model.leftover = None,
                    Err(error) => {
                        model.leftover =
                            Some(BridgeUnfinishedRemoval { error, files_remain: true });
                    }
                }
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
        let host = self.host.clone();
        let closing = host.clone().closing();
        let closing_progress =
            LibraryProgress::closing(closing.feed_closing_steps(), self.progress_error(), cx);
        let opening = matches!(action, RemovalAction::Remove(RemovalLoss::Counted { .. }))
            .then(|| host.clone().opening());
        let opening_progress = opening.as_ref().map(|opening| {
            LibraryProgress::opening(opening.feed_open_steps(), self.progress_error(), cx)
        });
        let background = cx.background_executor().clone();
        let id = library.id.clone();
        self.run(
            LibraryRemovalProgress::Removing {
                library_id: id.clone(),
                opening: opening_progress,
                closing: closing_progress,
            },
            async move {
                match action {
                    RemovalAction::FinishDeletion => host.finish_deletion(id, closing).await,
                    RemovalAction::Remove(RemovalLoss::Uncounted) => {
                        host.remove_unopenable_library(id, closing).await
                    }
                    RemovalAction::Remove(RemovalLoss::Counted { .. }) => {
                        let opening = opening.expect("A counted removal opens the library");
                        let handle = host.clone().open_library(id, false, opening, &background)
                            .await
                            .map_err(open_error)?;
                        let result = host.remove_library(handle.clone(), closing).await;
                        if result.is_err() {
                            if let Err(error) = background.spawn(async move {
                                handle.close_library(None)
                            }).await {
                                tracing::error!(%error, "Could not close the library after its removal failed");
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
                        model.leftover = Some(removal);
                        RemovalState::Idle
                    }
                    Err(error) => RemovalState::Failed(FailedRemoval {
                        library,
                        error,
                        retry: Retry::Run(action),
                    }),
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
        removal: impl Future<Output = Result<T, BridgeError>> + 'static,
        apply: impl FnOnce(&mut Self, Result<T, BridgeError>, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        let mut command = self.unanswered.command();
        let task = cx.spawn(async move |owner, cx| {
            let result = command.run(removal).await;
            drop(owner.update(cx, |model, cx| {
                apply(model, result, cx);
                cx.notify();
            }));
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
        BridgeOpenError::ResetFromCloud { error }
        | BridgeOpenError::ReplacementUnfinished { error, .. }
        | BridgeOpenError::DeletionUnfinished { error }
        | BridgeOpenError::KeychainLocked { error }
        | BridgeOpenError::Failed { error } => error,
    }
}
