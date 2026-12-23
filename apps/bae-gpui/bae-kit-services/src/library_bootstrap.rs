use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeBootstrapState, BridgeBootstrapStatus, BridgeCancellation, BridgeError,
};
use bae_gpui_bae_kit_store::{Delivery, LibraryProgress, ScreenSubscription, UnansweredCount};
use gpui::{Context, EventEmitter, Task};

use crate::{
    BootstrapFollowing, BootstrapOutcome, BootstrapRun, JoinControl, LibraryBootstrapHost,
    LibraryOpening, LibrarySetupSteps, RestoreLibrary,
};

enum Control<C> {
    Join(Arc<C>),
    Restore(Arc<BridgeCancellation>),
    Reset,
}

struct Running<C: JoinControl> {
    control: Control<C>,
    state: Option<BridgeBootstrapState>,
    steps: LibraryProgress,
    opening: Option<LibraryProgress>,
    _states: ScreenSubscription,
    _operation: Task<()>,
}

impl<C: JoinControl> Drop for Running<C> {
    fn drop(&mut self) {
        if let Control::Join(control) = &self.control {
            control.set_screen_shown(false);
        }
    }
}

type Answer<H> = Result<BootstrapOutcome<<H as crate::LibrarySetup>::Prepared>, BridgeError>;
type Command<H> = Pin<Box<dyn Future<Output = Answer<H>>>>;

pub struct LibraryBootstrap<H: LibraryBootstrapHost> {
    running: Option<Running<H::JoinControl>>,
    answer: Option<Answer<H>>,
    waiting_screen_shown: bool,
}

pub struct BootstrapFinished;

impl<H: LibraryBootstrapHost> EventEmitter<BootstrapFinished> for LibraryBootstrap<H> {}

impl<H: LibraryBootstrapHost> Default for LibraryBootstrap<H> {
    fn default() -> Self {
        Self { running: None, answer: None, waiting_screen_shown: false }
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

    pub fn steps(&self) -> Option<&LibraryProgress> {
        Some(&self.running.as_ref()?.steps)
    }

    pub fn open_steps(&self) -> Option<&LibraryProgress> {
        self.running.as_ref()?.opening.as_ref()
    }

    pub fn cancellable(&self) -> bool {
        self.running.as_ref().is_some_and(|running| {
            !matches!(running.control, Control::Reset)
                && running.state.as_ref().is_some_and(|state| state.cancellable)
        })
    }

    pub fn cancel(&self) {
        let Some(running) = self.running.as_ref().filter(|_| self.cancellable()) else { return };
        match &running.control {
            Control::Join(control) => control.cancel(),
            Control::Restore(control) => control.cancel(),
            Control::Reset => {}
        }
    }

    pub fn set_waiting_screen_shown(&mut self, shown: bool) {
        if self.waiting_screen_shown != shown {
            self.waiting_screen_shown = shown;
            if let Some(Running { control: Control::Join(control), .. }) = &self.running {
                control.set_screen_shown(shown);
            }
        }
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.running.take();
        self.answer.take();
        self.waiting_screen_shown = false;
        cx.notify();
    }

    pub fn take_answer(&mut self) -> Option<Answer<H>> {
        self.answer.take()
    }

    pub fn start(
        &mut self,
        host: Arc<H>,
        run: BootstrapRun<H>,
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
        let steps = LibraryProgress::bootstrap(
            setup.feed_setup_steps(),
            move |error, _| step_error(error),
            cx,
        );
        let opening = match &run {
            BootstrapRun::Restore(RestoreLibrary::Replace { opening, .. }) => {
                let open_error = report_error.clone();
                Some(LibraryProgress::opening(
                    opening.feed_open_steps(),
                    move |error, _| open_error(error),
                    cx,
                ))
            }
            _ => None,
        };
        let (control, command): (Control<H::JoinControl>, Command<H>) = match run {
            BootstrapRun::Join(request) => {
                let control = host.join_control();
                control.set_screen_shown(self.waiting_screen_shown);
                let command = host.join(request, setup.clone(), control.clone());
                (Control::Join(control), Box::pin(command))
            }
            BootstrapRun::Restore(request) => {
                let control = BridgeCancellation::new();
                let command = host.restore(request, setup.clone(), control.clone());
                (Control::Restore(control), Box::pin(command))
            }
            BootstrapRun::Reset(request) => {
                (Control::Reset, Box::pin(host.reset(request, setup.clone())))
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
            drop(model.update(cx, |model, cx| {
                model.running.take();
                model.answer = Some(answer);
                cx.emit(BootstrapFinished);
                cx.notify();
            }));
            drop(sent);
        });
        self.running = Some(Running {
            control,
            state: None,
            steps,
            opening,
            _states: states,
            _operation: operation,
        });
        cx.notify();
    }
}
