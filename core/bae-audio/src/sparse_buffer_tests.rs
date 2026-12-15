use super::*;
use crate::test_source::{io_kind, TestReadError};

const C: u64 = CHUNK_SIZE;

/// `count` chunks of `fill`.
fn chunks(count: u64, fill: u8) -> Vec<u8> {
    vec![fill; (count * C) as usize]
}

#[test]
fn test_append_and_read_single_range() {
    let buffer = create_sparse_buffer(11);
    buffer.append_at(0, b"hello world");

    let mut reader = buffer.new_reader();
    let mut buf = [0u8; 5];
    reader.seek(0);
    assert_eq!(reader.read(&mut buf).ok(), Some(5));
    assert_eq!(&buf, b"hello");
}

#[test]
fn test_is_buffered_single_range() {
    let buffer = SparseStreamingBuffer::new(10);
    buffer.append_at(0, b"0123456789");

    assert!(buffer.is_buffered(0));
    assert!(buffer.is_buffered(5));
    assert!(buffer.is_buffered(9));
    assert!(!buffer.is_buffered(10));
}

#[test]
fn test_multiple_non_contiguous_ranges() {
    let buffer = SparseStreamingBuffer::new(3 * C);
    buffer.append_at(0, &chunks(1, b'a'));
    buffer.append_at(2 * C, &chunks(1, b'b'));

    assert!(buffer.is_buffered(2));
    assert!(!buffer.is_buffered(C + 50));
    assert!(buffer.is_buffered(2 * C + 1));
    assert_eq!(buffer.get_ranges(), vec![(0, C), (2 * C, 3 * C)]);
}

#[test]
fn adjacent_chunks_are_one_held_range_and_read_through() {
    let buffer = create_sparse_buffer(2 * C);
    buffer.append_at(0, &chunks(1, b'a'));
    buffer.append_at(C, &chunks(1, b'b'));

    assert_eq!(buffer.get_ranges(), vec![(0, 2 * C)]);

    // A read across the boundary takes bytes of both chunks.
    let mut reader = buffer.new_reader();
    assert!(reader.seek(C - 2));
    let mut buf = [0u8; 4];
    assert_eq!(reader.read(&mut buf).ok(), Some(4));
    assert_eq!(&buf, b"aabb");
}

#[test]
fn a_chunk_landed_again_keeps_its_first_bytes_where_they_are() {
    let buffer = create_sparse_buffer(C);
    buffer.append_at(0, &chunks(1, b'a'));
    let first = buffer.chunk_address(0);
    buffer.append_at(0, &chunks(1, b'b'));

    assert_eq!(buffer.chunk_address(0), first);
    let mut reader = buffer.new_reader();
    let mut buf = [0u8; 2];
    assert_eq!(reader.read(&mut buf).ok(), Some(2));
    assert_eq!(&buf, b"aa");
}

#[test]
fn test_read_blocks_until_data_available() {
    let buffer = create_sparse_buffer(5);
    let buf_clone = buffer.clone();

    let handle = bae_util::test_spawn::thread(move || {
        let mut reader = buf_clone.new_reader();
        let mut data = [0u8; 5];
        reader.seek(0);
        reader.read(&mut data).ok()
    });

    buffer.wait_until_parked(1);
    buffer.append_at(0, b"hello");

    assert_eq!(handle.join().unwrap(), Some(5));
}

#[test]
fn test_seek_and_read_from_different_ranges() {
    let buffer = create_sparse_buffer(2 * C + 6);
    buffer.append_at(0, &chunks(1, b'f'));
    buffer.append_at(2 * C, b"second");

    let mut reader = buffer.new_reader();

    // Read from first range
    reader.seek(0);
    let mut buf = [0u8; 5];
    assert_eq!(reader.read(&mut buf).ok(), Some(5));
    assert_eq!(&buf, b"fffff");

    // Seek to second range and read
    reader.seek(2 * C);
    let mut buf = [0u8; 6];
    assert_eq!(reader.read(&mut buf).ok(), Some(6));
    assert_eq!(&buf, b"second");
}

#[test]
fn test_cancel_unblocks_reader() {
    // Size exceeds the seek target so the reader blocks (not EOF) until cancel.
    let buffer = create_sparse_buffer(100);
    let buf_clone = buffer.clone();

    let handle = bae_util::test_spawn::thread(move || {
        let mut reader = buf_clone.new_reader();
        let mut data = [0u8; 5];
        reader.seek(50); // Position not buffered
        matches!(reader.read(&mut data), Err(BufferStop::Cancelled))
    });

    buffer.wait_until_parked(1);
    buffer.cancel();

    assert!(handle.join().unwrap(), "a cancel unblocks the reader as a cancel");
}

#[test]
fn test_eof_with_total_size() {
    let buffer = create_sparse_buffer(8);
    buffer.append_at(0, b"all data");

    let mut reader = buffer.new_reader();

    // Read all data
    reader.seek(0);
    let mut buf = [0u8; 20];
    assert_eq!(reader.read(&mut buf).ok(), Some(8));

    // Reaching the total size is end-of-file.
    assert_eq!(reader.read(&mut buf).ok(), Some(0));
}

#[test]
fn test_get_ranges() {
    let buffer = SparseStreamingBuffer::new(3 * C + 4);
    buffer.append_at(0, &chunks(1, b'a'));
    buffer.append_at(3 * C, b"bbbb");

    let ranges = buffer.get_ranges();
    assert_eq!(ranges, vec![(0, C), (3 * C, 3 * C + 4)]);
}

#[test]
fn test_total_buffered() {
    let buffer = SparseStreamingBuffer::new(3 * C + 6);
    buffer.append_at(0, &chunks(1, b'a'));
    buffer.append_at(3 * C, b"bbbbbb");

    assert_eq!(buffer.total_buffered(), C + 6);
}

#[test]
fn test_multiple_readers_independent_positions() {
    let buffer = create_sparse_buffer(10);
    buffer.append_at(0, b"abcdefghij");

    let mut reader1 = buffer.new_reader();
    let mut reader2 = buffer.new_reader();

    // Reader 1 reads from start
    let mut buf1 = [0u8; 3];
    assert_eq!(reader1.read(&mut buf1).ok(), Some(3));
    assert_eq!(&buf1, b"abc");

    // Reader 2 seeks to middle and reads
    reader2.seek(5);
    let mut buf2 = [0u8; 3];
    assert_eq!(reader2.read(&mut buf2).ok(), Some(3));
    assert_eq!(&buf2, b"fgh");

    // Reader 1 continues from where it left off
    assert_eq!(reader1.read(&mut buf1).ok(), Some(3));
    assert_eq!(&buf1, b"def");
}

#[test]
fn token_cancel_only_affects_one_reader() {
    let buffer = create_sparse_buffer(100);
    let cancel1 = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let cancel2 = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut reader2 = buffer.new_reader_with_cancel(cancel2);

    let reader_buffer = buffer.clone();
    let reader_cancel = cancel1.clone();
    let handle = bae_util::test_spawn::thread(move || {
        let mut reader1 = reader_buffer.new_reader_with_cancel(reader_cancel);
        let mut buf = [0u8; 5];
        matches!(reader1.read(&mut buf), Err(BufferStop::Cancelled))
    });

    buffer.wait_until_parked(1);
    cancel1.store(true, std::sync::atomic::Ordering::Release);
    buffer.wake_readers();

    assert_eq!(join_within(handle), Some(true));

    buffer.append_at(0, &[b'h'; 100]);
    let mut buf = [0u8; 5];
    assert_eq!(reader2.read(&mut buf).ok(), Some(5));
    assert_eq!(&buf, b"hhhhh");
}

/// A failed fill unblocks a waiting reader with the read's own error, and the
/// first stop wins: a later cancel doesn't turn the failure into a cancel, and
/// a failure after teardown is not taken (it belongs to a track that left).
#[test]
fn a_failed_buffer_hands_readers_the_read_error_and_the_first_stop_wins() {
    let buffer = create_sparse_buffer(100);
    let buf_clone = buffer.clone();
    let handle = bae_util::test_spawn::thread(move || {
        let mut reader = buf_clone.new_reader();
        let mut data = [0u8; 5];
        match reader.read(&mut data) {
            Err(BufferStop::Failed(error)) => Some(error.to_string()),
            other => panic!("expected the read failure, got {other:?}"),
        }
    });

    buffer.wait_until_parked(1);
    let full = SourceReadError::new(Arc::new(TestReadError::io(
        "Failed to read 100 bytes at 0 from /volume/track.flac",
        std::io::ErrorKind::StorageFull,
    )));
    assert!(buffer.fail(full), "the first stop is taken");

    let seen = join_within(handle)
        .expect("a failure unblocks the reader")
        .expect("the reader saw the failure");
    assert!(seen.contains("/volume/track.flac"), "the reader gets the read's own error: {seen}");

    buffer.cancel();
    assert!(!buffer.is_cancelled(), "a later cancel doesn't mask the failure");
    let kind = buffer.failure().as_ref().and_then(io_kind);
    assert_eq!(kind, Some(std::io::ErrorKind::StorageFull));

    let torn_down = create_sparse_buffer(100);
    torn_down.cancel();
    assert!(
        !torn_down.fail(SourceReadError::new(Arc::new(ShortRead {
            offset: 0,
            requested: 100,
            received: 0,
        }))),
        "a failure after teardown is not taken"
    );
    assert!(torn_down.is_cancelled());
}

#[test]
fn test_seek_returns_false_after_cancel() {
    let buffer = create_sparse_buffer(11);
    buffer.append_at(0, b"hello world");
    let mut reader = buffer.new_reader();

    // A normal seek succeeds and moves the cursor.
    assert!(reader.seek(6));

    // Once the buffer is cancelled the reader is shutting down, so seek is
    // refused rather than silently repositioning a dead cursor.
    buffer.cancel();
    assert!(!reader.seek(0), "seek must return false once the buffer is cancelled");
}

/// Join `handle`, returning its value, or `None` if it hasn't finished within
/// the hang guard (i.e. it's stuck) — lets a test fail instead of hanging.
fn join_within<T: Send + 'static>(handle: std::thread::JoinHandle<T>) -> Option<T> {
    let (done, joined) = std::sync::mpsc::channel();
    bae_util::test_spawn::thread(move || done.send(handle.join().ok()).ok());
    joined.recv_timeout(bae_util::test_channels::HANG_GUARD).ok().flatten()
}

#[test]
fn a_reader_is_known_from_its_first_read_or_seek_until_it_drops() {
    let buffer = create_sparse_buffer(10);
    buffer.append_at(0, b"0123456789");

    let mut reader = buffer.new_reader();
    // A reader that hasn't read or sought yet is not known to the policy, so
    // it doesn't pull a fetch toward byte 0 or keep the chunks around it.
    assert_eq!(buffer.reader_count(), 0);

    let mut buf = [0u8; 4];
    assert_eq!(reader.read(&mut buf).ok(), Some(4));
    assert_eq!(buffer.reader_count(), 1);

    drop(reader);
    assert_eq!(buffer.reader_count(), 0);
}

#[test]
fn two_readers_are_known_at_once() {
    // A CUE+APE album reads the playing track's decoder and the gapless-preload
    // decoder on ONE shared buffer at DIFFERENT offsets.
    let buffer = create_sparse_buffer(2 * C);
    buffer.append_at(0, &chunks(2, 0));

    let mut playing = buffer.new_reader();
    let mut preload = buffer.new_reader();
    assert!(playing.seek(10));
    assert!(preload.seek(C + 50));
    assert_eq!(buffer.reader_count(), 2);

    drop(preload);
    assert_eq!(buffer.reader_count(), 1);
    drop(playing);
    assert_eq!(buffer.reader_count(), 0);
}

#[test]
fn a_blocked_reader_waits_for_the_chunk_it_is_at() {
    // A reader that seeks past held data and blocks reads once its chunk lands.
    // The size exceeds the seek target so the reader blocks (not EOF) until then.
    let buffer = create_sparse_buffer(10 * C);
    buffer.append_at(0, &chunks(1, b'f'));

    let buf = buffer.clone();
    let handle = bae_util::test_spawn::thread(move || {
        let mut reader = buf.new_reader();
        assert!(reader.seek(5 * C));
        let mut out = [0u8; 4];
        reader.read(&mut out).ok().map(|n| (n, out))
    });

    buffer.wait_until_parked(1);
    assert_eq!(buffer.reader_count(), 1, "the blocked reader is known at its position");

    buffer.append_at(5 * C, &chunks(1, b'l'));
    assert_eq!(join_within(handle), Some(Some((4, *b"llll"))));
}

/// Chunks outside a reader's window are dropped when it moves away, and the
/// chunks kept are the same bytes they were.
#[test]
fn chunks_a_reader_left_far_behind_are_dropped() {
    let total = 400 * C;
    let buffer = create_sparse_buffer(total);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(105 * C));
    buffer.append_at(100 * C, &chunks(10, b'm'));
    assert_eq!(buffer.get_ranges(), vec![(100 * C, 110 * C)]);
    let kept = buffer.chunk_address(105);

    // A reader a little way on keeps them: they are inside its window behind.
    assert!(reader.seek(120 * C));
    assert_eq!(buffer.get_ranges(), vec![(100 * C, 110 * C)]);
    assert_eq!(buffer.chunk_address(105), kept, "a held chunk's bytes stay where they are");

    // A reader far past them drops them.
    assert!(reader.seek(300 * C));
    assert_eq!(buffer.get_ranges(), Vec::<(u64, u64)>::new());
}

/// The file's head is never dropped, wherever the readers are.
#[test]
fn the_head_stays_when_the_reader_jumps_to_the_end() {
    let total = 400 * C;
    let buffer = create_sparse_buffer(total);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(10));
    buffer.append_at(0, &chunks(4, b'h'));
    assert!(reader.seek(total - 128));
    assert_eq!(buffer.get_ranges(), vec![(0, 4 * C)]);
}

/// An empty append is a no-op: no chunk is held and no bytes are counted as
/// fetched.
#[test]
fn empty_append_is_a_noop() {
    let buffer = create_sparse_buffer(4);
    buffer.append_at(0, b"");
    assert_eq!(buffer.get_ranges(), Vec::<(u64, u64)>::new());
    assert_eq!(buffer.bytes_fetched(), 0);

    // A subsequent real append still lands and is counted.
    buffer.append_at(0, b"data");
    assert_eq!(buffer.get_ranges(), vec![(0, 4)]);
    assert_eq!(buffer.bytes_fetched(), 4);
}

/// The held ranges are told as chunks land, merged where they touch, and as
/// chunks are dropped; a move that drops nothing tells nothing.
#[test]
fn the_held_ranges_are_told_as_they_change() {
    let total = 400 * C;
    let buffer = create_sparse_buffer(total);
    let mut held = buffer.subscribe_held();
    assert_eq!(held.held(), Vec::<Range<u64>>::new());

    let mut reader = buffer.new_reader();
    assert!(reader.seek(110 * C));
    buffer.append_at(100 * C, &chunks(2, b'a'));
    assert!(held.has_changed().expect("the buffer is alive"));
    assert_eq!(held.held(), vec![100 * C..102 * C]);

    buffer.append_at(102 * C, &chunks(1, b'b'));
    assert_eq!(held.held(), vec![100 * C..103 * C]);
    buffer.append_at(108 * C, &chunks(1, b'c'));
    assert_eq!(held.held(), vec![100 * C..103 * C, 108 * C..109 * C]);

    assert!(reader.seek(111 * C));
    assert!(!held.has_changed().expect("the buffer is alive"), "nothing held was dropped");
    assert!(reader.seek(300 * C));
    assert_eq!(held.held(), Vec::<Range<u64>>::new());
}

/// Poison `buffer`'s state the way a panic partway through a change does.
fn poison(buffer: &SharedSparseBuffer) {
    let poisoner = buffer.clone();
    let panicked = bae_util::test_spawn::thread(move || {
        let _held = poisoner.inner.lock().unwrap();
        panic!("chunk index out of range");
    })
    .join();
    assert!(panicked.is_err());
    assert!(buffer.inner.is_poisoned());
}

/// A panic that poisoned the buffer's state leaves bytes that can't be
/// trusted: they are dropped, and the buffer goes on serving what the fill
/// fetches again, with no reader, stop or drop panicking on the poison.
/// Sabotage: go back to `lock().unwrap()`, and the reader's drop panics.
#[test]
fn a_poisoned_buffer_drops_its_bytes_and_serves_on() {
    let buffer = create_sparse_buffer(8);
    buffer.append_at(0, &[1, 2, 3, 4, 0, 0, 0, 0]);
    let mut reader = buffer.new_reader();
    poison(&buffer);

    assert!(!buffer.is_buffered(0), "the bytes the panic left are dropped");
    assert!(!buffer.inner.is_poisoned());
    buffer.append_at(0, &[5, 6, 7, 8, 9, 10, 11, 12]);
    let mut read = [0u8; 4];
    assert!(matches!(reader.read(&mut read), Ok(4)));
    assert_eq!(read, [5, 6, 7, 8]);
    drop(reader);

    poison(&buffer);
    buffer.cancel();
    assert!(buffer.is_cancelled());
}

/// A held chunk's bytes stay at one address for as long as it is held, however
/// many other chunks land and drop around it.
#[test]
fn a_held_chunk_never_moves() {
    let buffer = create_sparse_buffer(400 * C);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(100 * C));
    buffer.append_at(100 * C, &chunks(8, b'p'));
    let addresses: Vec<_> = (100..108).map(|chunk| buffer.chunk_address(chunk)).collect();
    assert!(addresses.iter().all(Option::is_some));

    // More chunks land (the store grows), a reader leaves and another comes.
    for chunk in 108..140 {
        buffer.append_at(chunk * C, &chunks(1, b'q'));
        assert!(reader.seek(chunk * C));
    }
    assert!(reader.seek(112 * C));
    let still: Vec<_> = (104..108).map(|chunk| buffer.chunk_address(chunk)).collect();
    assert_eq!(still, addresses[4..], "the chunks still held did not move");
}

mod allocation {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Counts the bytes the thread that turned counting on allocates.
    pub(super) struct Counting;

    static ALLOCATED: AtomicU64 = AtomicU64::new(0);

    thread_local! {
        static COUNTING: Cell<bool> = const { Cell::new(false) };
    }

    #[expect(
        unsafe_code,
        reason = "a global allocator is an unsafe trait; this one delegates to System"
    )]
    // SAFETY: every call passes its arguments to `System`, which upholds the contract.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if COUNTING.with(Cell::get) {
                ALLOCATED.fetch_add(layout.size() as u64, Ordering::Relaxed);
            }
            System.alloc(layout)
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            System.dealloc(ptr, layout)
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            if COUNTING.with(Cell::get) {
                ALLOCATED.fetch_add(new_size as u64, Ordering::Relaxed);
            }
            System.realloc(ptr, layout, new_size)
        }
    }

    /// The bytes `work` allocates on this thread.
    pub(super) fn allocated_by(work: impl FnOnce()) -> u64 {
        ALLOCATED.store(0, Ordering::Relaxed);
        COUNTING.with(|counting| counting.set(true));
        work();
        COUNTING.with(|counting| counting.set(false));
        ALLOCATED.load(Ordering::Relaxed)
    }
}

#[global_allocator]
static ALLOCATOR: allocation::Counting = allocation::Counting;

/// Keeping a fetched run allocates a sliver of the bytes it keeps: the run's
/// own buffer is the only copy, sliced into chunks, never copied into new ones.
#[test]
fn landing_a_fetch_allocates_next_to_nothing_for_the_bytes_it_keeps() {
    let buffer = create_sparse_buffer(64 * C);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(0));
    let fetched = Bytes::from(chunks(64, b'x'));

    let allocated = allocation::allocated_by(|| buffer.land(0..64, fetched));

    assert_eq!(buffer.get_ranges(), vec![(0, 64 * C)]);
    // The bookkeeping of 64 chunks (a map entry and a slice handle each) is
    // under 1/100 of the 4 MiB kept.
    assert!(allocated < 64 * C / 100, "{allocated} bytes allocated to keep {} bytes", 64 * C);
}

/// A window set before the first read bounds the first fetch to it.
#[test]
fn a_window_set_before_the_first_read_bounds_the_first_fetch() {
    let buffer = create_sparse_buffer(100 * C);
    buffer.set_window(2 * C);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(0));
    let fetches = buffer.take_fetches();
    assert_eq!(fetches.len(), 1);
    assert_eq!(fetches[0].chunks, 0..2);
}

/// A panic that poisoned the buffer while a fetch was asked for and not yet
/// started leaves the readers' chunks fetched again, not waited on forever.
#[test]
fn a_poisoned_buffer_asks_again_for_the_fetch_it_lost() {
    let buffer = create_sparse_buffer(100 * C);
    let mut reader = buffer.new_reader();
    assert!(reader.seek(0));
    poison(&buffer);

    let fetches = buffer.take_fetches();
    assert_eq!(fetches.len(), 1, "one fetch for the reader, not the lost one and a new one");
    assert_eq!(fetches[0].chunks.start, 0);
}

/// A seek closes the old decoder's reader before the new decoder opens one: the
/// new reader, opened inside what the buffer held, finds it and starts no fetch.
#[test]
fn a_reader_opened_after_the_last_closed_reuses_what_the_buffer_held() {
    let buffer = create_sparse_buffer(400 * C);
    let mut old = buffer.new_reader();
    assert!(old.seek(100 * C));
    let asked = buffer.take_fetches();
    assert_eq!(asked.len(), 1);
    buffer.land(asked[0].chunks.clone(), Bytes::from(chunks(64, b'k')));
    let held = buffer.get_ranges();
    assert_eq!(held, vec![(100 * C, 164 * C)]);
    // The seek says it replaces the decoder, then the old reader closes.
    let hold = buffer.keep_for_seek();
    drop(old);
    assert_eq!(buffer.get_ranges(), held, "closing the last reader drops nothing");

    // The new decoder reads the header first, then jumps.
    let mut seeked = buffer.new_reader();
    assert!(seeked.seek(0));
    assert_eq!(buffer.get_ranges().last(), held.last(), "the header read drops nothing");
    assert!(seeked.seek(103 * C));
    // Nothing is fetched for the held range 100..164.
    let asked = buffer.take_fetches();
    assert!(asked.iter().all(|run| run.chunks.end <= 100 || run.chunks.start >= 164), "{asked:?}");
    let mut byte = [0u8; 1];
    assert_eq!(seeked.read(&mut byte).ok(), Some(1));
    assert_eq!(byte, [b'k'], "the seek reads the bytes already held");
    // The new decoder is ready: the seek is done.
    drop(hold);
    assert!(seeked.seek(110 * C));
}

/// A seek's hold dropped with no reader opened after it: the fill, woken by the
/// drop, takes its next fetches and the buffer lets go of the closed reader's
/// chunks, though no reader ever steps the buffer again.
#[test]
fn a_dropped_seek_hold_releases_the_kept_chunks_at_the_fills_next_wake() {
    let buffer = create_sparse_buffer(400 * C);
    let mut old = buffer.new_reader();
    assert!(old.seek(100 * C));
    let asked = buffer.take_fetches();
    buffer.land(asked[0].chunks.clone(), Bytes::from(chunks(64, b'k')));
    let hold = buffer.keep_for_seek();
    drop(old);
    assert_eq!(buffer.get_ranges(), vec![(100 * C, 164 * C)]);

    drop(hold);
    assert!(buffer.take_fetches().is_empty());
    assert!(
        buffer.get_ranges().iter().all(|&(start, _)| start < 100 * C),
        "{:?}",
        buffer.get_ranges()
    );
}

#[test]
fn probing_the_tail_keeps_the_hint_until_a_read_reaches_it() {
    let target = 50 * C;
    let tail = 199 * C;
    let buffer = create_sparse_buffer(tail + 1);
    buffer.set_window(C);
    buffer.pin_end(1);
    buffer.append_at(tail, b"t");
    buffer.hint_window(target, C);
    buffer.append_at(target, &chunks(1, b'h'));
    let mut reader = buffer.new_reader();
    let mut byte = [0];

    assert!(reader.seek(tail));
    assert!(matches!(reader.read(&mut byte), Ok(1)));
    assert_eq!(byte, *b"t");
    assert!(buffer.is_buffered(target), "the tail probe leaves the hint buffered");

    assert!(reader.seek(target));
    assert!(reader.seek(tail));
    assert!(buffer.is_buffered(target), "a seek without a read leaves the hint buffered");

    assert!(reader.seek(target));
    assert!(matches!(reader.read(&mut byte), Ok(1)));
    assert_eq!(byte, *b"h");
    assert!(reader.seek(tail));
    assert!(!buffer.is_buffered(target), "the read released the hint");
}

#[test]
fn a_failed_hint_reports_the_range_and_retries_for_a_reader() {
    let start = 3 * C;
    let buffer = create_sparse_buffer(start + 3);
    buffer.set_window(C);
    buffer.hint_window(start, C);
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let logs = bae_util::test_logs::capture_warn_logs(|| {
        runtime.block_on(async {
            let fetches = AtomicU32::new(0);
            let task =
                bae_util::test_spawn::task(buffer.clone().fill_on_demand(move |offset, len| {
                    assert_eq!((offset, len), (start, 3));
                    let attempt = fetches.fetch_add(1, Ordering::Relaxed);
                    async move {
                        if attempt == 0 {
                            Err(TestReadError::io(
                                "storage connection lost",
                                std::io::ErrorKind::ConnectionReset,
                            ))
                        } else {
                            Ok(b"abc".to_vec())
                        }
                    }
                }));
            buffer.wait_until_fill_settled().await;

            let reader_buffer = buffer.clone();
            bae_util::test_spawn::on_blocking_pool(move || {
                let mut reader = reader_buffer.new_reader();
                assert!(reader.seek(start));
                let mut bytes = [0; 3];
                assert!(matches!(reader.read(&mut bytes), Ok(3)));
                assert_eq!(&bytes, b"abc");
            })
            .await;
            buffer.cancel();
            task.await.unwrap().unwrap();
        });
    });
    assert!(logs.contains("storage connection lost"), "{logs}");
    assert!(logs.contains(&format!("offset={start}")), "{logs}");
    assert!(logs.contains("len=3"), "{logs}");
}
