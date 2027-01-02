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
    BootstrapFollowing, BootstrapRun, JoinControl, LibraryBootstrapHost, LibraryOpenProgress,
    LibrarySetupObject, ResetAnswer, ResetLibrary, RestoreLibrary, SetupAnswer,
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
    /// None when another call runs this (`LibraryBootstrap::following`).
    _operation: Option<Task<()>>,
}

impl<H: LibraryBootstrapHost> Drop for Running<H> {
    fn drop(&mut self) {
        if let Control::Join(control) = &self.control {
            control.set_screen_shown(false);
        }
    }
}

type Command<H> = Pin<Box<dyn Future<Output = SetupAnswer<H>>>>;

pub struct LibraryBootstrap<H: LibraryBootstrapHost> {
    running: Option<Running<H>>,
    /// What a join or a restore answered, until the form takes it.
    answer: Option<SetupAnswer<H>>,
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

    pub fn take_answer(&mut self) -> Option<SetupAnswer<H>> {
        self.answer.take()
    }

    /// A run that the call handed `setup` makes, and `cancellation` stops: it gives no answer here,
    /// and runs until this is dropped.
    pub(crate) fn following(
        setup: Arc<H::Setup>,
        cancellation: Arc<BridgeCancellation>,
        reporter: BugReports,
        report_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        // The call may have nothing to finish, so no test counts the first state.
        let unanswered = UnansweredCount::default();
        let report_error = Rc::new(report_error);
        let running = Self::follow(
            &setup,
            Control::Call(cancellation),
            None,
            None,
            &reporter,
            &unanswered,
            report_error,
            cx,
        );
        Self { running: Some(running), answer: None }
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
        let opening = match &run {
            BootstrapRun::Restore(RestoreLibrary::Replace { opening, .. }) => {
                let open_error = report_error.clone();
                Some(LibraryOpenProgress::new(
                    opening.as_ref(),
                    reporter.clone(),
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
        };
        let operation = Self::run(command, unanswered, cx, |model, answer, cx| {
            model.answer = Some(answer);
            cx.emit(BootstrapFinished);
        });
        self.running = Some(Self::follow(
            &setup,
            control,
            opening,
            Some(operation),
            &reporter,
            unanswered,
            report_error,
            cx,
        ));
        cx.notify();
    }

    /// The run of the reset `request`, which sends what core answers to `answered`. Dropping this
    /// drops the call, and nothing arrives.
    pub fn reset(
        host: Arc<H>,
        request: ResetLibrary,
        answered: async_channel::Sender<ResetAnswer<H>>,
        reporter: &BugReports,
        unanswered: &UnansweredCount,
        report_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let setup = host.clone().setup();
        let control = BridgeCancellation::new();
        let command = host.reset(request, setup.clone(), control.clone());
        let operation = Self::run(command, unanswered, cx, move |_, answer, _| {
            // A newer request leaves nothing waiting for the answer.
            drop(answered.try_send(answer));
        });
        let running = Self::follow(
            &setup,
            Control::Call(control),
            None,
            Some(operation),
            reporter,
            unanswered,
            Rc::new(report_error),
            cx,
        );
        Self { running: Some(running), answer: None }
    }

    /// Runs `command`, and gives its answer to `finished` once nothing runs here.
    fn run<A: 'static>(
        command: impl Future<Output = A> + 'static,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
        finished: impl FnOnce(&mut Self, A, &mut Context<Self>) + 'static,
    ) -> Task<()> {
        let mut sent = unanswered.command();
        cx.spawn(async move |model, cx| {
            let answer = sent.run(command).await;
            model.update_unless_released(cx, |model, cx| {
                model.running.take();
                finished(model, answer, cx);
                cx.notify();
            });
            drop(sent);
        })
    }

    /// Follows where the run of `setup` stands and the steps it counts.
    fn follow(
        setup: &Arc<H::Setup>,
        control: Control<H::JoinControl>,
        opening: Option<LibraryOpenProgress>,
        operation: Option<Task<()>>,
        reporter: &BugReports,
        unanswered: &UnansweredCount,
        report_error: Rc<impl Fn(BridgeError) + 'static>,
        cx: &mut Context<Self>,
    ) -> Running<H> {
        let step_error = report_error.clone();
        let (steps, steps_feed) = LatestStream::bootstrap_steps(
            setup.feed_setup_steps(),
            reporter.clone(),
            move |error, _| step_error(error),
            cx,
        );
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
        Running {
            control,
            state: None,
            steps: steps.only(),
            _steps_feed: steps_feed,
            opening,
            _states: states,
            _operation: operation,
        }
    }
}
