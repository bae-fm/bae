use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{bridge_words::BridgeErrorDetails, BridgeError};
use gpui::{Context, Task};

use crate::{await_answer, PendingAnswer, PulledSubscription, UnansweredCount};

/// A live answer may change the view, repeat its state, or belong to an earlier request.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Changed,
    Unchanged,
    Stale,
}

struct Request {
    pending: Cell<Option<PendingAnswer>>,
    revision: Cell<u64>,
    running: Cell<bool>,
}

impl Request {
    fn end(&self) {
        self.running.set(false);
        self.pending.take();
    }
}

struct ActiveRead {
    request: Rc<Request>,
    pulls: Task<()>,
    cancel: Box<dyn FnOnce() -> Task<()>>,
}

/// A slot for one live concern. Replacing the source drops the old pull loop.
#[derive(Default)]
pub struct ScreenSubscription {
    active: Option<ActiveRead>,
}

impl ScreenSubscription {
    pub fn start<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: &UnansweredCount,
        cx: &Context<T>,
        mut apply: impl FnMut(&mut T, Result<S::Value, BridgeError>) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) {
        self.start_filtered(
            source,
            unanswered,
            cx,
            move |entity, answer| {
                apply(entity, answer);
                Delivery::Changed
            },
            on_cancel_error,
        );
    }

    /// Apply accepted answers and notify the screen. A rejected answer leaves the request pending.
    pub fn start_filtered<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: &UnansweredCount,
        cx: &Context<T>,
        apply: impl FnMut(&mut T, Result<S::Value, BridgeError>) -> Delivery + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) {
        self.start_with_end(source, unanswered, cx, apply, |_| {}, on_cancel_error);
    }

    /// Follow `source` into the value that `kept` names: an equal answer changes nothing and
    /// another takes its place. `on_error` hears a failure of the read, which leaves the value,
    /// and of its cancellation.
    pub fn start_value<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: &UnansweredCount,
        cx: &Context<T>,
        kept: impl Fn(&mut T) -> &mut S::Value + 'static,
        on_error: Rc<dyn Fn(BridgeError)>,
    ) where
        S::Value: PartialEq,
    {
        let on_cancel = on_error.clone();
        self.start_filtered(
            source,
            unanswered,
            cx,
            move |owner, answer| match answer {
                Ok(value) if *kept(owner) == value => Delivery::Unchanged,
                Ok(value) => {
                    *kept(owner) = value;
                    Delivery::Changed
                }
                Err(error) => {
                    on_error(error);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel(error),
        );
    }

    pub fn start_with_end<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: &UnansweredCount,
        cx: &Context<T>,
        mut apply: impl FnMut(&mut T, Result<S::Value, BridgeError>) -> Delivery + 'static,
        on_end: impl FnOnce(&mut T) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) {
        self.start_with_context(
            source,
            unanswered,
            cx,
            move |owner, answer, _| apply(owner, answer),
            on_end,
            on_cancel_error,
        );
    }

    pub fn start_with_context<S: PulledSubscription, T: 'static>(
        &mut self,
        source: Arc<S>,
        unanswered: &UnansweredCount,
        cx: &Context<T>,
        mut apply: impl FnMut(&mut T, Result<S::Value, BridgeError>, &mut Context<T>) -> Delivery
            + 'static,
        on_end: impl FnOnce(&mut T) + 'static,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
    ) {
        drop(self.stop());
        let request = Rc::new(Request {
            pending: Cell::new(Some(unanswered.begin())),
            revision: Cell::default(),
            running: Cell::new(true),
        });
        let key = Rc::downgrade(&request);
        let read = source.clone();
        let pulls = cx.spawn(async move |weak, cx| loop {
            let answer = read.clone().next().await;
            let Some(request) = key.upgrade() else { break };
            if matches!(&answer, Err(error) if error.is_silent()) {
                request.end();
                weak.update_unless_released(cx, |entity, _| on_end(entity));
                break;
            }
            if weak
                .update(cx, |entity, cx| {
                    let revision = request.revision.get();
                    let failed = answer.is_err();
                    let delivery = apply(entity, answer, cx);
                    if (delivery != Delivery::Stale || failed) && revision == request.revision.get()
                    {
                        request.pending.take();
                    }
                    if delivery == Delivery::Changed {
                        cx.notify();
                    }
                })
                .is_err()
            {
                request.end();
                break;
            }
            if !request.running.get() {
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

    pub fn is_running(&self) -> bool {
        self.active.as_ref().is_some_and(|active| active.request.running.get())
    }

    /// Count the next accepted answer after retargeting the source in place.
    pub fn expect_answer(&self, unanswered: &UnansweredCount) {
        if let Some(active) = self.active.as_ref().filter(|active| active.request.running.get()) {
            let request = &active.request;
            request.revision.set(request.revision.get().wrapping_add(1));
            request.pending.set(Some(unanswered.begin()));
        }
    }

    /// Stop delivering immediately and return the bridge cancellation for session teardown.
    pub fn stop(&mut self) -> SubscriptionEnd {
        SubscriptionEnd(self.active.take().map(|ActiveRead { request, pulls, cancel }| {
            request.end();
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

/// Dropping the wait leaves the bridge cancellation running.
pub struct SubscriptionEnd(Option<Task<()>>);

impl SubscriptionEnd {
    /// A command that waits here waits for core's answer to the cancellation.
    pub async fn wait(mut self) {
        if let Some(task) = &mut self.0 {
            await_answer(task).await;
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
