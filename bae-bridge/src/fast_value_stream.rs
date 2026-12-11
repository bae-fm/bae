//! The one shape a host receives values core sends many times a second in:
//! a `FastValueStream`, keyed by bytes: a file's, release's or track's id
//! as UTF-8, or a candidate's key, which need not be text.
//!
//! A host never receives such a value in a callback, a record field or a
//! subscription of its own. A stream built in [`crate::screens`] is written
//! on the bridge's side as often as core makes a value, and the host pulls
//! it as it pulls every screen value: each pull answers the keys whose value
//! changed since that key's value last went out, each with its latest value,
//! or with none for a key that went away. A key's value goes out at most
//! once every [`INTERVAL`], counted from the time its last value went out,
//! and a view glides to each one over that time. A key's first value, its
//! going away (done or failed), and a value written after the key stood for
//! [`INTERVAL`] (a transfer that moves again after a pause) go out at once.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bae_app_base::CancellationToken;
use tokio::sync::Notify;
use tokio::time::{Duration, Instant};

use crate::operation_runtime::OperationRuntime;
use crate::types::{BridgeError, BridgeFastValue, BridgeFastValueChange};

/// The key of a stream that holds one value.
const ONLY_KEY: &[u8] = b"";

/// The least time between two values of one key: four values a second, the
/// time a view glides from one value to the next.
pub(crate) const INTERVAL: Duration = Duration::from_millis(250);

/// Each key's latest value, and what the host has not pulled yet.
pub(crate) struct StreamValues {
    /// Each change to what the stream holds is one insert, remove or whole
    /// replace of the map and of what is unpulled, none of which panics
    /// partway, so a poisoned lock says nothing about it; and both `Drop`s
    /// below take it, where a panic must not start.
    held: Mutex<Held>,
    /// Woken when a value becomes due sooner than the pull waiting knows of.
    /// A wake with no pull waiting is kept for the next pull.
    unpulled: Notify,
}

struct Held {
    values: Values,
    /// The keys whose value the host was sent and that went away since, in
    /// byte order.
    gone: BTreeSet<Vec<u8>>,
    /// The feed's latest failed read since the last pull.
    failure: Option<BridgeError>,
    /// Every change the feed wrote, sent or not, in order.
    #[cfg(test)]
    written: Vec<BridgeFastValueChange>,
}

/// What a stream holds and what is unpulled; a poisoned lock says nothing
/// about it (see [`StreamValues::held`]).
fn lock(held: &Mutex<Held>) -> MutexGuard<'_, Held> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a stream holds: each key's value until the stream is cancelled,
/// and nothing from then on.
enum Values {
    Open(HashMap<Vec<u8>, Key>),
    Cancelled,
}

/// One key's latest value, and when the host was last sent one.
struct Key {
    latest: BridgeFastValue,
    /// When the key's last value went out; `None` until its first does.
    sent_at: Option<Instant>,
    /// Whether `latest` changed since the key's last value went out.
    unsent: bool,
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

impl Key {
    fn due(&self) -> Due {
        match self.sent_at {
            _ if !self.unsent => Due::Sent,
            None => Due::Now,
            Some(at) => Due::At(at + INTERVAL),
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

impl Held {
    /// The keys `change` writes, as one change; answers whether a value
    /// became due that was not due before, which a waiting pull must hear
    /// of. A cancelled stream takes no change.
    fn write(&mut self, change: impl FnOnce(&mut Writes<'_>)) -> bool {
        let Values::Open(keys) = &mut self.values else {
            return false;
        };
        let mut writes = Writes {
            keys,
            gone: &mut self.gone,
            wakes: false,
            #[cfg(test)]
            written: &mut self.written,
        };
        change(&mut writes);
        writes.wakes
    }

    /// What a pull answers now: the gone keys, then every key whose value is
    /// due by `now`, in byte order, each marked sent.
    fn take_due(&mut self, now: Instant) -> Vec<BridgeFastValueChange> {
        let mut changes: BTreeMap<Vec<u8>, Option<BridgeFastValue>> =
            std::mem::take(&mut self.gone).into_iter().map(|key| (key, None)).collect();
        if let Values::Open(keys) = &mut self.values {
            for (key, entry) in keys.iter_mut().filter(|(_, entry)| entry.due().by(now)) {
                entry.sent_at = Some(now);
                entry.unsent = false;
                changes.insert(key.clone(), Some(entry.latest.clone()));
            }
        }
        changes.into_iter().map(|(key, value)| BridgeFastValueChange { key, value }).collect()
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
struct Writes<'a> {
    keys: &'a mut HashMap<Vec<u8>, Key>,
    gone: &'a mut BTreeSet<Vec<u8>>,
    /// Whether a value became due that was not before.
    wakes: bool,
    #[cfg(test)]
    written: &'a mut Vec<BridgeFastValueChange>,
}

impl Writes<'_> {
    /// `key` holds `value`; the value it holds already changes nothing.
    fn set(&mut self, key: Vec<u8>, value: BridgeFastValue) {
        #[cfg(test)]
        if self.keys.get(&key).is_none_or(|entry| entry.latest != value) {
            self.written
                .push(BridgeFastValueChange { key: key.clone(), value: Some(value.clone()) });
        }
        match self.keys.get_mut(&key) {
            Some(entry) => {
                if entry.latest == value {
                    return;
                }
                self.wakes |= !entry.unsent;
                entry.latest = value;
                entry.unsent = true;
            }
            None => {
                // A key that went away and came back before a pull goes out
                // as its new value alone.
                self.gone.remove(&key);
                self.keys.insert(key, Key { latest: value, sent_at: None, unsent: true });
                self.wakes = true;
            }
        }
    }

    /// The stream stops naming `key`. The host hears of it at once if it
    /// was sent a value of it.
    fn remove(&mut self, key: &[u8]) {
        let Some(entry) = self.keys.remove(key) else {
            return;
        };
        #[cfg(test)]
        self.written.push(BridgeFastValueChange { key: key.to_vec(), value: None });
        if entry.sent_at.is_some() {
            self.gone.insert(key.to_vec());
            self.wakes = true;
        }
    }

    /// The stream names every key in `all`, and none other.
    fn reset(&mut self, mut all: HashMap<Vec<u8>, BridgeFastValue>) {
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

impl StreamValues {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            held: Mutex::new(Held {
                values: Values::Open(HashMap::new()),
                gone: BTreeSet::new(),
                failure: None,
                #[cfg(test)]
                written: Vec::new(),
            }),
            unpulled: Notify::new(),
        })
    }

    /// Every change the feed wrote, sent or not, in order.
    #[cfg(test)]
    pub(crate) fn written(&self) -> Vec<BridgeFastValueChange> {
        lock(&self.held).written.clone()
    }

    /// The key's latest value, sent or not.
    #[cfg(test)]
    pub(crate) fn latest(&self, key: &[u8]) -> Option<BridgeFastValue> {
        match &lock(&self.held).values {
            Values::Open(keys) => keys.get(key).map(|entry| entry.latest.clone()),
            Values::Cancelled => None,
        }
    }

    /// Change the keys, and wake a waiting pull when a value became due
    /// sooner than it knows of.
    fn write(&self, change: impl FnOnce(&mut Writes<'_>)) {
        let wakes = lock(&self.held).write(change);
        if wakes {
            self.unpulled.notify_one();
        }
    }

    /// The feed's read failed; the next pull after the keys it emptied
    /// answers with `error`. A cancelled stream takes none.
    fn fail(&self, error: BridgeError) {
        let mut held = lock(&self.held);
        if let Values::Cancelled = held.values {
            return;
        }
        held.failure = Some(error);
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
            held.gone.extend(sent.map(|(key, _)| key));
        }
        held.failure = None;
        drop(held);
        self.unpulled.notify_one();
    }

    /// What the host has not pulled: the keys that went away and the values
    /// due, in byte order; else the feed's failed read; else, on a cancelled
    /// stream, that it was cancelled. Waits until a value is due.
    async fn next(&self) -> Result<Vec<BridgeFastValueChange>, BridgeError> {
        loop {
            let unpulled = self.unpulled.notified();
            let due_at = {
                let mut held = lock(&self.held);
                let changes = held.take_due(Instant::now());
                if !changes.is_empty() {
                    return Ok(changes);
                }
                if let Some(failure) = held.failure.take() {
                    return Err(failure);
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

/// The values of each key one fast stream names, written by the feed that
/// makes them until the stream is cancelled or dropped, or the library
/// closes, and pulled by the host. Cancelled, it holds nothing and nothing
/// writes it.
#[derive(uniffi::Object)]
pub struct FastValueStream {
    values: Arc<StreamValues>,
    stop: CancellationToken,
    /// Where a pull runs.
    runtime: OperationRuntime,
}

impl FastValueStream {
    pub(crate) fn new(
        values: Arc<StreamValues>,
        stop: CancellationToken,
        runtime: OperationRuntime,
    ) -> Self {
        Self { values, stop, runtime }
    }
}

#[cfg(test)]
impl FastValueStream {
    /// The key's latest value, sent or not.
    pub(crate) fn latest(&self, key: Vec<u8>) -> Option<BridgeFastValue> {
        self.values.latest(&key)
    }

    /// Every change the feed wrote, sent or not, in order.
    pub(crate) fn written(&self) -> Vec<BridgeFastValueChange> {
        self.values.written()
    }
}

#[uniffi::export]
impl FastValueStream {
    /// End the stream's feed: from now on it holds nothing, and nothing
    /// writes it.
    pub fn cancel(&self) {
        self.stop.cancel();
        self.values.cancel();
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl FastValueStream {
    /// The keys whose value changed since that key's value last went out, in
    /// byte order, each with its latest value, or with none for a key that
    /// went away. A key's value goes out at most once every quarter second;
    /// its first value, its going away and a value after it stood a quarter
    /// second go out at once. Waits until a value is due. A failed read of
    /// the feed answers as that error once the keys it emptied are pulled;
    /// the stream fills again with the next read. Once cancelled, the next
    /// pull answers that each key went away, and every pull after it that it
    /// was cancelled.
    pub async fn next(self: Arc<Self>) -> Result<Vec<BridgeFastValueChange>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime.run("FastValueStream.next", move || async move { self.values.next().await }).await
    }
}

impl Drop for FastValueStream {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// What `feed_outbox_transfers` hands the host: the two streams one read of
/// the outbox's transfers writes.
#[derive(uniffi::Enum)]
pub enum BridgeOutboxFeeds {
    Streams {
        /// Each release with files being sent, by release id. A failed read
        /// empties the stream and is pulled as an error; the next read fills
        /// it again.
        releases: Arc<FastValueStream>,
        /// The files being sent together, under the one key `""` while any
        /// file is being sent; with none, it holds nothing. A failed read is
        /// told as the releases' stream's is.
        total: Arc<FastValueStream>,
    },
}

/// The feed's writing of a stream. Dropping it, as the feed ends, empties
/// the stream: what it held is no longer known to be current.
pub(crate) struct StreamWriter {
    values: Arc<StreamValues>,
}

impl StreamWriter {
    pub(crate) fn new(values: Arc<StreamValues>) -> Self {
        Self { values }
    }

    /// The stream names `key` with `value`. The value it holds already
    /// changes nothing.
    pub(crate) fn set(&self, key: impl Into<Vec<u8>>, value: BridgeFastValue) {
        let key = key.into();
        self.values.write(|writes| writes.set(key, value));
    }

    /// The stream stopped naming `key`.
    pub(crate) fn remove(&self, key: &[u8]) {
        self.values.write(|writes| writes.remove(key));
    }

    /// A stream of one value holds `value` under its one key, `""`.
    pub(crate) fn set_only(&self, value: BridgeFastValue) {
        self.set(ONLY_KEY, value);
    }

    /// A stream of one value holds nothing.
    pub(crate) fn remove_only(&self) {
        self.remove(ONLY_KEY);
    }

    /// The stream names every key in `all`, and none other. A key whose
    /// value is the one it holds stays as it is.
    pub(crate) fn reset(&self, all: HashMap<Vec<u8>, BridgeFastValue>) {
        self.values.write(|writes| writes.reset(all));
    }

    /// The feed's read failed: the stream holds nothing until the next read
    /// fills it, and the host pulls `error`.
    pub(crate) fn fail(&self, error: BridgeError) {
        self.reset(HashMap::new());
        self.values.fail(error);
    }

    /// One key's read failed: the stream stops naming `key` until the next
    /// read of it, the other keys stay, and the host pulls `error`.
    pub(crate) fn remove_and_fail(&self, key: &[u8], error: BridgeError) {
        self.remove(key);
        self.values.fail(error);
    }
}

impl Drop for StreamWriter {
    fn drop(&mut self) {
        self.reset(HashMap::new());
    }
}

/// The stream of one value a call reports how far it has got in: the one the
/// host last handed out, pulled on the host's runtime. A call that starts
/// after the host takes a new stream writes that one; one nobody reads writes
/// nowhere.
pub(crate) struct ProgressStream {
    /// Where the stream's pulls run.
    runtime: OperationRuntime,
    /// The stream [`Self::feed`] last handed out.
    values: Mutex<Option<Arc<StreamValues>>>,
}

impl ProgressStream {
    pub(crate) fn new(runtime: OperationRuntime) -> Self {
        Self { runtime, values: Mutex::new(None) }
    }

    /// A new stream, which calls from now on write. A cancelled stream holds
    /// nothing from then on.
    #[expect(
        clippy::disallowed_methods,
        reason = "fast_value_stream.rs defines the stream beside its writer: each feed builds the stream and the values its writer writes"
    )]
    pub(crate) fn feed(&self) -> Arc<FastValueStream> {
        let values = StreamValues::new();
        *self.values.lock().unwrap() = Some(values.clone());
        Arc::new(FastValueStream::new(values, CancellationToken::new(), self.runtime.clone()))
    }

    /// Where one call writes: the stream last handed out, or nowhere before
    /// the host took one.
    pub(crate) fn writer(&self) -> ProgressWriter {
        ProgressWriter { writer: self.values.lock().unwrap().clone().map(StreamWriter::new) }
    }
}

/// One call's writing of a [`ProgressStream`]. Dropping it, as the call
/// ends, empties the stream.
pub(crate) struct ProgressWriter {
    writer: Option<StreamWriter>,
}

impl ProgressWriter {
    /// The stream holds `value`.
    pub(crate) fn set(&self, value: BridgeFastValue) {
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
