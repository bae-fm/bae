use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeSetupCancellation, BridgeStorageSetup, BridgeStorageSetupChange,
    BridgeStorageSetupProgress, BridgeStorageSetupRun, BridgeStorageSetupStream,
};
use bae_gpui_bae_kit_store::{
    Delivery, FastStream, LatestFeed, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount, ValueFollowing,
};
use gpui::{App, AppContext, Context, Entity, Subscription, Task};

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
        let (steps, feed) = LatestStream::feed(
            run.feed_steps(),
            |change| (change.key, change.value),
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

    pub fn follow_steps(
        &self,
        receive: impl Fn(Option<&BridgeStorageSetupProgress>, &mut App) + 'static,
    ) -> (Option<BridgeStorageSetupProgress>, ValueFollowing<BridgeStorageSetupProgress>) {
        self.steps.follow(Vec::new(), receive)
    }

    pub fn finishing(&self) -> bool {
        self.finishing
    }
}

struct Reconnecting {
    following: Entity<StorageSetupFollowing>,
    cancel: Box<dyn Fn() -> BridgeSetupCancellation>,
    _task: Task<()>,
    _finishing: Subscription,
}

#[derive(Default)]
pub struct StorageReconnection {
    reconnecting: Option<Reconnecting>,
    error: Option<BridgeError>,
}

impl StorageReconnection {
    pub fn is_running(&self) -> bool {
        self.reconnecting.is_some()
    }

    pub fn finishing(&self, cx: &App) -> bool {
        self.reconnecting.as_ref().is_some_and(|running| running.following.read(cx).finishing())
    }

    pub fn follow_steps(
        &self,
        receive: impl Fn(Option<&BridgeStorageSetupProgress>, &mut App) + 'static,
        cx: &App,
    ) -> Option<(Option<BridgeStorageSetupProgress>, ValueFollowing<BridgeStorageSetupProgress>)>
    {
        Some(self.reconnecting.as_ref()?.following.read(cx).follow_steps(receive))
    }

    pub fn error(&self) -> Option<&BridgeError> {
        self.error.as_ref()
    }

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
        if self.reconnecting.is_some() {
            return;
        }
        self.error = None;
        let run = make_run();
        let following =
            cx.new(|cx| StorageSetupFollowing::new(run.as_ref(), unanswered, on_read_error, cx));
        let finishing = cx.observe(&following, |_, _, cx| cx.notify());
        let pending = unanswered.begin();
        let operation = operation(run);
        let task = cx.spawn(async move |owner, cx| {
            let error = match operation.await {
                Ok(_) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => None,
                Err(error) => Some(error),
            };
            drop(owner.update(cx, |state, cx| {
                state.reconnecting = None;
                state.error = error;
                cx.notify();
            }));
            drop(pending);
        });
        self.reconnecting = Some(Reconnecting {
            following,
            cancel: Box::new(cancel),
            _task: task,
            _finishing: finishing,
        });
        cx.notify();
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(reconnecting) = &self.reconnecting {
            if reconnecting.following.read(cx).finishing() {
                return;
            }
            if matches!((reconnecting.cancel)(), BridgeSetupCancellation::NoSetup) {
                self.reconnecting = None;
                cx.notify();
            }
        }
    }
}
