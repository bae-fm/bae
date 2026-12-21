//! Live query subscriptions, fast values and the records the stores read.

use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeFastValueChange, BridgeMembersView, FastValueStream, MembersViewSubscription,
};
use gpui::{Context, Task};

pub trait PulledSubscription: Send + Sync + 'static {
    type Value: 'static;

    fn next(self: Arc<Self>) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send;
    fn cancel(self: Arc<Self>) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

impl PulledSubscription for MembersViewSubscription {
    type Value = BridgeMembersView;

    fn next(self: Arc<Self>) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send {
        MembersViewSubscription::next(self)
    }

    fn cancel(self: Arc<Self>) -> impl Future<Output = Result<(), BridgeError>> + Send {
        MembersViewSubscription::cancel(self)
    }
}

impl PulledSubscription for FastValueStream {
    type Value = Vec<BridgeFastValueChange>;

    fn next(self: Arc<Self>) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send {
        FastValueStream::next(self)
    }

    async fn cancel(self: Arc<Self>) -> Result<(), BridgeError> {
        FastValueStream::cancel(&self);
        Ok(())
    }
}

/// How many reads in this session still owe their first answer.
#[derive(Clone, Default)]
pub struct UnansweredCount(Arc<AtomicUsize>);

impl UnansweredCount {
    pub fn value(&self) -> usize {
        self.0.load(Ordering::Relaxed)
    }
}

/// The session keeps the strong reference for the life of one request.
/// A pull can answer that request while its weak reference still upgrades.
struct Request(Cell<Option<UnansweredCount>>);

impl Request {
    fn new(count: Option<&UnansweredCount>) -> Rc<Self> {
        if let Some(count) = count {
            count.0.fetch_add(1, Ordering::Relaxed);
        }
        Rc::new(Self(Cell::new(count.cloned())))
    }

    fn answered(&self) {
        if let Some(count) = self.0.take() {
            count.0.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        self.answered();
    }
}

struct ActiveRead {
    request: Rc<Request>,
    pulls: Task<()>,
    cancel: Box<dyn FnOnce() -> Task<()>>,
}

/// A session keeps one slot for a read. Starting a new request replaces
/// the previous one, including when the same library opens again.
#[derive(Default)]
pub struct ScreenSubscription {
    active: Option<ActiveRead>,
}

impl ScreenSubscription {
    /// Pass the session counter for reads that owe an initial answer and
    /// None for streams like progress that wait for a change.
    pub fn start<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: Option<&UnansweredCount>,
        cx: &Context<T>,
        mut apply: impl FnMut(&mut T, Result<S::Value, BridgeError>) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) {
        drop(self.stop());
        let request = Request::new(unanswered);
        let key = Rc::downgrade(&request);
        let read = source.clone();
        let pulls = cx.spawn(async move |weak, cx| loop {
            let answer = read.clone().next().await;
            let keep = weak.update(cx, |entity, cx| {
                let Some(current) = key.upgrade() else {
                    return false;
                };
                current.answered();
                if matches!(answer, Err(BridgeError::Cancelled | BridgeError::ShuttingDown)) {
                    return false;
                }
                apply(entity, answer);
                cx.notify();
                true
            });
            if !matches!(keep, Ok(true)) || key.strong_count() == 0 {
                break;
            }
        });

        let executor = cx.foreground_executor().clone();
        let cancel = Box::new(move || {
            executor.spawn(async move {
                match source.cancel().await {
                    Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                    Err(error) => on_cancel_error(error),
                }
            })
        });
        self.active = Some(ActiveRead { request, pulls, cancel });
    }

    /// Suspend immediately. A session closing its library can wait for the
    /// subscription to end before it shuts down the library's runtime.
    pub fn stop(&mut self) -> SubscriptionEnd {
        SubscriptionEnd(self.active.take().map(|ActiveRead { request, pulls, cancel }| {
            drop(request);
            drop(pulls);
            cancel()
        }))
    }
}

impl Drop for ScreenSubscription {
    fn drop(&mut self) {
        drop(self.stop());
    }
}

/// Dropping the wait must not abort the bridge's cancel operation.
pub struct SubscriptionEnd(Option<Task<()>>);

impl SubscriptionEnd {
    pub async fn wait(mut self) {
        if let Some(task) = &mut self.0 {
            task.await;
            self.0 = None;
        }
    }
}

impl Drop for SubscriptionEnd {
    fn drop(&mut self) {
        if let Some(task) = self.0.take() {
            task.detach();
        }
    }
}
