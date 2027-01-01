use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::BugReports, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeBootstrapStep, BridgeCancellation,
    BridgeError, BridgeOpenProgress,
};
use bae_gpui_bae_kit_store::{
    Delivery, LatestFeed, LatestSource, LatestStream, ScreenSubscription, UnansweredCount,
};
use gpui::{Context, EventEmitter, Task};

use crate::{
    BootstrapFollowing, BootstrapOutcome, BootstrapRun, JoinControl, LibraryBootstrapHost,
    LibraryOpenProgress, LibrarySetupObject, RestoreLibrary,
};

enum Control<C> {
    Join(Arc<C>),
    /// A restore or a reset.
    Call(Arc<BridgeCancellation>),
}

struct Running<H: LibraryBootstrapHost> {
    control: Control<H::JoinControl>,
    state: Option<BridgeBootstrapState>,
    steps: LatestSource<BridgeBootstrapStep>,
    _steps_feed: LatestFeed<BridgeBootstrapStep>,
    opening: Option<LibraryOpenProgress>,
    _states: ScreenSubscription,
    _operation: Task<()>,
}

impl<H: LibraryBootstrapHost> Drop for Running<H> {
    fn drop(&mut self) {
        if let Control::Join(control) = &self.control {
            control.set_screen_shown(false);
        }
    }
}

type Answer<H> = Result<BootstrapOutcome<<H as crate::LibrarySetup>::Prepared>, BridgeError>;
type Command<H> = Pin<Box<dyn Future<Output = Answer<H>>>>;

pub struct LibraryBootstrap<H: LibraryBootstrapHost> {
    running: Option<Running<H>>,
    answer: Option<Answer<H>>,
}

pub struct BootstrapFinished;

impl<H: LibraryBootstrapHost> EventEmitter<BootstrapFinished> for LibraryBootstrap<H> {}

impl<H: LibraryBootstrapHost> Default for LibraryBootstrap<H> {
    fn default() -> Self {
        Self { running: None, answer: None }
    }
}

impl<H: LibraryBootstrapHost> LibraryBootstrap<H> {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn state(&self) -> Option<&BridgeBootstrapState> {
        self.running.as_ref()?.state.as_ref()
    }

    pub fn status(&self) -> Option<&BridgeBootstrapStatus> {
        let running = self.running.as_ref()?;
        Some(
            running
                .state
                .as_ref()
                .map_or(&BridgeBootstrapStatus::Connecting, |state| &state.status),
        )
    }

    pub fn steps(&self) -> Option<&LatestSource<BridgeBootstrapStep>> {
        Some(&self.running.as_ref()?.steps)
    }

    pub fn open_steps(&self) -> Option<&LatestSource<BridgeOpenProgress>> {
        Some(self.running.as_ref()?.opening.as_ref()?.steps())
    }

    /// Whether the computer that keeps the library does not answer now, while the call goes on
    /// trying to reach it.
    pub fn unanswered(&self) -> bool {
        self.state().is_some_and(|state| state.unanswered)
    }

    pub fn cancellable(&self) -> bool {
        self.state().is_some_and(|state| state.cancellable)
    }

    pub fn cancel(&self) {
        let Some(running) = self.running.as_ref().filter(|_| self.cancellable()) else { return };
        match &running.control {
            Control::Join(control) => control.cancel(),
            Control::Call(control) => control.cancel(),
        }
    }

    pub fn take_answer(&mut self) -> Option<Answer<H>> {
        self.answer.take()
    }

    pub fn start(
        &mut self,
        host: Arc<H>,
        run: BootstrapRun<H>,
        reporter: BugReports,
        unanswered: &UnansweredCount,
        report_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.running.is_some() || self.answer.is_some() {
            return;
        }
        let setup = host.clone().setup();
        let report_error = Rc::new(report_error);
        let step_error = report_error.clone();
        let (steps, steps_feed) = LatestStream::bootstrap_steps(
            setup.feed_setup_steps(),
            reporter.clone(),
            move |error, _| step_error(error),
            cx,
        );
        let opening = match &run {
            BootstrapRun::Restore(RestoreLibrary::Replace { opening, .. }) => {
                let open_error = report_error.clone();
                Some(LibraryOpenProgress::new(
                    opening.as_ref(),
                    reporter,
                    move |error, _| open_error(error),
                    cx,
                ))
            }
            _ => None,
        };
        let (control, command): (Control<H::JoinControl>, Command<H>) = match run {
            BootstrapRun::Join(request) => {
                let control = host.join_control();
                // Core checks for the approval often while the waiting screen shows, which it
                // does from the join's start until the flow drops the run.
                control.set_screen_shown(true);
                let command = host.join(request, setup.clone(), control.clone());
                (Control::Join(control), Box::pin(command))
            }
            BootstrapRun::Restore(request) => {
                let control = BridgeCancellation::new();
                let command = host.restore(request, setup.clone(), control.clone());
                (Control::Call(control), Box::pin(command))
            }
            BootstrapRun::Reset(request) => {
                let control = BridgeCancellation::new();
                let command = host.reset(request, setup.clone(), control.clone());
                (Control::Call(control), Box::pin(command))
            }
        };
        let mut states = ScreenSubscription::default();
        let state_error = report_error.clone();
        states.start_filtered(
            setup.subscribe_states(),
            unanswered,
            cx,
            move |model: &mut Self, answer| match (&mut model.running, answer) {
                (Some(running), Ok(state)) if running.state.as_ref() != Some(&state) => {
                    running.state = Some(state);
                    Delivery::Changed
                }
                (_, Err(error)) => {
                    state_error(error);
                    Delivery::Unchanged
                }
                _ => Delivery::Unchanged,
            },
            move |error| report_error(error),
        );
        let mut sent = unanswered.command();
        let operation = cx.spawn(async move |model, cx| {
            let answer = sent.run(command).await;
            model.update_unless_released(cx, |model, cx| {
                model.running.take();
                model.answer = Some(answer);
                cx.emit(BootstrapFinished);
                cx.notify();
            });
            drop(sent);
        });
        self.running = Some(Running {
            control,
            state: None,
            steps: steps.only(),
            _steps_feed: steps_feed,
            opening,
            _states: states,
            _operation: operation,
        });
        cx.notify();
    }
}
