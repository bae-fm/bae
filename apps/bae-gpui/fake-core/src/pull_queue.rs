use std::collections::VecDeque;
use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::Poll;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::PulledSubscription;

use crate::owed_answers::Pull;
use crate::{OwedAnswers, RecordedCall};

/// One typed buffer per subscription. The line serializes changes to the
/// buffer with changes to the reader's place in the delivery order.
pub struct PullQueue<T> {
    line: OwedAnswers,
    id: usize,
    buffer: Mutex<VecDeque<Result<T, BridgeError>>>,
}

impl<T> PullQueue<T> {
    pub fn new(line: &OwedAnswers, name: &str, arguments: &str) -> Arc<Self> {
        Self::subscribe(line, RecordedCall::new(name, arguments), true)
    }

    pub(super) fn stream(line: &OwedAnswers, name: &str) -> Arc<Self> {
        Self::subscribe(line, RecordedCall::new(name, ""), false)
    }

    fn subscribe(line: &OwedAnswers, request: RecordedCall, first: bool) -> Arc<Self> {
        let id = line.subscribe(request, first);
        Arc::new(Self { line: line.clone(), id, buffer: Mutex::default() })
    }

    pub fn owe(&self, answer: Result<T, BridgeError>) {
        self.line.read(self.id, |read| {
            self.buffer.lock().unwrap().push_back(answer);
            read.ready = true;
        });
    }

    fn end(&self) -> Option<RecordedCall> {
        self.line.end(self.id)
    }

    pub(super) fn cancel_stream(&self) {
        if let Some(subscription) = self.end() {
            self.line.record(&format!("{}.cancel", subscription.name), "").unwrap();
        }
    }

    async fn pull(&self) -> Result<T, BridgeError> {
        self.line.start_pull(self.id)?;
        let mut pending = PendingPull { queue: self, waiting: false };
        poll_fn(|cx| {
            self.line
                .read(self.id, |read| {
                    match &mut read.pull {
                        Pull::Idle | Pull::Taken => {
                            read.pull = Pull::Waiting(cx.waker().clone());
                            pending.waiting = true;
                        }
                        Pull::Waiting(waker) if pending.waiting => waker.clone_from(cx.waker()),
                        Pull::Offered(_) if pending.waiting => {
                            let mut buffer = self.buffer.lock().unwrap();
                            let answer = buffer.pop_front().unwrap();
                            read.ready = !buffer.is_empty();
                            read.first = false;
                            read.pull = Pull::Taken;
                            pending.waiting = false;
                            return Poll::Ready(answer);
                        }
                        Pull::Waiting(_) | Pull::Offered(_) => {
                            return Poll::Ready(Err(BridgeError::internal(format!(
                                "Two pulls overlap on {}",
                                read.subscription
                            ))))
                        }
                    }
                    Poll::Pending
                })
                .unwrap_or(Poll::Ready(Err(BridgeError::Cancelled)))
        })
        .await
    }
}

struct PendingPull<'a, T> {
    queue: &'a PullQueue<T>,
    waiting: bool,
}

impl<T> Drop for PendingPull<'_, T> {
    fn drop(&mut self) {
        if self.waiting {
            self.queue.line.read(self.queue.id, |read| read.pull = Pull::Idle);
        }
    }
}

impl<T> Drop for PullQueue<T> {
    fn drop(&mut self) {
        self.end();
    }
}

impl<T: Send + 'static> PulledSubscription for PullQueue<T> {
    type Value = T;

    async fn next(self: Arc<Self>) -> Result<T, BridgeError> {
        let answer = self.pull().await;
        if matches!(answer, Err(BridgeError::Cancelled | BridgeError::ShuttingDown)) {
            self.end();
        }
        answer
    }

    async fn cancel(self: Arc<Self>) -> Result<(), BridgeError> {
        let Some(subscription) = self.end() else {
            return Ok(());
        };
        self.line
            .call(&format!("{}.cancel", subscription.name), &subscription.arguments, || Ok(()))
            .await
    }
}

/// A single answer followed by a pending pull until cancellation.
pub struct FixedSubscription<T>(Arc<PullQueue<T>>);

impl<T> FixedSubscription<T> {
    pub fn new(line: &OwedAnswers, name: &str, value: T) -> Arc<Self> {
        let queue = PullQueue::new(line, name, "");
        queue.owe(Ok(value));
        Arc::new(Self(queue))
    }
}

impl<T: Send + 'static> PulledSubscription for FixedSubscription<T> {
    type Value = T;

    async fn next(self: Arc<Self>) -> Result<T, BridgeError> {
        self.0.clone().next().await
    }

    async fn cancel(self: Arc<Self>) -> Result<(), BridgeError> {
        self.0.clone().cancel().await
    }
}

/// A detail read follows its selected record. A repeated snapshot after
/// a change owes no answer, but a retry after an error does.
pub struct SelectedRead<Id, T> {
    queue: Arc<PullQueue<T>>,
    set_id_call: String,
    selection: Mutex<Option<(Id, Option<T>)>>,
}

impl<Id: Eq + std::fmt::Display, T: Clone + PartialEq> SelectedRead<Id, T> {
    pub fn new(line: &OwedAnswers, name: &str, set_id_call: &str) -> Arc<Self> {
        Arc::new(Self {
            queue: PullQueue::new(line, name, ""),
            set_id_call: set_id_call.into(),
            selection: Mutex::default(),
        })
    }

    pub fn set_id(&self, id: Id, answer: Result<T, BridgeError>) -> Result<(), BridgeError> {
        let arguments = id.to_string();
        let mut selection = self.selection.lock().unwrap();
        self.queue.line.record(&self.set_id_call, &arguments)?;
        self.queue
            .line
            .read(self.queue.id, |read| {
                if let Pull::Offered(waker) = &read.pull {
                    read.pull = Pull::Waiting(waker.clone());
                }
                read.subscription.arguments = arguments;
                read.first = true;
                let mut buffer = self.queue.buffer.lock().unwrap();
                buffer.clear();
                *selection = Some((id, answer.as_ref().ok().cloned()));
                buffer.push_back(answer);
                read.ready = true;
            })
            .ok_or(BridgeError::Cancelled)
    }

    pub fn changed(&self, id: &Id, answer: Result<T, BridgeError>) {
        let mut selection = self.selection.lock().unwrap();
        if let Some((current, previous)) = selection.as_mut() {
            if current != id || answer.as_ref().is_ok_and(|value| Some(value) == previous.as_ref())
            {
                return;
            }
            *previous = answer.as_ref().ok().cloned();
            self.queue.owe(answer);
        }
    }
}

impl<Id: Send + 'static, T: Send + 'static> PulledSubscription for SelectedRead<Id, T> {
    type Value = T;

    async fn next(self: Arc<Self>) -> Result<T, BridgeError> {
        self.queue.clone().next().await
    }

    async fn cancel(self: Arc<Self>) -> Result<(), BridgeError> {
        self.queue.clone().cancel().await
    }
}
