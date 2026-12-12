//! The one shape a host receives values core sends many times a second in:
//! a fast value stream, keyed by bytes: a file's, release's or track's id
//! as UTF-8, or a candidate's key, which need not be text.
//!
//! A host never receives such a value in a callback, a record field or a
//! subscription of its own. A stream is written on the bridge's side as often as core makes a value, and the host pulls
//! it as it pulls every screen value: each pull answers the keys whose value
//! changed since that key's value last went out, each with its latest value,
//! or with none for a key that went away. A key's value goes out at most
//! once every [`INTERVAL`], counted from the time its last value went out,
//! and a view glides to each one over that time. A key's first value, its
//! going away (done or failed), and a value written after the key stood for
//! [`INTERVAL`] (a transfer that moves again after a pause) go out at once.
//!
//! uniffi exports no generic object, so the machinery here is generic over
//! the value a stream holds, and [`fast_value_stream!`] declares the object
//! and the change record of one value type.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bae_app_base::CancellationToken;
use bae_store::live_results::{Handed, Unreturned};
use tokio::sync::Notify;
use tokio::time::{Duration, Instant};

use crate::operation_runtime::OperationRuntime;
use crate::types::BridgeError;

/// The key of a stream that holds one value.
const ONLY_KEY: &[u8] = b"";

/// The least time between two values of one key: four values a second, the
/// time a view glides from one value to the next.
pub(crate) const INTERVAL: Duration = Duration::from_millis(250);

/// A key and its latest value, or none for a key that went away: what one
/// pull answers for a key.
pub(crate) type Change<V> = (Vec<u8>, Option<V>);

/// Each key's latest value, and what the host has not pulled yet.
pub(crate) struct StreamValues<V> {
    /// Each change to what the stream holds is one insert, remove or whole
    /// replace of the map and of what is unpulled, none of which panics
    /// partway, so a poisoned lock says nothing about it; and both `Drop`s
    /// below take it, where a panic must not start.
    held: Mutex<Held<V>>,
    /// Woken when a value becomes due sooner than the pull waiting knows of.
    /// A wake with no pull waiting is kept for the next pull.
    unpulled: Notify,
}

struct Held<V> {
    values: Values<V>,
    /// The keys whose value the host was sent and that went away since, in
    /// byte order, each with the part of the store's count of the read that
    /// took it away.
    gone: BTreeMap<Vec<u8>, Option<Unreturned>>,
    /// The feed's latest failed read since the last pull.
    failure: Option<Failure>,
    /// The parts of the store's count of what the last pull answered, until
    /// the host pulls again. In debug builds the store counts a change from
    /// the run of its query until the host asks for what comes after it.
    handed: Handed,
    /// Every change the feed wrote, sent or not, in order.
    #[cfg(test)]
    written: Vec<Change<V>>,
}

/// A failed read the host has not pulled, with its part of the store's count.
struct Failure {
    error: BridgeError,
    count: Option<Unreturned>,
}

/// What a stream holds and what is unpulled; a poisoned lock says nothing
/// about it (see [`StreamValues::held`]).
fn lock<V>(held: &Mutex<Held<V>>) -> MutexGuard<'_, Held<V>> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a stream holds: each key's value until the stream is cancelled,
/// and nothing from then on.
enum Values<V> {
    Open(HashMap<Vec<u8>, Key<V>>),
    Cancelled,
}

/// One key's latest value, and when the host was last sent one.
struct Key<V> {
    latest: V,
    /// When the key's last value went out; `None` until its first does.
    sent_at: Option<Instant>,
    /// Whether the host has `latest`.
    state: Latest,
}

/// Whether the host has a key's latest value.
enum Latest {
    Sent,
    /// `latest` changed since the key's last value went out, with the part
    /// of the store's count of a change in it, if a live query's read made
    /// one.
    Unsent(Option<Unreturned>),
}

/// When a key's latest value goes out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Due {
    /// The host has the latest value.
    Sent,
    /// The key's first value, which goes out at once.
    Now,
    /// [`INTERVAL`] after the key's last value went out: at once when that
    /// time has passed.
    At(Instant),
}

impl<V> Key<V> {
    fn due(&self) -> Due {
        match (&self.state, self.sent_at) {
            (Latest::Sent, _) => Due::Sent,
            (Latest::Unsent(_), None) => Due::Now,
            (Latest::Unsent(_), Some(at)) => Due::At(at + INTERVAL),
        }
    }
}

impl Due {
    fn by(self, now: Instant) -> bool {
        match self {
            Due::Sent => false,
            Due::Now => true,
            Due::At(at) => at <= now,
        }
    }
}

impl<V: Clone + PartialEq> Held<V> {
    /// The keys `change` writes, as one change; answers whether a value
    /// became due that was not due before, which a waiting pull must hear
    /// of. A cancelled stream takes no change.
    fn write(&mut self, count: Option<&Unreturned>, change: impl FnOnce(&mut KeyWrites<'_, V>)) -> bool {
        let Values::Open(keys) = &mut self.values else {
            return false;
        };
        let mut writes = KeyWrites {
            keys,
            gone: &mut self.gone,
            count,
            wakes: false,
            #[cfg(test)]
            written: &mut self.written,
        };
        change(&mut writes);
        writes.wakes
    }

    /// What a pull answers now: the gone keys, then every key whose value is
    /// due by `now`, in byte order, each marked sent.
    fn take_due(&mut self, now: Instant) -> Vec<Change<V>> {
        let mut changes: BTreeMap<Vec<u8>, Option<V>> = BTreeMap::new();
        for (key, count) in std::mem::take(&mut self.gone) {
            self.handed.hold_part(count);
            changes.insert(key, None);
        }
        if let Values::Open(keys) = &mut self.values {
            for (key, entry) in keys.iter_mut().filter(|(_, entry)| entry.due().by(now)) {
                entry.sent_at = Some(now);
                if let Latest::Unsent(count) = std::mem::replace(&mut entry.state, Latest::Sent) {
                    self.handed.hold_part(count);
                }
                changes.insert(key.clone(), Some(entry.latest.clone()));
            }
        }
        changes.into_iter().collect()
    }

    /// When the next value not yet due goes out, if any waits.
    fn next_due(&self) -> Option<Instant> {
        let Values::Open(keys) = &self.values else {
            return None;
        };
        keys.values()
            .filter_map(|entry| match entry.due() {
                Due::At(at) => Some(at),
                Due::Sent | Due::Now => None,
            })
            .min()
    }
}

/// One change to an open stream's keys.
pub(crate) struct KeyWrites<'a, V> {
    keys: &'a mut HashMap<Vec<u8>, Key<V>>,
    gone: &'a mut BTreeMap<Vec<u8>, Option<Unreturned>>,
    /// The part of the store's count of the read these changes come from.
    count: Option<&'a Unreturned>,
    /// Whether a value became due that was not before.
    wakes: bool,
    #[cfg(test)]
    written: &'a mut Vec<Change<V>>,
}

impl<V: Clone + PartialEq> KeyWrites<'_, V> {
    /// `key` holds `value`; the value it holds already changes nothing.
    pub(crate) fn set(&mut self, key: Vec<u8>, value: V) {
        #[cfg(test)]
        if self.keys.get(&key).is_none_or(|entry| entry.latest != value) {
            self.written.push((key.clone(), Some(value.clone())));
        }
        match self.keys.get_mut(&key) {
            Some(entry) => {
                if entry.latest != value {
                    entry.latest = value;
                    if let Latest::Sent = entry.state {
                        entry.state = Latest::Unsent(None);
                        self.wakes = true;
                    }
                }
                // A value that has not gone out holds this read's change,
                // whether or not this write changed it.
                if let Latest::Unsent(count @ None) = &mut entry.state {
                    *count = self.count.cloned();
                }
            }
            None => {
                // A key that went away and came back before a pull goes out
                // as its new value alone.
                let gone = self.gone.remove(&key).flatten();
                let count = self.count.cloned().or(gone);
                let state = Latest::Unsent(count);
                self.keys.insert(key, Key { latest: value, sent_at: None, state });
                self.wakes = true;
            }
        }
    }

    /// The stream stops naming `key`. The host hears of it at once if it
    /// was sent a value of it.
    pub(crate) fn remove(&mut self, key: &[u8]) {
        let Some(entry) = self.keys.remove(key) else {
            return;
        };
        #[cfg(test)]
        self.written.push((key.to_vec(), None));
        if entry.sent_at.is_some() {
            let unsent = match entry.state {
                Latest::Unsent(count) => count,
                Latest::Sent => None,
            };
            self.gone.insert(key.to_vec(), self.count.cloned().or(unsent));
            self.wakes = true;
        }
    }

    /// A stream of one value holds `value` under its one key, `""`.
    pub(crate) fn set_only(&mut self, value: V) {
        self.set(ONLY_KEY.into(), value);
    }

    /// A stream of one value holds nothing.
    pub(crate) fn remove_only(&mut self) {
        self.remove(ONLY_KEY);
    }

    /// The stream names every key in `all`, and none other.
    pub(crate) fn reset(&mut self, mut all: HashMap<Vec<u8>, V>) {
        let left: Vec<Vec<u8>> =
            self.keys.keys().filter(|key| !all.contains_key(*key)).cloned().collect();
        for key in left {
            self.remove(&key);
        }
        for (key, value) in all.drain() {
            self.set(key, value);
        }
    }
}

impl<V: Clone + PartialEq> StreamValues<V> {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            held: Mutex::new(Held {
                values: Values::Open(HashMap::new()),
                gone: BTreeMap::new(),
                failure: None,
                handed: Handed::default(),
                #[cfg(test)]
                written: Vec::new(),
            }),
            unpulled: Notify::new(),
        })
    }

    /// Every change the feed wrote, sent or not, in order.
    #[cfg(test)]
    pub(crate) fn written(&self) -> Vec<Change<V>> {
        lock(&self.held).written.clone()
    }

    /// The key's latest value, sent or not.
    #[cfg(test)]
    pub(crate) fn latest(&self, key: &[u8]) -> Option<V> {
        match &lock(&self.held).values {
            Values::Open(keys) => keys.get(key).map(|entry| entry.latest.clone()),
            Values::Cancelled => None,
        }
    }

    /// Change the keys, and wake a waiting pull when a value became due
    /// sooner than it knows of.
    fn write(&self, count: Option<&Unreturned>, change: impl FnOnce(&mut KeyWrites<'_, V>)) {
        let wakes = lock(&self.held).write(count, change);
        if wakes {
            self.unpulled.notify_one();
        }
    }

    /// The feed's read failed; the next pull after the keys it emptied
    /// answers with `error`. A cancelled stream takes none.
    fn fail(&self, error: BridgeError, count: Option<&Unreturned>) {
        let mut held = lock(&self.held);
        if let Values::Cancelled = held.values {
            return;
        }
        held.failure = Some(Failure { error, count: count.cloned() });
        drop(held);
        self.unpulled.notify_one();
    }

    /// Hold nothing from now on, whatever writes it; the next pull answers
    /// that each key the host was sent went away, and every one after it
    /// that the stream was cancelled.
    fn cancel(&self) {
        let mut held = lock(&self.held);
        if let Values::Open(keys) = std::mem::replace(&mut held.values, Values::Cancelled) {
            let sent = keys.into_iter().filter(|(_, entry)| entry.sent_at.is_some());
            held.gone.extend(sent.map(|(key, _)| (key, None)));
        }
        // The host that cancelled waits for none of these.
        held.gone.values_mut().for_each(|count| *count = None);
        held.handed.end();
        held.failure = None;
        drop(held);
        self.unpulled.notify_one();
    }

    /// What the host has not pulled: the keys that went away and the values
    /// due, in byte order; else the feed's failed read; else, on a cancelled
    /// stream, that it was cancelled. Waits until a value is due.
    async fn next(&self) -> Result<Vec<Change<V>>, BridgeError> {
        lock(&self.held).handed.asks_again();
        loop {
            let unpulled = self.unpulled.notified();
            let due_at = {
                let mut held = lock(&self.held);
                let changes = held.take_due(Instant::now());
                if !changes.is_empty() {
                    return Ok(changes);
                }
                if let Some(Failure { error, count }) = held.failure.take() {
                    held.handed.hold_part(count);
                    return Err(error);
                }
                if let Values::Cancelled = held.values {
                    return Err(BridgeError::Cancelled);
                }
                held.next_due()
            };
            match due_at {
                Some(at) => tokio::select! {
                    () = unpulled => {}
                    () = tokio::time::sleep_until(at) => {}
                },
                None => unpulled.await,
            }
        }
    }
}

/// The pulls of one stream object: the values its feed writes, what ends the
/// feed, and where a pull runs. Dropped, the stream is cancelled.
pub(crate) struct StreamPulls<V: Clone + PartialEq> {
    values: Arc<StreamValues<V>>,
    stop: CancellationToken,
    /// Where a pull runs.
    runtime: OperationRuntime,
}

impl<V: Clone + PartialEq + Send + 'static> StreamPulls<V> {
    pub(crate) fn new(
        values: Arc<StreamValues<V>>,
        stop: CancellationToken,
        runtime: OperationRuntime,
    ) -> Self {
        Self { values, stop, runtime }
    }

    /// End the stream's feed.
    pub(crate) fn cancel(&self) {
        self.stop.cancel();
        self.values.cancel();
    }

    /// What the host has not pulled, once some of it is due, run on the
    /// stream's runtime as the operation `operation`.
    pub(crate) async fn next(
        &self,
        operation: &'static str,
    ) -> Result<Vec<Change<V>>, BridgeError> {
        let values = self.values.clone();
        self.runtime.clone().run(operation, move || async move { values.next().await }).await
    }
}

#[cfg(test)]
impl<V: Clone + PartialEq> StreamPulls<V> {
    /// What ends the stream's feed.
    pub(crate) fn stop(&self) -> CancellationToken {
        self.stop.clone()
    }

    /// The key's latest value, sent or not.
    pub(crate) fn latest(&self, key: &[u8]) -> Option<V> {
        self.values.latest(key)
    }

    /// Every change the feed wrote, sent or not, in order.
    pub(crate) fn written(&self) -> Vec<Change<V>> {
        self.values.written()
    }
}

impl<V: Clone + PartialEq> Drop for StreamPulls<V> {
    fn drop(&mut self) {
        self.stop.cancel();
        self.values.cancel();
    }
}

/// A stream object that [`fast_value_stream!`] declares, built over the pulls
/// of its values.
pub(crate) trait FastStream: Send + Sync + 'static {
    type Value: Clone + PartialEq + Send + 'static;

    fn over(pulls: StreamPulls<Self::Value>) -> Arc<Self>;
}

/// Declares `$object`, the uniffi object a host pulls values of `$value`
/// from, and `$change`, the record one pull answers for each key.
macro_rules! fast_value_stream {
    (
        $(#[doc = $doc:literal])*
        $object:ident => $value:ty,
        $(#[doc = $change_doc:literal])*
        change: $change:ident
    ) => {
        $(#[doc = $change_doc])*
        #[derive(Debug, Clone, PartialEq, uniffi::Record)]
        pub struct $change {
            pub key: Vec<u8>,
            pub value: Option<$value>,
        }

        $(#[doc = $doc])*
        #[derive(uniffi::Object)]
        pub struct $object {
            pulls: $crate::fast_value_stream::StreamPulls<$value>,
        }

        impl $crate::fast_value_stream::FastStream for $object {
            type Value = $value;

            fn over(
                pulls: $crate::fast_value_stream::StreamPulls<$value>,
            ) -> std::sync::Arc<Self> {
                std::sync::Arc::new(Self { pulls })
            }
        }

        #[cfg(test)]
        impl $object {
            /// What ends the stream's feed.
            pub(crate) fn stop(&self) -> bae_app_base::CancellationToken {
                self.pulls.stop()
            }

            /// The key's latest value, sent or not.
            pub(crate) fn latest(&self, key: Vec<u8>) -> Option<$value> {
                self.pulls.latest(&key)
            }

            /// Every change the feed wrote, sent or not, in order.
            pub(crate) fn written(&self) -> Vec<$change> {
                self.pulls.written().into_iter().map(|(key, value)| $change { key, value }).collect()
            }
        }

        #[uniffi::export]
        impl $object {
            /// End the stream's feed: from now on it holds nothing, and
            /// nothing writes it.
            pub fn cancel(&self) {
                self.pulls.cancel();
            }
        }

        #[uniffi::export(async_runtime = "tokio")]
        impl $object {
            /// The keys whose value changed since that key's value last went
            /// out, in byte order, each with its latest value, or with none
            /// for a key that went away. A key's value goes out at most once
            /// every quarter second; its first value, its going away and a
            /// value after it stood a quarter second go out at once. Waits
            /// until a value is due. A failed read of the feed answers as
            /// that error once the keys it emptied are pulled; the stream
            /// fills again with the next read. Once cancelled, the next pull
            /// answers that each key went away, and every pull after it that
            /// it was cancelled.
            pub async fn next(
                self: std::sync::Arc<Self>,
            ) -> Result<Vec<$change>, $crate::types::BridgeError> {
                let changes = self.pulls.next(concat!(stringify!($object), ".next")).await?;
                Ok(changes.into_iter().map(|(key, value)| $change { key, value }).collect())
            }
        }
    };
}

/// What a feed does to write its stream: from `S`, the services lent for the
/// call, the watch it follows, and the writing that follows it.
pub(crate) type Writes<S> = Box<dyn FnOnce(&S) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

/// Where a feed's writes run: as the library's work, until the token it is
/// handed is cancelled, as cancelling or dropping the stream does.
pub(crate) trait RunFeed<S>: FnOnce(CancellationToken, Writes<S>) {}

impl<S, F: FnOnce(CancellationToken, Writes<S>)> RunFeed<S> for F {}

/// Run `feeding`, a feed writing a stream, as `library`'s own work until
/// `stop` is cancelled or the library closes. It is built on the runtime
/// rather than on the caller. A panic in it, a bug, ends that one feed and is
/// reported; the library's other work goes on.
pub(crate) fn deliver_until(
    library: &bae_app_base::OpenLibrary,
    diagnostics: bae_diagnostics::Diagnostics,
    stop: CancellationToken,
    feeding: impl Future<Output = ()> + Send + 'static,
) {
    let delivery = async move {
        if let Err(failed) = bae_util::task_failure::caught("feed a stream", feeding).await {
            diagnostics.panicked(failed);
        }
    };
    // A host feeds a stream only while the library is open.
    let manager = library.manager();
    if let Err(error) = manager.spawn_stoppable_task("stream feed", stop, delivery, |_| {}) {
        manager.report_bug("start a stream feed", &error);
    }
}

/// A new stream, its `writes` handed to `run`.
#[expect(
    clippy::disallowed_methods,
    reason = "fast_value_stream.rs defines each stream beside the writer its feed writes"
)]
pub(crate) fn feed<S: 'static, Stream: FastStream, Fut>(
    runtime: OperationRuntime,
    run: impl RunFeed<S>,
    writes: impl FnOnce(&S, StreamWriter<Stream::Value>) -> Fut + Send + 'static,
) -> Arc<Stream>
where
    Fut: Future<Output = ()> + Send + 'static,
{
    let values = StreamValues::new();
    let stop = CancellationToken::new();
    let writer = StreamWriter::new(values.clone());
    run(stop.clone(), Box::new(move |services| Box::pin(writes(services, writer))));
    Stream::over(StreamPulls::new(values, stop, runtime))
}

/// Two new streams written by one feed, which ends once the host has
/// cancelled or dropped both, or the library closes. Each stream is cancelled
/// on its own.
#[expect(
    clippy::disallowed_methods,
    reason = "fast_value_stream.rs defines each stream beside the writer its feed writes"
)]
pub(crate) fn feed_pair<S: 'static, Stream: FastStream, Fut>(
    runtime: OperationRuntime,
    run: impl RunFeed<S>,
    writes: impl FnOnce(&S, StreamWriter<Stream::Value>, StreamWriter<Stream::Value>) -> Fut
        + Send
        + 'static,
) -> (Arc<Stream>, Arc<Stream>)
where
    Fut: Future<Output = ()> + Send + 'static,
{
    let (first_values, second_values) = (StreamValues::new(), StreamValues::new());
    let (first_stop, second_stop) = (CancellationToken::new(), CancellationToken::new());
    let writers =
        (StreamWriter::new(first_values.clone()), StreamWriter::new(second_values.clone()));
    let both_cancelled = (first_stop.clone(), second_stop.clone());
    run(
        CancellationToken::new(),
        Box::new(move |services| {
            let writing = writes(services, writers.0, writers.1);
            Box::pin(async move {
                tokio::select! {
                    () = async {
                        both_cancelled.0.cancelled().await;
                        both_cancelled.1.cancelled().await;
                    } => {}
                    () = writing => {}
                }
            })
        }),
    );
    (
        Stream::over(StreamPulls::new(first_values, first_stop, runtime.clone())),
        Stream::over(StreamPulls::new(second_values, second_stop, runtime)),
    )
}

/// The feed's writing of a stream. Dropping it, as the feed ends, empties
/// the stream: what it held is no longer known to be current.
pub(crate) struct StreamWriter<V: Clone + PartialEq> {
    values: Arc<StreamValues<V>>,
}

impl<V: Clone + PartialEq> StreamWriter<V> {
    pub(crate) fn new(values: Arc<StreamValues<V>>) -> Self {
        Self { values }
    }

    /// Change the keys as what a read delivered, whose part of the store's
    /// count is `count`: what `change` changes counts until the host has
    /// pulled it and asks again. A write that no live query's run gave has no
    /// part, and needs no more than the methods below.
    pub(crate) fn deliver(
        &self,
        count: Option<&Unreturned>,
        change: impl FnOnce(&mut KeyWrites<'_, V>),
    ) {
        self.values.write(count, change);
    }

    /// The stream names `key` with `value`. The value it holds already
    /// changes nothing.
    pub(crate) fn set(&self, key: impl Into<Vec<u8>>, value: V) {
        let key = key.into();
        self.deliver(None, |writes| writes.set(key, value));
    }

    /// The stream stopped naming `key`.
    pub(crate) fn remove(&self, key: &[u8]) {
        self.deliver(None, |writes| writes.remove(key));
    }

    /// A stream of one value holds `value` under its one key, `""`.
    pub(crate) fn set_only(&self, value: V) {
        self.deliver(None, |writes| writes.set_only(value));
    }

    /// A stream of one value holds nothing.
    pub(crate) fn remove_only(&self) {
        self.deliver(None, |writes| writes.remove_only());
    }

    /// The stream names every key in `all`, and none other. A key whose
    /// value is the one it holds stays as it is.
    pub(crate) fn reset(&self, all: HashMap<Vec<u8>, V>) {
        self.deliver(None, |writes| writes.reset(all));
    }

    /// The feed's read failed: the stream holds nothing until the next read
    /// fills it, and the host pulls `error`. `count` is the failed read's
    /// part of the store's count.
    pub(crate) fn fail(&self, error: BridgeError, count: Option<&Unreturned>) {
        self.deliver(count, |writes| writes.reset(HashMap::new()));
        self.values.fail(error, count);
    }

    /// One key's read failed: the stream stops naming `key` until the next
    /// read of it, the other keys stay, and the host pulls `error`. `count`
    /// is the failed read's part of the store's count.
    pub(crate) fn remove_and_fail(
        &self,
        key: &[u8],
        error: BridgeError,
        count: Option<&Unreturned>,
    ) {
        self.deliver(count, |writes| writes.remove(key));
        self.values.fail(error, count);
    }
}

impl<V: Clone + PartialEq> Drop for StreamWriter<V> {
    fn drop(&mut self) {
        self.reset(HashMap::new());
    }
}

/// The stream of one value a call reports how far it has got in: the one the
/// host last handed out, pulled on the host's runtime. A call that starts
/// after the host takes a new stream writes that one; one nobody reads writes
/// nowhere.
pub(crate) struct ProgressStream<V: Clone + PartialEq> {
    /// Where the stream's pulls run.
    runtime: OperationRuntime,
    /// The stream [`Self::feed`] last handed out.
    values: Mutex<Option<Arc<StreamValues<V>>>>,
}

impl<V: Clone + PartialEq + Send + 'static> ProgressStream<V> {
    pub(crate) fn new(runtime: OperationRuntime) -> Self {
        Self { runtime, values: Mutex::new(None) }
    }

    /// A new stream, which calls from now on write. A cancelled stream holds
    /// nothing from then on.
    #[expect(
        clippy::disallowed_methods,
        reason = "fast_value_stream.rs defines each stream beside the writer its calls write"
    )]
    pub(crate) fn feed<Stream: FastStream<Value = V>>(&self) -> Arc<Stream> {
        let values = StreamValues::new();
        *self.values.lock().unwrap() = Some(values.clone());
        Stream::over(StreamPulls::new(values, CancellationToken::new(), self.runtime.clone()))
    }

    /// Where one call writes: the stream last handed out, or nowhere before
    /// the host took one.
    pub(crate) fn writer(&self) -> ProgressWriter<V> {
        ProgressWriter { writer: self.values.lock().unwrap().clone().map(StreamWriter::new) }
    }
}

/// One call's writing of a [`ProgressStream`]. Dropping it, as the call
/// ends, empties the stream.
pub(crate) struct ProgressWriter<V: Clone + PartialEq> {
    writer: Option<StreamWriter<V>>,
}

impl<V: Clone + PartialEq> ProgressWriter<V> {
    /// The stream holds `value`.
    pub(crate) fn set(&self, value: V) {
        if let Some(writer) = &self.writer {
            writer.set_only(value);
        }
    }

    /// The stream holds nothing.
    pub(crate) fn clear(&self) {
        if let Some(writer) = &self.writer {
            writer.remove_only();
        }
    }
}

#[cfg(test)]
#[path = "fast_value_stream_tests.rs"]
mod tests;
