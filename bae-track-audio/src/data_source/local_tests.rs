//! The codec decoding through a buffer that a `LocalReader` fills: what a
//! preview and an import read their files through.

use crate::data_source::tests::{
    capturing_error_handler, drain_async, failure_kind, next_fill_error, WINDOW,
};
use crate::data_source::{AudioDataReader, LocalReader};
use bae_audio::sparse_buffer::create_sparse_buffer;
use bae_audio::test_samples::filled_sparse_buffer;
use bae_audio::{
    decode_audio, decode_audio_to_sink, encode_i32, init, DecodeError, DecodedSink, EncodeFormat,
};
use bae_util::test_channels::HANG_GUARD;
use std::sync::Arc;
use tokio::time::timeout;

/// A reader of the file at `path`, which the test opens in a place of `lease`.
async fn local_reader(
    path: impl AsRef<std::path::Path>,
    lease: coven::FileLease,
) -> Box<LocalReader> {
    let path = path.as_ref();
    let opened = bae_util::test_files::open_async_in(lease.place().await, path).await;
    Box::new(LocalReader::new(opened, path, bae_diagnostics::Diagnostics::noop()))
}

/// The OS error kind and text of a decode that stopped on a source read, or
/// `None` for any other outcome.
fn source_read_failure(result: Result<(), DecodeError>) -> Option<(std::io::ErrorKind, String)> {
    match result {
        Err(DecodeError::SourceRead(error)) => std::error::Error::source(&error)
            .and_then(|source| source.downcast_ref::<std::io::Error>())
            .map(|source| (source.kind(), error.to_string())),
        _ => None,
    }
}

/// The i32 decode path reads through a buffer being filled *concurrently* by a
/// `LocalReader`: the decode blocks on the fill and produces exactly the
/// pre-filled result — and, because the sink path sets no read-ahead ceiling,
/// the fill keeps only a window ahead and evicts behind the decode, so the
/// buffer never holds the whole file.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn i32_decode_streams_from_a_live_fill_and_stays_windowed() {
    init();

    /// Order-sensitive digest of the decode, so two decodes can be compared
    /// without holding both PCM streams.
    #[derive(Default)]
    struct DigestSink {
        format: Option<(u32, u32)>,
        count: u64,
        digest: u64,
    }
    impl DecodedSink for DigestSink {
        fn on_format(&mut self, sample_rate: u32, channels: u32) {
            self.format = Some((sample_rate, channels));
        }
        fn on_samples(&mut self, samples: &[i32]) {
            for &sample in samples {
                self.count += 1;
                self.digest =
                    self.digest.wrapping_mul(1099511628211).wrapping_add(sample as u32 as u64);
            }
        }
    }

    // ~100s of pseudo-noise as WAV (~17 MiB): comfortably larger than the
    // fill's read-ahead window plus its keep-behind margin, so an unwindowed
    // buffer would blow the residency bound below.
    let sample_rate = 44_100u32;
    let seconds = 100usize;
    let samples: Vec<i32> = (0..sample_rate as usize * seconds * 2)
        .map(|i| (i as u32).wrapping_mul(2_654_435_761) as i32)
        .collect();
    let wav =
        encode_i32(EncodeFormat::PcmWav { bits_per_sample: 16 }, &samples, sample_rate, 2).unwrap();
    drop(samples);

    let never = || Arc::new(std::sync::atomic::AtomicBool::new(false));

    // Ground truth: the same window over a fully pre-filled buffer.
    let prefilled = filled_sparse_buffer(&wav);
    let expected = bae_util::test_spawn::on_blocking_pool({
        let cancel = never();
        move || {
            let mut sink = DigestSink::default();
            decode_audio_to_sink(prefilled, None, None, &mut sink, cancel).expect("prefilled");
            sink
        }
    })
    .await;

    // Live fill: the decoder starts against an empty buffer and blocks on the
    // LocalReader's windows as they land.
    let folder = bae_util::test_files::TestFolder::new();
    let path = folder.write("track.wav", &wav);
    let buffer = create_sparse_buffer(wav.len() as u64);
    local_reader(path, bae_util::test_files::lease())
        .await
        .start_reading(buffer.clone(), Box::new(|_| {}));

    let streamed = bae_util::test_spawn::on_blocking_pool({
        let buffer = buffer.clone();
        let cancel = never();
        move || {
            let mut sink = DigestSink::default();
            decode_audio_to_sink(buffer, None, None, &mut sink, cancel).expect("streamed");
            sink
        }
    })
    .await;

    assert_eq!(streamed.format, expected.format);
    assert_eq!(
        streamed.count, expected.count,
        "live-fill decode must produce the same sample count"
    );
    assert_eq!(
        streamed.digest, expected.digest,
        "live-fill decode must be byte-identical to the pre-filled decode"
    );

    // The residency bound once the decode has read the file through: the file's
    // 4 MiB first window with its AVIO buffer past it (in whole chunks) and the
    // 4 MiB the reader keeps behind it, with slack for a chunk or two. Without
    // dropping, the buffer would hold all ~17 MiB.
    let bound = 9 * 1024 * 1024;
    let buffered = buffer.total_buffered();
    assert!(
        buffered <= bound,
        "buffer must stay windowed: held {buffered} bytes, bound {bound}, whole file {}",
        wav.len()
    );
}

/// A decode over a source whose first read fails reports that read's own
/// error, not the "Invalid data found" FFmpeg derives from an empty probe.
#[tokio::test]
async fn i32_decode_names_the_read_error_when_the_first_read_fails() {
    init();

    // A directory is a source this platform can't read: it refuses the open
    // or the first read (EISDIR on Unix, access denied on Windows). Whatever
    // error std reports for it is the one the decode must name.
    let dir = bae_util::test_files::TestFolder::new();
    let expected = dir
        .try_open(dir.path())
        .and_then(|mut file| std::io::Read::read(&mut file, &mut [0; 1]))
        .expect_err("reading a directory fails")
        .kind();
    let buffer = create_sparse_buffer(64 * 1024);
    local_reader(dir.path(), bae_util::test_files::lease())
        .await
        .start_reading(buffer.clone(), Box::new(|_| {}));

    let result = bae_util::test_spawn::on_blocking_pool(move || {
        decode_audio(buffer, None, None).map(|_| ())
    })
    .await;

    let (kind, text) = source_read_failure(result.clone())
        .unwrap_or_else(|| panic!("an unreadable source is a read failure: {result:?}"));
    assert_eq!(kind, expected, "{text}");
    assert!(!text.contains("Invalid data found"), "{text}");
}

#[tokio::test]
async fn test_local_file_reader_full_file() {
    // Create temp file with test data
    let folder = bae_util::test_files::TestFolder::new();
    let test_data = b"Hello, this is test audio data for streaming!";
    let path = folder.write("track.bin", test_data);

    let reader = local_reader(path, bae_util::test_files::lease()).await;
    let buffer = create_sparse_buffer(test_data.len() as u64);

    reader.start_reading(buffer.clone(), Box::new(|_| {}));
    let result = drain_async(buffer.clone()).await;

    assert_eq!(result, test_data);
}

/// A deep seek into a large local file is served through the shared
/// demand-driven fill loop: a reader parked at `6*WINDOW` before the loop
/// starts reads the exact file bytes at that offset (not the prefix). The
/// byte pattern is position-dependent, so wrong-offset fill would mismatch.
#[tokio::test]
async fn local_seek_into_large_file_serves_target_via_shared_fill() {
    let source_size = 8 * WINDOW;
    let data: Vec<u8> = (0..source_size).map(|i| (i % 251) as u8).collect();
    let folder = bae_util::test_files::TestFolder::new();
    let path = folder.write("track.bin", &data);

    let reader = local_reader(path, bae_util::test_files::lease()).await;
    let buffer = create_sparse_buffer(source_size);

    // Register the seek demand before the fill loop starts (the seek case).
    let mut seek_reader = buffer.new_reader();
    assert!(seek_reader.seek(6 * WINDOW));

    reader.start_reading(buffer.clone(), Box::new(|_| {}));

    let chunk_len = 4096usize;
    let read = bae_util::test_spawn::on_blocking_pool(move || {
        let mut out = vec![0u8; chunk_len];
        let n = seek_reader.read(&mut out).ok();
        drop(seek_reader);
        (n, out)
    });
    let (n, out) =
        timeout(HANG_GUARD, read).await.expect("a deep local seek must be served, not hang");

    let n = n.expect("seek read returned data");
    let target = 6 * WINDOW as usize;
    assert_eq!(
        &out[..n],
        &data[target..target + n],
        "the bytes at the seek target must match the file at that offset"
    );
}

#[tokio::test]
async fn test_local_file_reader_nonexistent_file() {
    let folder = bae_util::test_files::TestFolder::new();
    let test_data = b"deleted before read";
    let path = folder.write("track.bin", test_data);
    folder.remove(&path);

    let reader = local_reader(path, bae_util::test_files::lease()).await;
    let buffer = create_sparse_buffer(test_data.len() as u64);

    let (on_error, mut error_rx) = capturing_error_handler();
    reader.start_reading(buffer.clone(), on_error);
    let result = drain_async(buffer.clone()).await;

    // The buffer fails with the open's own error, kind intact.
    assert_eq!(
        failure_kind(&buffer),
        Some(std::io::ErrorKind::NotFound),
        "the buffer carries the open's NotFound"
    );
    assert!(result.is_empty());
    let error =
        next_fill_error(&mut error_rx, "local open failure should report a fill error").await;
    assert!(error.contains("Failed to open"), "expected open failure, got: {error}");
}

#[tokio::test]
async fn test_local_file_reader_read_error_reports_error() {
    let dir = bae_util::test_files::TestFolder::new();

    let reader = local_reader(dir.path(), bae_util::test_files::lease()).await;
    let buffer = create_sparse_buffer(1);

    let (on_error, mut error_rx) = capturing_error_handler();
    reader.start_reading(buffer.clone(), on_error);
    let result = drain_async(buffer.clone()).await;

    assert!(buffer.failure().is_some(), "the buffer carries the read failure");
    assert!(result.is_empty());
    let error =
        next_fill_error(&mut error_rx, "local read failure should report a fill error").await;
    // The source is a directory, which the OS refuses to serve as a file: a
    // POSIX open succeeds and the first read fails, while Windows refuses at
    // open. Either way the reader must report a fill error and cancel — the
    // phase the refusal lands in is the OS's, not the contract's.
    assert!(
        error.contains("Failed to read") || error.contains("Failed to open"),
        "expected a read or open failure, got: {error}"
    );
}

/// Cancelling a buffer closes its file even while the buffer itself is still
/// held: the fill, parked with nothing demanded, wakes to the stop and exits.
#[tokio::test]
async fn cancelling_a_local_buffer_closes_its_file_while_the_buffer_lives() {
    let dir = bae_util::test_files::TestFolder::new();
    let path = dir.write("track.flac", vec![7u8; 1024]);
    let buffer = create_sparse_buffer(1024);
    let fill = local_reader(&path, bae_util::test_files::lease())
        .await
        .start_reading(buffer.clone(), Box::new(|_| {}));
    // The fill opens the file before it fills, and parks with nothing demanded.
    buffer.wait_until_fill_settled().await;
    assert_eq!(coven::open_files_under(dir.path()).len(), 1, "the parked fill holds its file");

    buffer.cancel();

    fill.ended().await;
    coven::assert_no_open_files_under(dir.path());
    drop(buffer);
}

/// A fill stopped while its file is being read ends only once that read has
/// let the file go: dropping the fetch doesn't stop the blocking thread that
/// reads for it.
#[test]
fn a_local_fill_stopped_mid_read_ends_with_its_file_closed() {
    // One blocking thread, which the test occupies, so the fill's read stays
    // in flight for as long as the test wants. The runtime's one thread parks
    // once no task can run, which `parks` counts.
    let (parked, mut parks) = tokio::sync::watch::channel(0_u64);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .on_thread_park(move || parked.send_modify(|parks| *parks += 1))
        .build()
        .unwrap();
    runtime.block_on(async {
        let dir = bae_util::test_files::TestFolder::new();
        let path = dir.write("track.flac", vec![7u8; 1024]);
        let reader = local_reader(&path, bae_util::test_files::lease()).await;
        let (release, released) = std::sync::mpsc::channel::<()>();
        bae_diagnostics::Diagnostics::noop().blocking_unawaited("occupy the pool", move || {
            released.recv().expect("the test lets the thread go");
        });
        let buffer = create_sparse_buffer(1024);
        buffer.hint_window(0, 1024);
        let fill = reader.start_reading(buffer.clone(), Box::new(|_| {}));
        // The fill runs until it waits on its read.
        parks.borrow_and_update();
        parks.changed().await.unwrap();

        buffer.cancel();
        let ended = fill.ended();
        tokio::pin!(ended);
        // The runtime parks only once the stopped fill has run as far as it
        // can without its read.
        parks.borrow_and_update();
        tokio::select! {
            biased;
            () = &mut ended => panic!("the fill ended while a read still had its file open"),
            parked = parks.changed() => parked.unwrap(),
        }

        release.send(()).unwrap();
        ended.await;
        coven::assert_no_open_files_under(dir.path());
    });
}

/// A local reader's file holds one place of its lease from the open, through
/// the fill's reads, until the fill ends and the file closes.
#[tokio::test]
async fn a_local_reader_holds_its_place_until_its_fill_ends() {
    let dir = bae_util::test_files::TestFolder::new();
    let test_data = b"Hello, this is test audio data for streaming!";
    let path = dir.write("Track.flac", test_data);
    let budget = coven::FileBudget::for_test();
    let watch = budget.watch();
    let lease = budget.lease(1).await.unwrap();
    let reader = local_reader(&path, lease.clone()).await;
    assert_eq!(watch.holding(), 1, "the open file holds its place before the fill starts");
    let buffer = create_sparse_buffer(test_data.len() as u64);

    let fill = reader.start_reading(buffer.clone(), Box::new(|_| {}));
    let read = drain_async(buffer.clone()).await;
    assert_eq!(read, test_data);
    assert_eq!(watch.holding(), 1, "the fill holds the file's place while its buffer is live");

    buffer.cancel();
    fill.ended().await;

    assert_eq!(watch.holding(), 0);
    drop(lease);
    assert_eq!(watch.leased(), 0);
    coven::assert_no_open_files_under(dir.path());
}
