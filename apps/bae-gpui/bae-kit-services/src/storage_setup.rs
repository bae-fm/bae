use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics::error_failed_call, BridgeError, BridgeSetupCancellation, BridgeStorageSetup,
    BridgeStorageSetupChange, BridgeStorageSetupProgress, BridgeStorageSetupRun,
    BridgeStorageSetupStream,
};
use bae_gpui_bae_kit_store::{
    Delivery, FastStream, LatestFeed, LatestSource, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Subscription, Task};

pub trait StorageSetupRun: Send + Sync + 'static {
    type Steps: FastStream<Change = BridgeStorageSetupChange>;

    fn feed_steps(&self) -> Arc<Self::Steps>;
    fn subscribe_finishing(&self) -> Arc<PulledValues<bool>>;
}

impl StorageSetupRun for BridgeStorageSetupRun {
    type Steps = BridgeStorageSetupStream;

    fn feed_steps(&self) -> Arc<Self::Steps> {
        self.feed_setup_steps()
    }

    fn subscribe_finishing(&self) -> Arc<PulledValues<bool>> {
        let source = self.subscribe_storage_finishing();
        let cancel = source.clone();
        PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
    }
}

pub struct StorageSetupFollowing {
    steps: LatestStream<BridgeStorageSetupProgress>,
    finishing: bool,
    _steps_feed: LatestFeed<BridgeStorageSetupProgress>,
    _finishing_read: ScreenSubscription,
}

impl StorageSetupFollowing {
    pub fn new(
        run: &impl StorageSetupRun,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let on_error = Rc::new(on_error);
        let steps_error = on_error.clone();
        let (steps, feed) = LatestStream::storage_setup_progress(
            run.feed_steps(),
            move |error, _| steps_error(error),
            cx,
        );
        let mut finishing_read = ScreenSubscription::default();
        let on_cancel = on_error.clone();
        finishing_read.start_filtered(
            run.subscribe_finishing(),
            unanswered,
            cx,
            move |following: &mut Self, answer| match answer {
                Ok(value) if value == following.finishing => Delivery::Unchanged,
                Ok(value) => {
                    following.finishing = value;
                    Delivery::Changed
                }
                Err(error) => {
                    on_error(error);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel(error),
        );
        Self { steps, finishing: false, _steps_feed: feed, _finishing_read: finishing_read }
    }

    /// The step the setup runs, while it runs one.
    pub fn steps(&self) -> LatestSource<BridgeStorageSetupProgress> {
        self.steps.only()
    }

    pub fn finishing(&self) -> bool {
        self.finishing
    }
}

struct Running {
    following: Entity<StorageSetupFollowing>,
    cancel: Box<dyn Fn() -> BridgeSetupCancellation>,
    /// Whether the person cancelled the run, which core is undoing.
    cancelling: bool,
    _task: Task<()>,
    _finishing: Subscription,
}

impl Running {
    /// Whether Cancel can stop the setup: until it is past its point of no return, and not once
    /// the person has cancelled it.
    fn cancel_offered(&self, cx: &App) -> bool {
        !self.cancelling && !self.following.read(cx).finishing()
    }
}

/// How a storage setup that a view ran ended. A run that the person cancelled or left ends with
/// neither.
pub enum StorageSetupEnd {
    Connected(BridgeStorageSetup),
    Failed(BridgeError),
}

/// One storage setup that a view runs: its steps while it runs and the person's Cancel of it.
/// The view hears how it ended. Before its point of no return a cancel undoes the setup, and the
/// run goes on as cancelling until the setup's call ends. Past that point the setup finishes.
#[derive(Default)]
pub struct StorageSetupRunner {
    running: Option<Running>,
}

impl EventEmitter<StorageSetupEnd> for StorageSetupRunner {}

impl StorageSetupRunner {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Whether the person cancelled the running setup, which core is undoing.
    pub fn is_cancelling(&self) -> bool {
        self.running.as_ref().is_some_and(|running| running.cancelling)
    }

    /// Whether Cancel can stop the running setup.
    pub fn cancel_offered(&self, cx: &App) -> bool {
        self.running.as_ref().is_some_and(|running| running.cancel_offered(cx))
    }

    /// The step the setup runs.
    pub fn steps(&self, cx: &App) -> Option<LatestSource<BridgeStorageSetupProgress>> {
        Some(self.running.as_ref()?.following.read(cx).steps())
    }

    /// Run `operation` on the setup that `make_run` makes, unless a setup already runs.
    pub fn run<R, Operation>(
        &mut self,
        make_run: impl FnOnce() -> Arc<R>,
        operation: impl FnOnce(Arc<R>) -> Operation,
        cancel: impl Fn() -> BridgeSetupCancellation + 'static,
        unanswered: &UnansweredCount,
        on_read_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) where
        R: StorageSetupRun,
        Operation: Future<Output = Result<BridgeStorageSetup, BridgeError>> + 'static,
    {
        if self.running.is_some() {
            return;
        }
        let run = make_run();
        let following =
            cx.new(|cx| StorageSetupFollowing::new(run.as_ref(), unanswered, on_read_error, cx));
        let finishing = cx.observe(&following, |_, _, cx| cx.notify());
        let mut command = unanswered.command();
        let operation = operation(run);
        let task = cx.spawn(async move |owner, cx| {
            let answer = command.run(operation).await;
            owner.update_unless_released(cx, |runner, cx| runner.ended(answer, cx));
            drop(command);
        });
        self.running = Some(Running {
            following,
            cancel: Box::new(cancel),
            cancelling: false,
            _task: task,
            _finishing: finishing,
        });
        cx.notify();
    }

    fn ended(&mut self, answer: Result<BridgeStorageSetup, BridgeError>, cx: &mut Context<Self>) {
        let cancelling = self.running.take().is_some_and(|running| running.cancelling);
        match answer {
            Ok(setup) => cx.emit(StorageSetupEnd::Connected(setup)),
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
            // The person cancelled, so nothing says how the call ended.
            Err(error) if cancelling => {
                tracing::debug!(?error, "A cancelled storage setup failed");
            }
            Err(error) => {
                error_failed_call("Set up storage", &error);
                cx.emit(StorageSetupEnd::Failed(error));
            }
        }
        cx.notify();
    }

    /// The person's Cancel. Before the point of no return core undoes the setup and its call
    /// ends cancelled. A setup that core isn't running yet is dropped with its call. Past the
    /// point the setup finishes.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        let Some(running) = self.running.as_mut().filter(|running| running.cancel_offered(cx))
        else {
            return;
        };
        match (running.cancel)() {
            BridgeSetupCancellation::Undoing => running.cancelling = true,
            BridgeSetupCancellation::NoSetup => self.running = None,
            BridgeSetupCancellation::Finishing => return,
        }
        cx.notify();
    }

    /// Drop the running setup with its call, as the view that ran it goes away: nothing hears how
    /// it ends.
    pub fn leave(&mut self, cx: &mut Context<Self>) {
        if self.running.take().is_some() {
            cx.notify();
        }
    }
}
