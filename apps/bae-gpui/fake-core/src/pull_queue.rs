use std::collections::VecDeque;
use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::Poll;

use bae_gpui_bae_kit::{bridge_words::BridgeErrorDetails, BridgeError};
use bae_gpui_bae_kit_services::{KeyedDetailDelivery, KeyedDetailQuery};
use bae_gpui_bae_kit_store::FastStream;
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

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
    pub fn new(line: &OwedAnswers, name: &str) -> Arc<Self> {
        Self::subscribe(line, RecordedCall::new(name, ""), true)
    }

    pub(super) fn with_arguments(line: &OwedAnswers, name: &str, arguments: &str) -> Arc<Self> {
        Self::subscribe(line, RecordedCall::new(name, arguments), true)
    }

    pub(super) fn stream(line: &OwedAnswers, name: &str) -> Arc<Self> {
        Self::subscribe(line, RecordedCall::new(name, ""), false)
    }

    pub(super) fn subscribe(line: &OwedAnswers, request: RecordedCall, first: bool) -> Arc<Self> {
        let id = line.subscribe(request, first);
        Arc::new(Self { line: line.clone(), id, buffer: Mutex::default() })
    }

    pub fn owe(&self, answer: Result<T, BridgeError>) {
        self.line.read(self.id, |read| {
            self.buffer.lock().unwrap().push_back(answer);
            read.ready = true;
        });
    }

    /// Drops the answers not yet pulled, as a list's view does with a value
    /// the screen has not taken once a later one arrives.
    pub(super) fn drop_untaken(&self) {
        self.buffer.lock().unwrap().clear();
    }

    /// The call `name`, which returns once the reader has taken each answer owed and pulled
    /// again, or the read has ended, as core's wait for a screen to take a read's answers does.
    /// It fails with what [`OwedAnswers::refuse_next`] set for it.
    pub(super) async fn call_once_caught_up(&self, name: &str) -> Result<(), BridgeError> {
        let answer = || self.line.take_refusal(name).map_or(Ok(()), Err);
        self.line.call_once_caught_up(self.id, name, answer).await
    }

    pub(super) fn expect_answer(&self) {
        self.line.read(self.id, |read| read.first = true);
    }

    fn end(&self) -> Option<RecordedCall> {
        self.line.end(self.id)
    }

    pub(super) fn cancel_stream(&self) {
        if let Some(subscription) = self.end() {
            self.line.record_infallible(&format!("{}.cancel", subscription.name));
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
                        Pull::Offered if pending.waiting => {
                            let mut buffer = self.buffer.lock().unwrap();
                            let answer = buffer.pop_front().unwrap();
                            read.ready = !buffer.is_empty();
                            read.first = false;
                            read.pull = Pull::Taken;
                            pending.waiting = false;
                            return Poll::Ready(answer);
                        }
                        Pull::Waiting(_) | Pull::Offered => {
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

/// The answers of one keyed read.
pub(super) type DetailQueue<K, V> = PullQueue<KeyedDetailDelivery<K, V>>;
/// A keyed read, and the queue of its answers.
type ReadAndQueue<K, V> = (KeyedDetailQuery<K, V>, Arc<DetailQueue<K, V>>);

/// A keyed read, with its queue. It records each id it is pointed at and owes what `answers`
/// gives for the id. `answers` also gets the queue, for a fixture that answers it again later.
/// When `answers` fails, the read stays as it was.
pub(super) fn keyed_read<K, V, A>(
    line: &OwedAnswers,
    name: &'static str,
    id: K,
    answers: impl Fn(&K, &Arc<DetailQueue<K, V>>) -> Result<A, BridgeError> + 'static,
) -> Result<ReadAndQueue<K, V>, BridgeError>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
    A: IntoIterator<Item = Result<Option<V>, BridgeError>>,
{
    let source = PullQueue::new(line, name);
    let target = source.clone();
    let line = line.clone();
    let awaiting = Arc::new(Mutex::new(None));
    let current = awaiting.clone();
    let set_id = Box::new(move |id: K| {
        line.record(&RecordedCall::new(&format!("{name}.set_id"), &format!("{id:?}")))?;
        let answers = answers(&id, &target)?;
        current.lock().unwrap().replace(id.clone());
        target.expect_answer();
        for answer in answers {
            target.owe(answer.map(|value| KeyedDetailDelivery { id: Some(id.clone()), value }));
        }
        Ok(())
    });
    set_id(id)?;
    let values = detail_values(source.clone(), awaiting);
    Ok((KeyedDetailQuery { set_id, values }, source))
}

/// Count the pending request until the pull delivers its answer, even if an
/// answer for a prior selection was already queued.
pub(super) fn detail_values<K, V>(
    source: Arc<PullQueue<KeyedDetailDelivery<K, V>>>,
    awaiting: Arc<Mutex<Option<K>>>,
) -> Arc<PulledValues<KeyedDetailDelivery<K, V>>>
where
    K: PartialEq + Send + 'static,
    V: Send + 'static,
{
    let cancel = source.clone();
    PulledValues::new(
        move || {
            let read = source.clone();
            let awaiting = awaiting.clone();
            async move {
                let answer = read.clone().next().await;
                let mut awaiting = awaiting.lock().unwrap();
                if let Some(id) = awaiting.as_ref() {
                    if matches!(&answer, Ok(value) if value.id.as_ref() != Some(id)) {
                        read.expect_answer();
                    } else {
                        awaiting.take();
                    }
                }
                answer
            }
        },
        move || cancel.clone().cancel(),
    )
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
        if matches!(&answer, Err(error) if error.is_silent()) {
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

pub struct FakeStream<C>(Arc<PullQueue<Vec<C>>>);

impl<C> FakeStream<C> {
    pub fn new(line: &OwedAnswers, name: &str) -> Arc<Self> {
        Arc::new(Self(PullQueue::stream(line, name)))
    }

    pub fn owe(&self, answer: Result<Vec<C>, BridgeError>) {
        self.0.owe(answer);
    }
}

impl<C: Send + 'static> FastStream for FakeStream<C> {
    type Change = C;

    async fn next(self: Arc<Self>) -> Result<Vec<C>, BridgeError> {
        self.0.clone().next().await
    }

    fn cancel(&self) {
        self.0.cancel_stream();
    }
}
