use super::*;
use bae_audio::sparse_buffer::create_sparse_buffer;
use bae_audio::sparse_buffer::BufferStop;
use bae_diagnostics::RecordingBugReporter;
use bae_util::test_channels::HANG_GUARD;
use std::sync::Mutex;
use tokio::sync::mpsc as tokio_mpsc;
use tokio::time::timeout;

/// Ordered record of `read_range(start, end)` calls, shared with a test.
type ReadLog = Arc<Mutex<Vec<(u64, u64)>>>;

/// Per-offset gate: a range read parks until its `start` is released. Used
/// to prove a seek's window is fetched and unblocks the reader while other
/// windows are still held — every read blocks by default; the test releases
/// only the offsets it wants served.
struct ReadGate {
    released: Mutex<std::collections::HashSet<u64>>,
    /// The offsets some read is waiting on.
    waiting: Mutex<std::collections::HashSet<u64>>,
    notify: tokio::sync::Notify,
}

impl ReadGate {
    fn new() -> Self {
        Self {
            released: Mutex::new(std::collections::HashSet::new()),
            waiting: Mutex::new(std::collections::HashSet::new()),
            notify: tokio::sync::Notify::new(),
        }
    }

    /// Wait until a read is waiting on `start`.
    async fn entered(&self, start: u64) {
        loop {
            let notified = self.notify.notified();
            if self.waiting.lock().unwrap().contains(&start) {
                return;
            }
            notified.await;
        }
    }

    async fn wait_for(&self, start: u64) {
        self.waiting.lock().unwrap().insert(start);
        self.notify.notify_waiters();
        loop {
            // Arm the notification before checking so a release between the
            // check and the await isn't lost.
            let notified = self.notify.notified();
            if self.released.lock().unwrap().contains(&start) {
                return;
            }
            notified.await;
        }
    }

    fn release(&self, start: u64) {
        self.released.lock().unwrap().insert(start);
        self.notify.notify_waiters();
    }
}

/// Drain a sparse buffer to the end, returning everything read.
fn drain(buffer: &SharedSparseBuffer) -> Vec<u8> {
    let mut reader = buffer.new_reader();
    let mut out = Vec::new();
    let mut chunk = vec![0u8; 1024];
    loop {
        match reader.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => out.extend_from_slice(&chunk[..n]),
        }
    }
    out
}

pub(super) async fn drain_async(buffer: SharedSparseBuffer) -> Vec<u8> {
    bae_util::test_spawn::on_blocking_pool(move || drain(&buffer)).await
}

/// A fill-error handler that forwards the error into a channel, plus the
/// receiving end, so a test can assert on the reported failure.
pub(super) fn capturing_error_handler(
) -> (FillErrorHandler, tokio_mpsc::UnboundedReceiver<Arc<TrackReadError>>) {
    let (tx, rx) = tokio_mpsc::unbounded_channel();
    (
        Box::new(move |error| {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "a test that stopped listening for the failure needs no report"
            )]
            let _ = tx.send(error);
        }),
        rx,
    )
}

pub(super) async fn next_fill_error(
    error_rx: &mut tokio_mpsc::UnboundedReceiver<Arc<TrackReadError>>,
    context: &str,
) -> String {
    error_rx.recv().await.expect(context).to_string()
}

pub(super) const WINDOW: u64 = FILL_WINDOW_SIZE;

/// The OS error kind a failed buffer carries, when it failed on an I/O error.
pub(super) fn failure_kind(buffer: &SharedSparseBuffer) -> Option<std::io::ErrorKind> {
    let error = buffer.failure()?;
    std::error::Error::source(&error)
        .and_then(|source| source.downcast_ref::<std::io::Error>())
        .map(std::io::Error::kind)
}

/// A preload reader's fetch waits while the playing track has a fetch in
/// flight, and proceeds once the playing track goes idle. This is the gate
/// that keeps preloading the next track from taking bandwidth from the track
/// the user just started. Sabotage — make `await_foreground_idle` return
/// immediately — and the waiter finishes while the playing track is still
/// fetching, failing the `!is_finished` assertion.
#[tokio::test]
async fn preload_fetch_yields_while_the_playing_track_is_fetching() {
    let arbiter = FetchArbiter::new();
    let playing = 1u64;
    let preload = 2u64;

    arbiter.set_foreground(vec![playing], "track-playing");
    assert!(arbiter.is_foreground(playing));
    assert!(!arbiter.is_foreground(preload));

    // The playing track has a fetch in flight.
    let fetching = arbiter.begin_foreground_fetch();

    // A preload waiting for the foreground to idle must not proceed yet.
    let waiting = arbiter.clone();
    let waiter = bae_util::test_spawn::task(async move { waiting.await_foreground_idle().await });
    tokio::task::yield_now().await;
    assert!(!waiter.is_finished(), "a preload must wait while the playing track is fetching");

    // Once the playing track's fetch finishes, the preload proceeds.
    drop(fetching);
    timeout(HANG_GUARD, waiter)
        .await
        .expect("a preload must unblock once the playing track goes idle")
        .expect("waiter task");
}

/// A fill whose buffer is cancelled drops the fetch it has in flight. Dropped,
/// the playing track's fetch no longer counts, so the next preload's fetch runs:
/// counted for good, it would hold every later preload's bytes back, and the
/// track that preload became would play nothing.
#[tokio::test]
async fn a_cancelled_playing_fill_leaves_no_preload_waiting_on_it() {
    let arbiter = FetchArbiter::new();
    let playing = create_sparse_buffer(WINDOW);
    arbiter.set_foreground(vec![playing.id()], "track-playing");

    // The playing track's fetch is in flight and never returns.
    let (entered_tx, mut entered) = tokio_mpsc::unbounded_channel();
    let gate = arbiter.clone();
    let fill = bae_util::test_spawn::task(playing.clone().fill_on_demand(move |_, _| {
        let gate = gate.clone();
        let entered = entered_tx.clone();
        async move {
            gate.run_gated(true, async move {
                entered.send(()).expect("the test waits for the fetch");
                std::future::pending::<Result<Vec<u8>, TrackReadError>>().await
            })
            .await
        }
    }));
    assert!(playing.new_reader().seek(0));
    entered.recv().await.expect("the playing track fetches");
    playing.cancel();
    fill.await.expect("fill task").expect("a cancelled fill reports nothing");

    let preload = create_sparse_buffer(WINDOW);
    let gate = arbiter.clone();
    bae_util::test_spawn::task(preload.clone().fill_on_demand(move |_, len| {
        let gate = gate.clone();
        async move {
            gate.run_gated(false, async move { Ok::<_, TrackReadError>(vec![7; len as usize]) })
                .await
        }
    }));
    let bytes = timeout(HANG_GUARD, drain_async(preload.clone()))
        .await
        .expect("the preload's fetch must run once the cancelled fetch is gone");
    assert_eq!(bytes.len() as u64, WINDOW);
}

/// Spawn the production `fill_on_demand` loop over an in-memory
/// `contents`, filling `buffer`. The fetch serves `contents[start..end]` directly —
/// source offsets map identity into the buffer — so the seek-ordering and
/// eviction assertions read against plaintext offsets. Records every
/// `(start, end)` fetch into the returned log and, when `gate` is `Some`,
/// blocks each fetch until its `start` is released. This drives the same fill
/// loop the readers use, isolated from the encrypt/cloud fetch source so the
/// loop's demand and eviction behavior is what's under test.
fn start_recording_fill(
    contents: Vec<u8>,
    gate: Option<Arc<ReadGate>>,
    buffer: &SharedSparseBuffer,
) -> ReadLog {
    start_recording_fill_with_window(FILL_WINDOW_SIZE, contents, gate, buffer)
}

/// [`start_recording_fill`] with fetches of `window` bytes at a time.
fn start_recording_fill_with_window(
    window: u64,
    contents: Vec<u8>,
    gate: Option<Arc<ReadGate>>,
    buffer: &SharedSparseBuffer,
) -> ReadLog {
    let read_log: ReadLog = Arc::new(Mutex::new(Vec::new()));
    let contents = Arc::new(contents);
    let fill_buffer = buffer.clone();
    fill_buffer.set_window(window);
    let log = read_log.clone();
    bae_util::test_spawn::task(async move {
        // Normal teardown (the buffer cancelled or its weak ref dropped)
        // returns `Ok(())`; only a real fetch failure or short read returns
        // `Err`. So `expect` here fails the test on a genuine fill error
        // without firing on clean teardown.
        fill_buffer
            .fill_on_demand(move |start, len| {
                let contents = contents.clone();
                let log = log.clone();
                let gate = gate.clone();
                async move {
                    let end = start + len;
                    log.lock().unwrap().push((start, end));
                    if let Some(gate) = &gate {
                        gate.wait_for(start).await;
                    }
                    Ok::<_, TrackReadError>(contents[start as usize..end as usize].to_vec())
                }
            })
            .await
            .expect("recording fill failed");
    });
    read_log
}

/// A seek fetches only the demanded window — never the skipped prefix. With
/// the reader parked at `6*WINDOW` before the fill runs, the fill fetches
/// that window (and its read-ahead) and never touches `[WINDOW, 6*WINDOW)`:
/// there is no backfill, so opening a late track doesn't drag the whole
/// earlier prefix down. A sequential fill would fetch `[WINDOW, 2*WINDOW)`
/// long before the target.
#[tokio::test]
async fn seek_fetches_only_the_demanded_window_not_the_skipped_prefix() {
    let source_size = 8 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    // Register the seek demand BEFORE the fill loop starts so the first fetch
    // is demand-driven (this is the seek case: the reader already exists).
    let mut reader = buffer.new_reader();
    assert!(reader.seek(6 * WINDOW));

    let read_log = start_recording_fill(contents, None, &buffer);

    // Read one byte at the seek target from the real blocking unit.
    let one = bae_util::test_spawn::on_blocking_pool(move || {
        let mut b = [0u8; 1];
        let n = reader.read(&mut b).ok();
        // Hold the reader until after the read so its demand stays registered.
        drop(reader);
        n
    })
    .await;
    assert_eq!(one, Some(1), "the seek target byte must be served");

    // Stop the fill, then snapshot the fetch order.
    buffer.cancel();
    let log = read_log.lock().unwrap().clone();

    assert!(
        log.iter().any(|&(start, _)| start >= 6 * WINDOW),
        "a window at or past the seek target must have been fetched; log: {log:?}"
    );
    assert!(
        !log.iter().any(|&(start, _)| (WINDOW..6 * WINDOW).contains(&start)),
        "no window in the skipped prefix [{}, {}) may be fetched — there is no \
         backfill; log: {:?}",
        WINDOW,
        6 * WINDOW,
        log,
    );
}

/// A reader demanding at or past its read-ahead ceiling must still be
/// served. The ceiling bounds read-ahead within the reader's segment, but
/// raw-FLAC frame parsing needs lookahead past a segment's end (CUE
/// boundaries aren't frame-aligned), so a segment's decoder legitimately
/// blocks reading at its ceiling. A fill that treats the ceiling as a hard
/// stop starves that read forever — the gapless-preload deadlock on
/// single-file CUE albums.
#[tokio::test]
async fn read_at_the_ceiling_is_served_not_starved() {
    let source_size = 4 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    // A segment reader positioned exactly at its segment's end: ceiling ==
    // pos, the shape a pregap decoder is in while reading the frame that
    // straddles the boundary.
    let mut reader = buffer.new_reader();
    reader.set_readahead_ceiling(WINDOW);
    assert!(reader.seek(WINDOW));

    let _read_log = start_recording_fill(contents, None, &buffer);

    let read_result = timeout(
        HANG_GUARD,
        bae_util::test_spawn::on_blocking_pool(move || {
            let mut b = [0u8; 1];
            let n = reader.read(&mut b).ok();
            drop(reader);
            n
        }),
    )
    .await;
    // Unblock the parked reader before asserting, so a starved (failing)
    // run doesn't wedge the runtime's blocking pool on shutdown.
    buffer.cancel();
    let one = read_result.expect("a read at the ceiling must be served, not starved");
    assert_eq!(one, Some(1));
}

/// A hinted start window is fetched once, ahead of the reader: the reader that
/// then jumps to the track's start byte finds it buffered and the fill does
/// not fetch it again. A cold buffer fetches that window when the reader asks.
/// This is the point of fetching the start byte in parallel with the header
/// probe -- the decoder's jump lands on buffered bytes instead of a second
/// round-trip.
#[tokio::test]
async fn a_hinted_start_window_is_fetched_before_the_reader_jumps_to_it() {
    let source_size = 8 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();
    let start_byte = 3 * WINDOW; // a deep track's landing

    // Read one byte at `start_byte` and return the fill's fetch log.
    async fn seek_and_log(
        buffer: SharedSparseBuffer,
        contents: Vec<u8>,
        start_byte: u64,
        hinted: bool,
    ) -> Vec<(u64, u64)> {
        let read_log = start_recording_fill(contents, None, &buffer);
        if hinted {
            buffer.hint_window(start_byte, WINDOW);
            // The hint has landed once the fill finds nothing left to fetch.
            buffer.wait_until_fill_settled().await;
        }
        let mut reader = buffer.new_reader();
        assert!(reader.seek(start_byte));
        let served = bae_util::test_spawn::on_blocking_pool(move || {
            let mut b = [0u8; 1];
            let n = reader.read(&mut b).ok();
            drop(reader);
            n
        })
        .await;
        assert_eq!(served, Some(1), "the seek target byte must be served");
        buffer.wait_until_fill_settled().await;
        buffer.cancel();
        let log = read_log.lock().unwrap().clone();
        log
    }

    let hinted =
        seek_and_log(create_sparse_buffer(source_size), contents.clone(), start_byte, true).await;
    assert_eq!(
        hinted.iter().filter(|&&(start, _)| start == start_byte).count(),
        1,
        "hinted: the start window is fetched once, by the hint; log: {hinted:?}"
    );

    let cold = seek_and_log(create_sparse_buffer(source_size), contents, start_byte, false).await;
    assert_eq!(
        cold.iter().filter(|&&(start, _)| start == start_byte).count(),
        1,
        "cold: the fill fetches the start window when the reader asks; log: {cold:?}"
    );
}

/// Playing a file front-to-back recovers every byte, yet the buffer holds
/// only the file's head (its first window and one AVIO buffer past it) and a
/// window around the playhead: the fill evicts what the reader has passed,
/// past the head, instead of accumulating the whole file in RAM. Sabotage
/// check — drop the eviction and the buffer grows to the full `source_size`,
/// failing the bound and the evicted middle.
#[tokio::test]
async fn forward_play_keeps_the_head_and_evicts_behind_the_playhead() {
    let source_size = 16 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    let _read_log = start_recording_fill(contents.clone(), None, &buffer);

    let out = drain_async(buffer.clone()).await;
    assert_eq!(out, contents, "front-to-back play must recover the whole file");

    // No ceiling is set on this reader, so it fetches one window ahead and
    // drops what it left behind: the whole file passes through but only the
    // head and a few windows at the playhead are retained.
    // The head is the first window and the AVIO buffer past it, in whole chunks.
    let head = (WINDOW + bae_audio::AVIO_BUFFER_SIZE as u64).div_ceil(coven::CHUNK_SIZE as u64)
        * coven::CHUNK_SIZE as u64;
    let ranges = buffer.get_ranges();
    assert_eq!(ranges.first(), Some(&(0, head)), "the file's head is kept: {ranges:?}");
    assert!(
        !buffer.is_buffered(head) && !buffer.is_buffered(8 * WINDOW),
        "the windows the reader passed, past the head, are evicted: {ranges:?}"
    );
    let bound = head + 3 * FILL_WINDOW_SIZE;
    let buffered = buffer.total_buffered();
    assert!(
        buffered <= bound,
        "buffer must stay windowed: held {buffered} bytes, bound {bound}, \
         whole file {source_size}"
    );
}

/// A demuxer that reads a file's head, jumps to its end and comes back (FFmpeg
/// opening an MP3 with no ID3v2 tag reads the last 128 bytes for an ID3v1 tag)
/// finds the head still buffered: the fill never evicts the file's first
/// window, so no byte of it is fetched twice. Sabotage — evict from 0 again —
/// and the read back at the head fetches it a second time.
#[tokio::test]
async fn a_jump_to_the_end_and_back_fetches_the_head_once() {
    let source_size = 8 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    let read_log = start_recording_fill(contents.clone(), None, &buffer);

    let reader_buffer = buffer.clone();
    let (tail, back) = bae_util::test_spawn::on_blocking_pool(move || {
        let mut reader = reader_buffer.new_reader();
        let mut head = [0u8; 4096];
        assert_eq!(reader.read(&mut head).ok(), Some(head.len()));
        // The jump to the end moves the eviction floor there; the fill evicts
        // behind it before it fetches the end's bytes, so by the time this read
        // returns, everything the fill would drop is gone.
        assert!(reader.seek(source_size - 128));
        let mut tail = [0u8; 128];
        let mut filled = 0;
        while filled < tail.len() {
            filled += reader.read(&mut tail[filled..]).expect("the end is read");
        }
        assert!(reader.seek(head.len() as u64));
        let mut back = [0u8; 4096];
        let n = reader.read(&mut back).expect("the head is read again");
        (tail, back[..n].to_vec())
    })
    .await;

    assert_eq!(&tail[..], &contents[(source_size - 128) as usize..]);
    assert_eq!(&back[..], &contents[4096..4096 + back.len()]);

    buffer.cancel();
    let log = read_log.lock().unwrap().clone();
    let head_fetches = log.iter().filter(|&&(start, _)| start < WINDOW).count();
    assert_eq!(
        head_fetches, 1,
        "the head is fetched once, not again after the jump to the end; fetches: {log:?}"
    );
}

/// A reader with a track ceiling set has the fill buffer ahead of it up to the
/// ceiling -- not just the one-window cushion -- and stop at the ceiling rather
/// than fetching the rest of the file. Sabotage -- ignore the ceiling and
/// fetch only the cushion -- and the reader stalls well short of the ceiling,
/// failing the wait.
#[tokio::test]
async fn a_ceiling_fetches_the_track_ahead_then_stops() {
    let source_size = 16 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    // The track ends at 6 windows -- past the one-window cushion a reader
    // with no ceiling gets, inside the 8 windows the buffer reads ahead.
    let ceiling = 6 * WINDOW;
    let buffer = create_sparse_buffer(source_size);
    let mut reader = buffer.new_reader();
    reader.set_readahead_ceiling(ceiling);
    assert!(reader.seek(0));
    let _read_log = start_recording_fill(contents, None, &buffer);

    // The reader sits at 0 (held, not draining); the fill buffers up to the
    // ceiling and settles there.
    buffer.wait_until_fill_settled().await;
    assert!(
        buffer.is_buffered(ceiling - 1),
        "the fill must buffer up to the track ceiling ({}W), not stop at the \
         one-window cushion",
        ceiling / WINDOW,
    );
    assert!(
        !buffer.is_buffered(ceiling + WINDOW),
        "the fill must stop at the ceiling, not fetch the rest of the file"
    );

    drop(reader);
    buffer.cancel();
}

/// A ceiling past the read-ahead mark does not make the buffer hold the track:
/// the fill stops 8 windows ahead of the reader, so memory does not grow with
/// the track's length. One-chunk windows keep the file small.
#[tokio::test]
async fn a_ceiling_far_ahead_is_read_to_the_high_mark_only() {
    let window = coven::CHUNK_SIZE as u64;
    let source_size = 16 * window;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    buffer.set_window(window);
    let mut reader = buffer.new_reader();
    reader.set_readahead_ceiling(source_size);
    assert!(reader.seek(0));
    let _read_log = start_recording_fill_with_window(window, contents, None, &buffer);

    buffer.wait_until_fill_settled().await;
    assert!(buffer.is_buffered(8 * window - 1), "the fill reads 8 windows ahead");
    assert!(!buffer.is_buffered(8 * window), "and no further");

    drop(reader);
    buffer.cancel();
}

/// A backward seek into an already-evicted region re-fetches just that
/// window and serves the read. The fill is still alive after the forward
/// pass, so evicted bytes are recoverable on demand — proven by the window
/// being fetched a second time and the re-read returning the correct bytes.
#[tokio::test]
async fn backward_seek_into_evicted_region_refetches_the_window() {
    let source_size = 16 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();

    let buffer = create_sparse_buffer(source_size);
    let read_log = start_recording_fill(contents.clone(), None, &buffer);

    let reader_buffer = buffer.clone();
    let (n, got) = bae_util::test_spawn::on_blocking_pool(move || {
        let mut reader = reader_buffer.new_reader();
        // Play forward well past the third window so [2*WINDOW, 3*WINDOW) is
        // evicted (it is past the head and more than a window behind the
        // playhead).
        let mut sink = vec![0u8; 10 * WINDOW as usize];
        let mut filled = 0;
        while filled < sink.len() {
            match reader.read(&mut sink[filled..]) {
                Ok(0) => panic!("unexpected EOF at {filled} reading a {}-byte file", 16 * WINDOW),
                Err(stop) => panic!("unexpected stop at {filled}: {stop:?}"),
                Ok(read) => filled += read,
            }
        }
        // Seek back into the evicted window and read it again.
        assert!(reader.seek(2 * WINDOW));
        let mut b = [0u8; 32];
        let n = reader.read(&mut b).ok();
        (n, b)
    })
    .await;

    let n = n.expect("the backward-seek read returned data, not EOF/cancel");
    let target = 2 * WINDOW;
    assert_eq!(
        &got[..n],
        &contents[target as usize..target as usize + n],
        "re-fetched bytes must match the file at the seek target"
    );

    buffer.cancel();
    let fetches_of_target = read_log
        .lock()
        .unwrap()
        .iter()
        .filter(|&&(start, end)| (start..end).contains(&target))
        .count();
    assert!(
        fetches_of_target >= 2,
        "the byte at {target} must be fetched twice (once forward, once \
         after it was evicted and sought back into); fetches: {fetches_of_target}"
    );
}

/// The production fill holds only a `Weak` while parked. Dropping the
/// buffer's last strong ref frees it, and `Drop` wakes the parked fill so
/// its task exits. Removing either release makes this test time out.
#[tokio::test]
async fn fill_follows_the_buffer_and_exits_when_it_is_dropped() {
    let source_size = 4 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();
    let buffer = create_sparse_buffer(source_size);
    let weak = Arc::downgrade(&buffer);
    let fill = bae_util::test_spawn::task(buffer.clone().fill_on_demand(move |start, len| {
        let bytes = contents[start as usize..(start + len) as usize].to_vec();
        async move { Ok::<_, TrackReadError>(bytes) }
    }));

    // Let the spawned fill run to its park. With no reader it fetches nothing
    // and holds only a weak ref, leaving the test as the buffer's sole owner.
    buffer.wait_until_fill_settled().await;
    assert_eq!(
        Arc::strong_count(&buffer),
        1,
        "start_reading's fill must hold only a Weak, not keep the buffer alive"
    );

    // Drop the last strong ref: the buffer frees and its Drop wakes the
    // parked fill, which upgrades to None and exits.
    drop(buffer);
    assert!(weak.upgrade().is_none(), "the buffer must be freed");
    timeout(HANG_GUARD, fill)
        .await
        .expect("the parked fill task must exit when the buffer is dropped, not leak")
        .expect("the fill task must not panic")
        .expect("dropping the buffer is a normal fill exit");
}

/// A reader blocked at the seek target unblocks as soon as that target's
/// window lands — it does not wait for the prefix to download. Every read is
/// gated; only the demanded window is released, yet the read returns while
/// `[WINDOW, 6*WINDOW)` are still unfetched. A purely sequential fill would
/// park on the front window (offset 0, never released) and never reach the
/// target, so the reader would hang.
#[tokio::test]
async fn blocked_reader_unblocks_on_demanded_window_not_sequential_catch_up() {
    let source_size = 8 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();
    let gate = Arc::new(ReadGate::new());

    let buffer = create_sparse_buffer(source_size);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(6 * WINDOW));
    let read_log = start_recording_fill(contents, Some(gate.clone()), &buffer);

    // Release ONLY the demanded window; everything else stays parked.
    gate.release(6 * WINDOW);

    let read_handle = bae_util::test_spawn::on_blocking_pool(move || {
        let mut b = [0u8; 1];
        let n = reader.read(&mut b).ok();
        drop(reader);
        n
    });

    let outcome = timeout(HANG_GUARD, read_handle).await;

    // Whatever happened, unblock every parked reader/fill so their threads
    // exit (a reader stuck on the condvar can't otherwise be cancelled) — and
    // snapshot the read log before threads can fetch anything more.
    let log = read_log.lock().unwrap().clone();
    buffer.cancel();
    gate.release(0);

    let served =
        outcome.expect("a blocked reader must unblock once its demanded window lands, not hang");
    assert_eq!(served, Some(1), "the demanded window served the read");

    // The skipped prefix [WINDOW, 6*WINDOW) must still be unfetched — the
    // reader did not wait for a sequential crawl up to the target.
    assert!(
        !log.iter().any(|&(start, _)| (WINDOW..6 * WINDOW).contains(&start)),
        "no window in [{}, {}) should be fetched yet; read order: {:?}",
        WINDOW,
        6 * WINDOW,
        log,
    );
}

/// A fetch that fails fails the buffer with that error and returns it for
/// the owner to report; a reader blocked on the missing window gets the same
/// error, not a cancel. Bytes already buffered before the failure don't keep
/// the reader going: the stop is terminal.
#[tokio::test]
async fn a_failed_fetch_fails_the_buffer_with_the_read_error() {
    let source_size = 4 * WINDOW;
    let contents: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();
    let buffer = create_sparse_buffer(source_size);

    // The reader waits on the second window, which the fetch can't read.
    let mut reader = buffer.new_reader();
    assert!(reader.seek(WINDOW));
    let fill = bae_util::test_spawn::task(buffer.clone().fill_on_demand(move |start, len| {
        let result = if start == 0 {
            Ok(contents[..len as usize].to_vec())
        } else {
            Err(TrackReadError::io(
                format!("Failed to read {len} bytes at {start} from /volume/track.flac"),
                std::io::Error::from(std::io::ErrorKind::StorageFull),
            ))
        };
        async move { result }
    }));

    let stop = timeout(
        HANG_GUARD,
        bae_util::test_spawn::on_blocking_pool(move || {
            let mut b = [0u8; 1];
            reader.read(&mut b)
        }),
    )
    .await
    .expect("a failed fetch must unblock the reader");
    let Err(bae_audio::sparse_buffer::BufferStop::Failed(seen)) = stop else {
        panic!("the reader must get the read failure, got {stop:?}");
    };
    assert!(seen.to_string().contains("/volume/track.flac"), "{seen}");

    let reported = timeout(HANG_GUARD, fill)
        .await
        .expect("the fill exits on the failure")
        .expect("fill task")
        .expect_err("the fill returns the failure for its owner to report");
    assert!(seen.shares(&reported), "one error, not a copy");
    assert_eq!(failure_kind(&buffer), Some(std::io::ErrorKind::StorageFull));
}

/// A fetch that fails after teardown belongs to a track that left the
/// pipeline: the buffer stays cancelled and the fill reports nothing.
#[tokio::test]
async fn a_fetch_failing_after_teardown_reports_nothing() {
    let buffer = create_sparse_buffer(WINDOW);
    let gate = Arc::new(ReadGate::new());
    let mut reader = buffer.new_reader();
    assert!(reader.seek(0));
    let fetch_gate = gate.clone();
    let fill = bae_util::test_spawn::task(buffer.clone().fill_on_demand(move |start, _len| {
        let gate = fetch_gate.clone();
        async move {
            gate.wait_for(start).await;
            Err::<Vec<u8>, _>(TrackReadError::internal("late read failure"))
        }
    }));
    gate.entered(0).await;

    buffer.cancel();
    gate.release(0);

    timeout(HANG_GUARD, fill)
        .await
        .expect("the fill exits")
        .expect("fill task")
        .expect("a failure after teardown is not reported");
    assert!(buffer.is_cancelled());
    assert!(buffer.failure().is_none());
    drop(reader);
}

async fn fill_that_panics() -> Result<(), Arc<TrackReadError>> {
    bae_diagnostics::test_panic::panics("window index out of range")
}

/// A fill that panics fails its buffer, so a reader stops on the failure
/// instead of waiting for bytes, and hands the failure to its owner as any
/// read failure is; the fill doesn't report the panic again (the panic hook
/// reported it). Sabotage: drop the panic arm in `spawn_fill`, and the
/// reader blocks forever.
#[tokio::test]
async fn a_fill_that_panics_fails_its_buffer() {
    let bugs = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let buffer = create_sparse_buffer(1_024);
    let (error_tx, error_rx) = tokio::sync::oneshot::channel();

    let fill = spawn_fill(
        diagnostics,
        &buffer,
        Box::new(move |error| {
            error_tx.send(error).expect("the test waits for the fill's error");
        }),
        fill_that_panics(),
    );
    fill.ended().await;

    let error = error_rx.await.expect("the fill's owner hears of it");
    assert!(
        matches!(*error, TrackReadError::TaskFailed(ref text) if text.contains("window index out of range")),
        "{error}"
    );
    assert!(matches!(buffer.new_reader().read(&mut [0u8; 1]), Err(BufferStop::Failed(_))));
    assert_eq!(bugs.reports(), Vec::new());
}
