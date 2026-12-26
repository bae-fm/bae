//! A playback file's buffer: the chunks its readers will read soon and just
//! read, in memory.
//!
//! `BufferPolicy` (`buffer_policy.rs`) decides which chunks of the file the
//! buffer holds and fetches; this module carries its actions out. It keeps
//! each held chunk as the bytes the fetch delivered, sliced and never copied, so
//! a held chunk's bytes stay where they are until the chunk is dropped.
//!
//! Storage and read cursors are separate: the buffer is shared (via `Arc`) across
//! every track that plays from the same file, and each decoder gets its own
//! `BufferReader` with an independent position. Readers never conflict.

use crate::buffer_policy::{
    Action, BufferPolicy, Event, FetchKind, FetchRun, ReaderId, CHUNK_SIZE,
};
#[cfg(any(test, feature = "test-instrumentation"))]
use bae_util::test_channels::HANG_GUARD;
use bytes::Bytes;
use futures_util::stream::{FuturesUnordered, StreamExt};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;
use tokio::sync::Notify;
use tracing::{debug, error, warn};

/// How much a fill fetches at a time unless its owner says otherwise: 64 chunks,
/// 4 MiB. The buffer keeps one window behind a reader, eight ahead of it, and the
/// file's first window with one AVIO buffer past it.
pub const FILL_WINDOW_SIZE: u64 = CHUNK_SIZE * 64;

/// Hands each buffer a small process-unique id so the fill's per-window fetch
/// logs and the decoder's first-sample log can be tied to one track's stream.
static NEXT_BUFFER_ID: AtomicU64 = AtomicU64::new(0);

/// The chunk that holds byte `pos`.
fn chunk_of(pos: u64) -> u64 {
    pos / CHUNK_SIZE
}

/// The chunks that cover the bytes.
fn covering_chunks(bytes: Range<u64>) -> Range<u64> {
    let first = chunk_of(bytes.start);
    let end = if bytes.is_empty() { first } else { bytes.end.div_ceil(CHUNK_SIZE) };
    first..end
}

/// The bytes of a bounded chunk range, including any partial final chunk.
fn byte_range(chunks: Range<u64>, size: u64) -> Range<u64> {
    chunks.start * CHUNK_SIZE..chunks.end.saturating_mul(CHUNK_SIZE).min(size)
}

/// Why a buffer's source stopped delivering bytes: the error its fill hit,
/// shared by every reader of the buffer. A decoder reports it as the cause of
/// its stop, with the error's own text and causes; what kind of failure it is
/// stays with the fill's owner, which gets the same error typed.
#[derive(Debug, Clone, thiserror::Error)]
#[error(transparent)]
pub struct SourceReadError(Arc<dyn std::error::Error + Send + Sync>);

impl SourceReadError {
    /// The failure `error` stands for, shared with whoever else holds it.
    pub fn new(error: Arc<impl std::error::Error + Send + Sync + 'static>) -> Self {
        Self(error)
    }

    /// The failure this stands for, which `source` doesn't give: a
    /// transparent error's source is its inner error's.
    pub fn shared(&self) -> &(dyn std::error::Error + 'static) {
        self.0.as_ref()
    }

    /// Whether this is the failure `error` stands for, rather than a copy.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn shares<E>(&self, error: &Arc<E>) -> bool {
        std::ptr::addr_eq(Arc::as_ptr(&self.0), Arc::as_ptr(error))
    }
}

/// The source delivered fewer bytes than the fill asked it for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("Source read returned {received} bytes for requested {requested} at {offset}")]
pub struct ShortRead {
    pub offset: u64,
    pub requested: u64,
    pub received: u64,
}

/// Why a buffer stopped serving bytes. Terminal: the first stop wins and a
/// buffer never resumes.
#[derive(Debug, Clone)]
pub enum BufferStop {
    /// Torn down by its owner (playback stopped, a preview ended). Nothing
    /// failed; the readers just stop.
    Cancelled,
    /// The fill could not read the source. The error is the read's own (a
    /// missing file, a full disk, a dropped network volume, a cloud fetch), so
    /// a reader that hits it reports *that*, not whatever its decoder makes of
    /// the bytes that never came.
    Failed(SourceReadError),
}

/// What a policy step changed outside the policy.
#[derive(Default)]
struct Effects {
    /// Fetches are waiting for the fill.
    fetches: bool,
    /// The held chunks changed.
    held_changed: bool,
    /// Chunks arrived.
    readers_woken: bool,
}

/// Internal state protected by mutex.
struct SparseInner {
    /// Which chunks are held and fetched, and where each reader is.
    policy: BufferPolicy,
    /// The held chunks' bytes, each a slice of the fetch that delivered it.
    chunks: HashMap<u64, Bytes>,
    /// Fetches the policy asked for that the fill has not started.
    pending: Vec<FetchRun>,
    /// How many seek holds the policy has been told of.
    seen_holds: u32,
    /// Set once the buffer stops: stops both the fill (the producer) and the
    /// decoders (the consumers), and says why.
    stop: Option<BufferStop>,
    /// How many `read()` calls are parked on `data_available`. A test waits on
    /// it to act only once a reader is provably blocked.
    #[cfg(any(test, feature = "test-instrumentation"))]
    parked_reads: usize,
}

impl SparseInner {
    /// Give `event` to the policy and carry out its actions.
    fn step(&mut self, event: Event<&Bytes>) -> Effects {
        let mut effects = Effects::default();
        for action in self.policy.step(event) {
            match action {
                Action::Fetch(run) => {
                    self.pending.push(run);
                    effects.fetches = true;
                }
                Action::Store { chunks, fetch_start, data } => {
                    for chunk in chunks {
                        let index = chunk - fetch_start;
                        let range = byte_range(index..index + 1, data.len() as u64);
                        self.chunks
                            .insert(chunk, data.slice(range.start as usize..range.end as usize));
                    }
                    effects.held_changed = true;
                }
                Action::Drop(chunks) => {
                    for chunk in chunks {
                        self.chunks.remove(&chunk);
                    }
                    effects.held_changed = true;
                }
                Action::WakeReaders => effects.readers_woken = true,
            }
        }
        effects
    }
}

/// Thread-safe streaming buffer: the chunks of one file in memory.
/// `new_reader` mints an independent read cursor over it, and the fill (see
/// `fill_on_demand`) fetches what the policy asks for.
pub struct SparseStreamingBuffer {
    inner: Mutex<SparseInner>,
    /// Total file size, known up front from the source size. Reaching it
    /// (`read_pos >= total_size`) is end-of-file: the decoder gets EOF by
    /// position, so the whole file never has to be buffered to signal the end.
    /// Immutable after construction, so it lives outside the mutex.
    total_size: u64,
    /// Notifies all waiting readers when new data arrives or state changes.
    data_available: Condvar,
    /// Woken when a `read()` parks.
    #[cfg(any(test, feature = "test-instrumentation"))]
    read_parked: Condvar,
    /// Wakes the async fill loop when the policy asks for a fetch, the buffer is
    /// cancelled, or the buffer itself is dropped. The fill parks here once it has
    /// nothing to fetch. `Arc`, not owned, because the fill holds only a `Weak`
    /// to the buffer and must still be wakeable from the buffer's `Drop` (the
    /// signal that its last real user is gone) so it can observe the failed
    /// upgrade and exit instead of leaking.
    fill_wake: Arc<Notify>,
    /// How many seeks hold the chunks their old readers kept: one for each
    /// [`SeekHold`] alive. A hold counts itself out and wakes the fill, which
    /// tells the policy before it takes its next fetches.
    seek_holds: Arc<AtomicU32>,
    /// Hands out a unique id per reader so the policy tells them apart.
    next_reader_id: AtomicU64,
    /// Process-unique id for this buffer, for log correlation (the fill's
    /// per-window fetch logs and the decoder's first-sample log carry it) and as
    /// the playback fetch arbiter's foreground designation.
    id: u64,
    /// The byte ranges the buffer holds, sorted and none touching, told
    /// each time they change: a window landing or bytes dropped. Kept apart
    /// from the state lock, so a reader of the ranges never waits on a
    /// decoder's read.
    held: tokio::sync::watch::Sender<Vec<Range<u64>>>,
    /// Wakes sent to the fill, and the count it had been told of when it last
    /// found nothing to fetch (`None` before it first does).
    #[cfg(any(test, feature = "test-instrumentation"))]
    fill_wakes: AtomicU64,
    #[cfg(any(test, feature = "test-instrumentation"))]
    fill_settled: tokio::sync::watch::Sender<Option<u64>>,
    /// Total bytes landed into this buffer (every fetch that landed,
    /// including a window re-fetched after a backward seek). Lets the decoder
    /// report how much was fetched from the source to reach the first audio
    /// sample.
    bytes_fetched: AtomicU64,
    /// Every byte offset a reader was positioned at when `read()` served bytes,
    /// in call order. Lets a test see the demuxer's actual read pattern -- e.g.
    /// whether a seek jumped near the target (seektable) or read the file's end
    /// and bisected (binary search).
    #[cfg(any(test, feature = "test-instrumentation"))]
    read_log: Mutex<Vec<u64>>,
    /// Set by a test to make every `read()` panic, standing in for a bug in
    /// the read path so the test can follow where that panic goes.
    #[cfg(any(test, feature = "test-instrumentation"))]
    reads_panic: std::sync::atomic::AtomicBool,
}

impl SparseStreamingBuffer {
    /// Create a new empty buffer over a file of `total_size` bytes.
    pub fn new(total_size: u64) -> Self {
        Self {
            inner: Mutex::new(SparseInner {
                policy: BufferPolicy::new(total_size, FILL_WINDOW_SIZE),
                chunks: HashMap::new(),
                pending: Vec::new(),
                seen_holds: 0,
                stop: None,
                #[cfg(any(test, feature = "test-instrumentation"))]
                parked_reads: 0,
            }),
            total_size,
            data_available: Condvar::new(),
            #[cfg(any(test, feature = "test-instrumentation"))]
            read_parked: Condvar::new(),
            fill_wake: Arc::new(Notify::new()),
            seek_holds: Arc::new(AtomicU32::new(0)),
            next_reader_id: AtomicU64::new(0),
            id: NEXT_BUFFER_ID.fetch_add(1, Ordering::Relaxed),
            held: tokio::sync::watch::Sender::new(Vec::new()),
            #[cfg(any(test, feature = "test-instrumentation"))]
            fill_wakes: AtomicU64::new(0),
            #[cfg(any(test, feature = "test-instrumentation"))]
            fill_settled: tokio::sync::watch::Sender::new(None),
            bytes_fetched: AtomicU64::new(0),
            #[cfg(any(test, feature = "test-instrumentation"))]
            read_log: Mutex::new(Vec::new()),
            #[cfg(any(test, feature = "test-instrumentation"))]
            reads_panic: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// The buffer's state. A panic while it was held may have left the held
    /// chunks and the policy out of step, so those bytes are dropped and the
    /// fill fetches what its readers need again; the stop and the readers'
    /// positions change in single steps, so they stand. The panic itself is
    /// reported where it was caught: in the fill, or in the decoder whose read
    /// panicked.
    fn state(&self) -> MutexGuard<'_, SparseInner> {
        self.inner.lock().unwrap_or_else(|poisoned| self.recovered(poisoned.into_inner()))
    }

    /// `inner`, which a panic left poisoned, with its bytes dropped and the
    /// poison cleared.
    fn recovered<'a>(
        &'a self,
        mut inner: MutexGuard<'a, SparseInner>,
    ) -> MutexGuard<'a, SparseInner> {
        error!(
            buffer = self.id,
            "a panic left the buffer's bytes partway through a change; dropping them for the fill to fetch again"
        );
        inner.chunks.clear();
        inner.pending.clear();
        self.step(&mut inner, Event::Lost);
        self.inner.clear_poison();
        inner
    }

    /// Tell `inner`'s policy of the seek holds taken or dropped since it last
    /// heard.
    fn sync_holds(&self, inner: &mut SparseInner) {
        let holds = self.seek_holds.load(Ordering::SeqCst);
        while inner.seen_holds != holds {
            let event = if inner.seen_holds < holds {
                inner.seen_holds += 1;
                Event::Seek
            } else {
                inner.seen_holds -= 1;
                Event::SeekDone
            };
            self.apply(inner, event);
        }
    }

    /// Give `event` to `inner`'s policy, after the seek holds it has not heard
    /// of, and tell whoever its actions concern.
    fn step(&self, inner: &mut SparseInner, event: Event<&Bytes>) {
        self.sync_holds(inner);
        self.apply(inner, event);
    }

    fn apply(&self, inner: &mut SparseInner, event: Event<&Bytes>) {
        let effects = inner.step(event);
        if effects.held_changed {
            self.tell_held(inner);
        }
        if effects.readers_woken {
            self.data_available.notify_all();
        }
        if effects.fetches {
            self.wake_fill();
        }
    }

    /// This buffer's process-unique id, used to correlate fetch/first-sample
    /// logs for one track and to designate the foreground track in the
    /// playback fetch arbiter.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// Hear the byte ranges the buffer holds now and each time they change.
    pub fn subscribe_held(&self) -> HeldRangesWatch {
        HeldRangesWatch(self.held.subscribe())
    }

    /// The byte ranges `inner` holds: its runs of chunks.
    fn held_ranges(&self, inner: &SparseInner) -> Vec<Range<u64>> {
        inner.policy.held_runs().into_iter().map(|run| byte_range(run, self.total_size)).collect()
    }

    /// Tell the byte ranges `inner` holds, which just changed.
    fn tell_held(&self, inner: &SparseInner) {
        self.held.send_replace(self.held_ranges(inner));
    }

    /// Total bytes landed into this buffer so far. Read by the decoder to
    /// report how much was fetched from the source before the first audio
    /// sample.
    pub fn bytes_fetched(&self) -> u64 {
        self.bytes_fetched.load(Ordering::Relaxed)
    }

    /// Test-only: the byte offsets `read()` served, in call order.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn read_log(&self) -> Vec<u64> {
        self.read_log.lock().unwrap().clone()
    }

    /// Test-only: return once `count` `read()` calls are parked waiting for
    /// bytes; a read parks in the step that releases the lock it published
    /// its position under. Panics if the hang guard passes first.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn wait_until_parked(&self, count: usize) {
        let (inner, result) = self
            .read_parked
            .wait_timeout_while(self.state(), HANG_GUARD, |inner| inner.parked_reads < count)
            .unwrap_or_else(|poisoned| {
                let (inner, result) = poisoned.into_inner();
                (self.recovered(inner), result)
            });
        assert!(!result.timed_out(), "{count} reads never parked; {} did", inner.parked_reads);
    }

    /// Test-only: wait until the fill has found nothing to fetch, having been
    /// told of every wake sent before this call.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub async fn wait_until_fill_settled(&self) {
        let wakes = self.fill_wakes.load(Ordering::SeqCst);
        self.fill_settled
            .subscribe()
            .wait_for(|settled| settled.is_some_and(|settled| settled >= wakes))
            .await
            .expect("the buffer holds its own sender");
    }

    /// Create a reader with an independent read position over this buffer.
    pub fn new_reader(self: &Arc<Self>) -> BufferReader {
        self.make_reader(None)
    }

    /// Create a reader with an external cancel token.
    pub fn new_reader_with_cancel(
        self: &Arc<Self>,
        cancel_token: Arc<std::sync::atomic::AtomicBool>,
    ) -> BufferReader {
        self.make_reader(Some(cancel_token))
    }

    /// Mint a reader id and build the `BufferReader`. The reader tells the
    /// policy where it is on its first `read()`/`seek()`, not here -- a reader
    /// that hasn't positioned itself yet neither pulls a fetch toward byte 0 nor
    /// keeps the chunks around it.
    fn make_reader(
        self: &Arc<Self>,
        cancel_token: Option<Arc<std::sync::atomic::AtomicBool>>,
    ) -> BufferReader {
        let id = self.next_reader_id.fetch_add(1, Ordering::Relaxed);
        BufferReader {
            buffer: self.clone(),
            id,
            read_pos: 0,
            cancel_token,
            wait: bae_util::stall::Stall::default(),
        }
    }

    /// Land `bytes`, which a fetch of `chunks` delivered, as the policy
    /// directs: it keeps the chunks a reader or a pin wants and drops the rest.
    fn land(&self, chunks: Range<u64>, bytes: Bytes) {
        self.bytes_fetched.fetch_add(bytes.len() as u64, Ordering::Relaxed);
        let mut inner = self.state();
        self.step(&mut inner, Event::FetchLanded { run: chunks, data: &bytes });
    }

    /// Store `bytes` at `offset` as a fetch would land them, for a test's
    /// fixture. `offset` is on a chunk boundary, and `bytes` end on one or at
    /// the file's end.
    #[cfg(any(test, feature = "test-utils", feature = "test-instrumentation"))]
    pub fn append_at(&self, offset: u64, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let end = offset.checked_add(bytes.len() as u64).expect("the fixture fits the file");
        assert!(
            end <= self.total_size
                && offset.is_multiple_of(CHUNK_SIZE)
                && (end.is_multiple_of(CHUNK_SIZE) || end == self.total_size),
            "a fixture lands whole chunks: {offset}..{end} of {} bytes",
            self.total_size
        );
        self.land(covering_chunks(offset..end), Bytes::copy_from_slice(bytes));
    }

    /// Work to fetches of `window` bytes from now on. The owner of a fill whose
    /// window is not [`FILL_WINDOW_SIZE`] sets it before anything hints or reads,
    /// so the first fetch is no larger than the window.
    pub fn set_window(&self, window: u64) {
        let mut inner = self.state();
        self.step(&mut inner, Event::Window { window });
    }

    /// Tell the buffer a seek is replacing the decoder of its reader, before
    /// the old reader closes. The chunks that reader kept stay held until the
    /// returned hold drops, which the seek does once the new decoder is ready to
    /// play, so the seek reuses what the buffer holds.
    pub fn keep_for_seek(&self) -> SeekHold {
        self.seek_holds.fetch_add(1, Ordering::SeqCst);
        let mut inner = self.state();
        self.sync_holds(&mut inner);
        SeekHold { holds: self.seek_holds.clone(), fill_wake: self.fill_wake.clone() }
    }

    /// Ask for the bytes `start..start + len`, which a reader will jump to soon,
    /// to be fetched ahead of it and kept until a reader gets there. The fill
    /// fetches them at once, in parallel with the demand for the header the
    /// decoder reads first.
    pub fn hint_window(&self, start: u64, len: u64) {
        let chunks = covering_chunks(start..start.saturating_add(len));
        let mut inner = self.state();
        self.step(&mut inner, Event::Hint { chunks });
    }

    /// Fetch the file's last `len` bytes and keep them while the buffer lives:
    /// a demuxer that reads the file's end when it opens (APE's index) finds
    /// them here.
    pub fn pin_end(&self, len: u64) {
        let chunks = covering_chunks(self.total_size.saturating_sub(len)..self.total_size);
        let mut inner = self.state();
        self.step(&mut inner, Event::PinEnd { chunks });
    }

    /// The runs of fetches the policy asked for, taken for the fill to start.
    fn take_fetches(&self) -> Vec<FetchRun> {
        let mut inner = self.state();
        self.sync_holds(&mut inner);
        std::mem::take(&mut inner.pending)
    }

    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn is_buffered(&self, pos: u64) -> bool {
        pos < self.total_size && self.state().chunks.contains_key(&chunk_of(pos))
    }

    /// The file's total size in bytes.
    pub fn get_total_size(&self) -> u64 {
        self.total_size
    }

    /// Wake the async fill loop to re-evaluate: start a fetch the policy asked
    /// for, observe a cancel, or notice (via a failed upgrade) that the buffer
    /// is gone. `notify_one` stores a permit when the fill isn't currently
    /// parked, so a wake during the fill's check isn't lost.
    pub fn wake_fill(&self) {
        #[cfg(any(test, feature = "test-instrumentation"))]
        self.fill_wakes.fetch_add(1, Ordering::SeqCst);
        self.fill_wake.notify_one();
    }

    /// Fetch what the policy asks for until the buffer stops or its last real
    /// user is dropped, one window (see `set_window`) at a time at most. The policy keeps one
    /// window behind each reader and eight ahead of it, and never drops the
    /// file's first window or the AVIO buffer past it. The fill starts every
    /// fetch the policy asks for, the readers' next window and the hinted ones
    /// together, and reports each landing. The wake signal remains private: this
    /// owner clones it for the loop, then releases its own strong reference
    /// before every await.
    ///
    /// A failed fetch of a reader's bytes (or a short one, as
    /// `E::from(ShortRead)`) fails the buffer with that error, which unblocks every
    /// reader with it, and returns it for the owner to report. A failure on a
    /// buffer already stopped or dropped belongs to a track that has left, so it
    /// returns `Ok` and nothing reports it. A failed hinted fetch is forgotten:
    /// the reader's own fetch asks for those bytes again.
    pub async fn fill_on_demand<F, Fut, E>(self: Arc<Self>, fetch: F) -> Result<(), Arc<E>>
    where
        F: Fn(u64, u64) -> Fut,
        Fut: std::future::Future<Output = Result<Vec<u8>, E>>,
        E: std::error::Error + From<ShortRead> + Send + Sync + 'static,
    {
        let wake = self.fill_wake.clone();
        let weak_buffer = Arc::downgrade(&self);
        let total = self.get_total_size();
        drop(self);

        let mut running = FuturesUnordered::new();
        loop {
            let Some(buffer) = weak_buffer.upgrade() else {
                debug!("fill_on_demand: buffer dropped, stopping");
                return Ok(());
            };
            if buffer.is_stopped() {
                debug!("fill_on_demand: buffer stopped, stopping");
                return Ok(());
            }

            #[cfg(any(test, feature = "test-instrumentation"))]
            let wakes_seen = buffer.fill_wakes.load(Ordering::SeqCst);
            let started = buffer.take_fetches();
            #[cfg(any(test, feature = "test-instrumentation"))]
            if started.is_empty() && running.is_empty() {
                buffer.fill_settled.send_replace(Some(wakes_seen));
            }
            drop(buffer);

            for run in started {
                let range = byte_range(run.chunks.clone(), total);
                let offset = range.start;
                let len = range.end - offset;
                let fetching = fetch(offset, len);
                running.push(async move { (run, offset, len, fetching.await) });
            }

            let landed = tokio::select! {
                () = wake.notified() => continue,
                Some(landed) = running.next(), if !running.is_empty() => landed,
            };
            let (run, offset, len, fetched) = landed;
            let fetched = match fetched {
                Ok(data) if data.len() == len as usize => Ok(data),
                Ok(data) => {
                    Err(E::from(ShortRead { offset, requested: len, received: data.len() as u64 }))
                }
                Err(error) => Err(error),
            };
            let data = match fetched {
                Ok(data) => data,
                Err(error) => {
                    if run.kind == FetchKind::Hint {
                        if let Some(buffer) = weak_buffer.upgrade() {
                            let mut inner = buffer.state();
                            if inner.stop.is_none() {
                                warn!(buffer = buffer.id, offset, len, %error, "a hinted audio fetch failed");
                                buffer.step(&mut inner, Event::FetchFailed { run: run.chunks });
                            }
                        }
                        continue;
                    }
                    let error = Arc::new(error);
                    return match weak_buffer.upgrade() {
                        Some(buffer) if buffer.fail(SourceReadError::new(error.clone())) => {
                            Err(error)
                        }
                        _ => {
                            debug!("fill_on_demand: read failed on a stopped or dropped buffer: {error}");
                            Ok(())
                        }
                    };
                }
            };

            let Some(buffer) = weak_buffer.upgrade() else {
                debug!(
                    "fill_on_demand: buffer dropped during fetch, discarding {len} bytes at {offset}"
                );
                return Ok(());
            };
            buffer.land(run.chunks, Bytes::from(data));
        }
    }

    /// Full cancel, for stopping playback entirely: `read()` returns
    /// [`BufferStop::Cancelled`], `is_cancelled()` returns `true`, and the fill
    /// sees the stop at its next loop top (woken if parked) and exits, closing
    /// its source. A buffer that already failed stays failed.
    pub fn cancel(&self) {
        self.stop_with(BufferStop::Cancelled);
    }

    /// Stop the buffer because its source could not be read: every reader,
    /// blocked or next to read, gets [`BufferStop::Failed`] with `error`.
    /// Returns `false` when the buffer had already stopped -- teardown ran
    /// first, so the failure belongs to a track that has left the pipeline and
    /// there is nothing to report.
    pub fn fail(&self, error: SourceReadError) -> bool {
        self.stop_with(BufferStop::Failed(error))
    }

    /// Stop readers and the fill alike: readers wake to the stop, and a fill
    /// parked with nothing to fetch wakes to see it and exit, closing its
    /// source, rather than holding it until the buffer is dropped.
    fn stop_with(&self, stop: BufferStop) -> bool {
        let mut inner = self.state();
        if inner.stop.is_some() {
            return false;
        }
        inner.stop = Some(stop);
        self.data_available.notify_all();
        drop(inner);
        self.wake_fill();
        true
    }

    /// Wake every reader blocked in `read()`, so one whose per-decoder cancel
    /// token was just set observes it on its next loop iteration.
    pub fn wake_readers(&self) {
        self.data_available.notify_all();
    }

    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn is_cancelled(&self) -> bool {
        let inner = self.state();
        matches!(inner.stop, Some(BufferStop::Cancelled))
    }

    fn is_stopped(&self) -> bool {
        self.state().stop.is_some()
    }

    /// The source-read error this buffer failed with, if it did.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn failure(&self) -> Option<SourceReadError> {
        match &self.state().stop {
            Some(BufferStop::Failed(error)) => Some(error.clone()),
            Some(BufferStop::Cancelled) | None => None,
        }
    }

    /// The bytes held, in whole chunks' worth.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn total_buffered(&self) -> u64 {
        let inner = self.state();
        inner.chunks.values().map(|chunk| chunk.len() as u64).sum()
    }

    /// The buffered ranges as `(start, end)` pairs.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn get_ranges(&self) -> Vec<(u64, u64)> {
        let inner = self.state();
        self.held_ranges(&inner).into_iter().map(|range| (range.start, range.end)).collect()
    }

    /// Number of live readers the policy knows.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn reader_count(&self) -> usize {
        self.state().policy.reader_count()
    }

    /// Test-only: where the bytes of held chunk `chunk` are in memory.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn chunk_address(&self, chunk: u64) -> Option<*const u8> {
        self.state().chunks.get(&chunk).map(|chunk| chunk.as_ptr())
    }

    /// Test-only: make every later `read()` of this buffer panic, before it
    /// takes the buffer's state.
    #[cfg(any(test, feature = "test-instrumentation"))]
    pub fn panic_reads(&self) {
        self.reads_panic.store(true, Ordering::Relaxed);
    }
}

impl Drop for SparseStreamingBuffer {
    fn drop(&mut self) {
        // The buffer is dropped when its last real user (the decoder's readers
        // and the service's shared-buffer cache) is gone. The fill loop holds
        // only a `Weak`, so it doesn't keep the buffer alive -- but it may be
        // parked on the fill-wake signal. Wake it so it upgrades the `Weak`,
        // finds it gone, and exits instead of leaking a parked task.
        self.wake_fill();
    }
}

/// A seek under way on a buffer: the chunks of a reader that closes meanwhile
/// stay held until this drops.
pub struct SeekHold {
    holds: Arc<AtomicU32>,
    fill_wake: Arc<Notify>,
}

impl Drop for SeekHold {
    fn drop(&mut self) {
        self.holds.fetch_sub(1, Ordering::SeqCst);
        // The fill tells the policy, as it does of every wake.
        self.fill_wake.notify_one();
    }
}

/// Shared buffer wrapped in Arc.
pub type SharedSparseBuffer = Arc<SparseStreamingBuffer>;

/// The byte ranges one [`SparseStreamingBuffer`] holds, sorted and none
/// touching, as they change; closed once the buffer is gone.
#[derive(Clone)]
pub struct HeldRangesWatch(tokio::sync::watch::Receiver<Vec<Range<u64>>>);

impl HeldRangesWatch {
    /// The ranges held now; the value seen from here on.
    pub fn held(&mut self) -> Vec<Range<u64>> {
        self.0.borrow_and_update().clone()
    }

    /// Wait until the ranges differ from the ones last seen; an error once
    /// the buffer is gone.
    pub async fn changed(&mut self) -> Result<(), tokio::sync::watch::error::RecvError> {
        self.0.changed().await
    }

    /// Whether the ranges changed since they were last seen; an error once
    /// the buffer is gone.
    #[cfg(test)]
    pub(crate) fn has_changed(&self) -> Result<bool, tokio::sync::watch::error::RecvError> {
        self.0.has_changed()
    }
}

/// Create a new shared buffer over a file of `total_size` bytes.
pub fn create_sparse_buffer(total_size: u64) -> SharedSparseBuffer {
    Arc::new(SparseStreamingBuffer::new(total_size))
}

/// Independent read cursor over a `SparseStreamingBuffer`. Each decoder gets its
/// own; readers share the data but have their own positions and cancel tokens, so
/// they read the same buffer concurrently without conflict.
pub struct BufferReader {
    buffer: SharedSparseBuffer,
    /// This reader's id in the buffer's policy. Closed on drop.
    id: ReaderId,
    read_pos: u64,
    /// Checked during `read()`, so the playback service can cancel one decoder's
    /// reader without touching the others on this buffer.
    cancel_token: Option<Arc<std::sync::atomic::AtomicBool>>,
    /// This reader waiting for bytes no chunk holds yet, as it logs it.
    wait: bae_util::stall::Stall,
}

impl BufferReader {
    /// Tell the policy where this reader is. It costs nothing until the reader
    /// crosses into another chunk.
    fn publish_position(&self, inner: &mut SparseInner) {
        let event = Event::Moved { reader: self.id, at: chunk_of(self.read_pos) };
        self.buffer.step(inner, event);
    }

    /// Move the cursor to `pos`, which need not be buffered — the next `read()`
    /// blocks until the fill delivers it. `false` once the buffer has stopped
    /// (the next `read()` says why).
    pub fn seek(&mut self, pos: u64) -> bool {
        let mut inner = self.buffer.state();
        if inner.stop.is_some() {
            return false;
        }
        self.read_pos = pos;
        // The policy asks for the target's window, and for dropping what the
        // jump left far behind. No `data_available` wake: a seek adds no data,
        // so a reader blocked waiting for bytes gains nothing from it (and the
        // seeking reader itself can't be blocked in `read()`).
        self.publish_position(&mut inner);
        true
    }

    /// Read from the current position, blocking until bytes are there. `Ok(0)`
    /// at EOF; `Err` once the buffer has stopped (or this reader's own cancel
    /// token is set), saying why.
    pub fn read(&mut self, buf: &mut [u8]) -> Result<usize, BufferStop> {
        #[cfg(any(test, feature = "test-instrumentation"))]
        if self.buffer.reads_panic.load(Ordering::Relaxed) {
            panic!("a read of buffer {} panicked", self.buffer.id());
        }
        let mut inner = self.buffer.state();

        loop {
            let token_cancelled = self
                .cancel_token
                .as_ref()
                .is_some_and(|t| t.load(std::sync::atomic::Ordering::Relaxed));
            let stop = match &inner.stop {
                Some(stop) => Some(stop.clone()),
                None if token_cancelled => Some(BufferStop::Cancelled),
                None => None,
            };
            if let Some(stop) = stop {
                if let Some(waited) = self.wait.ended(Instant::now()) {
                    debug!(
                        buffer = self.buffer.id(),
                        reader = self.id,
                        pos = self.read_pos,
                        waited_ms = waited.as_millis(),
                        ?stop,
                        token_cancelled,
                        "buffer reader stopped while waiting for bytes"
                    );
                }
                return Err(stop);
            }

            // Tell the policy where this reader needs bytes, so it fetches
            // this position's window.
            self.publish_position(&mut inner);

            let read_pos = self.read_pos;
            let copied = self.copy_from_chunks(&inner, buf);
            if copied > 0 {
                if let Some(waited) = self.wait.ended(Instant::now()) {
                    debug!(
                        buffer = self.buffer.id(),
                        reader = self.id,
                        pos = read_pos,
                        waited_ms = waited.as_millis(),
                        read_bytes = copied,
                        bytes_fetched = self.buffer.bytes_fetched(),
                        "buffer reader resumed with bytes"
                    );
                }
                #[cfg(any(test, feature = "test-instrumentation"))]
                self.buffer.read_log.lock().unwrap().push(read_pos);
                self.read_pos += copied as u64;
                self.buffer.step(
                    &mut inner,
                    Event::Read {
                        reader: self.id,
                        chunks: covering_chunks(read_pos..self.read_pos),
                        at: chunk_of(self.read_pos),
                    },
                );
                return Ok(copied);
            }

            // End of file: the cursor reached the known total size. The size is
            // required at construction, so reaching it is the only EOF; a cursor
            // at a chunk not yet fetched below total waits for the fill to
            // deliver it.
            if read_pos >= self.buffer.total_size {
                return Ok(0);
            }

            // Nothing buffered here yet: the policy knows where this reader is
            // stuck and has asked for the chunk; wait for it.
            if let Some(waited) = self.wait.waiting(Instant::now()) {
                debug!(
                    buffer = self.buffer.id(),
                    reader = self.id,
                    pos = read_pos,
                    waited_ms = waited.as_millis(),
                    held_chunks = inner.policy.held_count(),
                    bytes_fetched = self.buffer.bytes_fetched(),
                    total_size = self.buffer.total_size,
                    "buffer reader waiting for bytes"
                );
            }
            #[cfg(any(test, feature = "test-instrumentation"))]
            {
                inner.parked_reads += 1;
                self.buffer.read_parked.notify_all();
            }
            #[cfg(not(any(test, feature = "test-instrumentation")))]
            {
                inner = self
                    .buffer
                    .data_available
                    .wait(inner)
                    .unwrap_or_else(|poisoned| self.buffer.recovered(poisoned.into_inner()));
            }
            // A test's read that waits for a chunk nobody brings fails with the
            // state it waits in, instead of hanging.
            #[cfg(any(test, feature = "test-instrumentation"))]
            {
                let (woken, result) =
                    self.buffer.data_available.wait_timeout(inner, HANG_GUARD).unwrap_or_else(
                        |poisoned| {
                            let (inner, result) = poisoned.into_inner();
                            (self.buffer.recovered(inner), result)
                        },
                    );
                inner = woken;
                inner.parked_reads -= 1;
                assert!(
                    !result.timed_out(),
                    "a read at {read_pos} waited {HANG_GUARD:?} for a chunk no fetch brought: {:?}, pending {:?}",
                    inner.policy,
                    inner.pending
                );
            }
        }
    }

    /// Copy the held bytes from the cursor into `buf`, across consecutive held
    /// chunks, and return how many. The cursor stays where it is.
    fn copy_from_chunks(&self, inner: &SparseInner, buf: &mut [u8]) -> usize {
        let mut copied = 0;
        let mut pos = self.read_pos;
        while copied < buf.len() && pos < self.buffer.total_size {
            let Some(chunk) = inner.chunks.get(&chunk_of(pos)) else { break };
            let offset = (pos % CHUNK_SIZE) as usize;
            let count = (buf.len() - copied).min(chunk.len() - offset);
            buf[copied..copied + count].copy_from_slice(&chunk[offset..offset + count]);
            copied += count;
            pos += count as u64;
        }
        copied
    }

    pub fn get_read_pos(&self) -> u64 {
        self.read_pos
    }

    pub fn get_total_size(&self) -> u64 {
        self.buffer.get_total_size()
    }

    /// Set how far ahead of itself the buffer keeps this reader supplied -- the
    /// byte offset of the end of the track it's playing. The decoder calls this
    /// once it knows the track's byte extent, so the buffer reads ahead through
    /// the rest of the current track (up to the high mark) rather than one
    /// window.
    pub fn set_readahead_ceiling(&self, ceiling: u64) {
        let mut inner = self.buffer.state();
        let event = Event::Ceiling {
            reader: self.id,
            at: chunk_of(self.read_pos),
            end: ceiling.div_ceil(CHUNK_SIZE),
        };
        self.buffer.step(&mut inner, event);
    }
}

impl Drop for BufferReader {
    fn drop(&mut self) {
        // Close this reader so the policy stops fetching for it, and drops what
        // only it kept: the keep set shrinks once this reader is gone (e.g. a
        // finished track's decoder handing off to the gapless-preload reader
        // ahead of it). No `data_available` wake: a dropped reader adds no data,
        // so other readers blocked waiting for bytes gain nothing from it.
        let mut inner = self.buffer.state();
        self.buffer.step(&mut inner, Event::Closed { reader: self.id });
    }
}

#[cfg(test)]
#[path = "sparse_buffer_tests.rs"]
mod tests;
