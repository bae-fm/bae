//! Unified data source abstraction for audio playback.
//!
//! Provides a common interface for reading audio bytes from:
//! - Local files (non-storage releases, or storage releases with local backend)
//! - Cloud storage (storage releases with cloud backend)

use crate::storage_fetch::{FetchProgress, StorageFetchWatch, StorageFetches};
use crate::storage_tries::{FetchError, ReadFailure, StorageTries};
use crate::TrackReadError;
use bae_audio::sparse_buffer::{BufferFill, SharedSparseBuffer, SourceReadError};
use bae_diagnostics::{Diagnostics, ReportedTask};
use coven::FileLease;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Notify;
use tracing::{debug, error, info};

mod local;
pub use local::LocalReader;

pub use bae_audio::sparse_buffer::FILL_WINDOW_SIZE;

/// Prioritizes audio byte fetches so the track the user is waiting to hear gets
/// the bandwidth. One foreground track is designated at a time -- the playing
/// track -- and its fetches run immediately. A next-track preload's fetches wait
/// while the foreground track has a fetch in flight, so preloading the next
/// track can't take bandwidth from the current track's start. One arbiter is
/// shared by every reader through the playback service; the service designates
/// the foreground via [`FetchArbiter::set_foreground`] whenever a track becomes
/// current. The arbiter also hears which of the playing track's reads fetch
/// from storage, so playback knows whether the track's load waits on storage.
pub struct FetchArbiter {
    /// The foreground (playing) track and the buffers it reads from, and
    /// which of their reads fetch from storage.
    fetches: Arc<StorageFetches>,
    /// Count of foreground fetches currently awaiting bytes. A preload fetch
    /// waits while this is non-zero.
    foreground_inflight: AtomicU64,
    /// Wakes waiting preload fetches when the foreground goes idle or changes.
    idle: Notify,
    /// How much each playback reader's fill fetches at a time.
    window: u64,
}

impl FetchArbiter {
    /// An arbiter whose playback readers fetch [`FILL_WINDOW_SIZE`] bytes at a
    /// time, as the app's do.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn new() -> Arc<Self> {
        Self::with_window(FILL_WINDOW_SIZE)
    }

    /// An arbiter whose playback readers fetch `window` bytes at a time: the
    /// app's [`FILL_WINDOW_SIZE`], or a smaller one for a test that streams a
    /// file larger than a window from a file a few windows long.
    pub fn with_window(window: u64) -> Arc<Self> {
        Arc::new(Self {
            fetches: Arc::new(StorageFetches::new()),
            foreground_inflight: AtomicU64::new(0),
            idle: Notify::new(),
            window,
        })
    }

    /// Designate `track_id`, reading from the buffers `buffer_ids`, one per
    /// file it reads, as the foreground (playing) track. Wakes any waiting
    /// preload in case the previous foreground is gone.
    pub fn set_foreground(&self, buffer_ids: Vec<u64>, track_id: &str) {
        self.fetches.set_foreground(buffer_ids, track_id);
        self.idle.notify_waiters();
    }

    /// Say whether the person listens: whether playback plays, or will once it
    /// has audio. A playback reader asks again for a fetch it lost only while
    /// they do, and at once when they begin to.
    pub fn set_listened(&self, listened: bool) {
        self.fetches.set_listened(listened);
    }

    /// How much each playback reader's fill fetches at a time.
    fn window(&self) -> u64 {
        self.window
    }

    fn is_foreground(&self, buffer_id: u64) -> bool {
        self.fetches.is_foreground(buffer_id)
    }

    /// Whether a fetch into `buffer_id` runs as the playing track's, for the
    /// tests of which buffers playback marks.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn fetches_as_playing(&self, buffer_id: u64) -> bool {
        self.is_foreground(buffer_id)
    }

    /// Have the file of `buffer_id` wait on storage after a lost fetch until
    /// the returned value drops, for the tests of what playback makes of it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn lose_a_fetch(&self, buffer_id: u64) -> impl Sized + use<> {
        self.fetches.lost(buffer_id)
    }

    /// A watch of the playing track while it waits on storage.
    pub fn subscribe_storage_fetches(&self) -> StorageFetchWatch {
        self.fetches.subscribe()
    }

    /// Where a read into `buffer_id` hears from coven whether it fetches
    /// from storage, while it runs. `fetched` says whether coven has told of a
    /// fetch by the file's stream.
    fn read_progress(&self, buffer_id: u64, fetched: bool) -> FetchProgress {
        self.fetches.read(buffer_id, fetched)
    }

    /// Count one foreground fetch until the returned value drops.
    fn begin_foreground_fetch(&self) -> ForegroundFetch<'_> {
        self.foreground_inflight.fetch_add(1, Ordering::AcqRel);
        ForegroundFetch { inflight: &self.foreground_inflight, idle: &self.idle }
    }

    /// Wait until no foreground fetch is in flight. Arms the wake before reading
    /// the count so a foreground fetch finishing between the check and the await
    /// isn't missed.
    async fn await_foreground_idle(&self) {
        loop {
            let waited = self.idle.notified();
            if self.foreground_inflight.load(Ordering::Acquire) == 0 {
                return;
            }
            waited.await;
        }
    }

    /// Run one fetch `fut` under the gate. A foreground (playing) fetch runs
    /// immediately, tracked so preloads yield to it; a preload fetch waits until
    /// no foreground fetch is in flight, then runs. `foreground` is the caller's
    /// `is_foreground(buffer_id)`, taken once so the caller can reuse it (a log
    /// label). The fetch counts while this future holds its
    /// [`ForegroundFetch`], so a fill that stops and drops the future
    /// unfinished stops the count too.
    async fn run_gated<F: std::future::Future>(&self, foreground: bool, fut: F) -> F::Output {
        if foreground {
            let _fetching = self.begin_foreground_fetch();
            fut.await
        } else {
            self.await_foreground_idle().await;
            fut.await
        }
    }
}

/// One foreground fetch in flight. Dropping it, when the fetch ends or its
/// future is dropped unfinished, takes it out of the count.
struct ForegroundFetch<'a> {
    inflight: &'a AtomicU64,
    idle: &'a Notify,
}

impl Drop for ForegroundFetch<'_> {
    fn drop(&mut self) {
        if self.inflight.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.idle.notify_waiters();
        }
    }
}

/// Invoked at most once, when the fill fails for good, after the buffer has
/// been failed with the same error — so blocked readers have already unblocked
/// with it and a decoder reports it as its own outcome. Playback needs the
/// handler anyway:
/// only its command loop knows whether the buffer feeds the playing track or a
/// preload, which decides whether playback halts. Loudness and save only log
/// here; their decode error carries the cause.
pub type FillErrorHandler = Box<dyn FnOnce(Arc<TrackReadError>) + Send>;

/// Reads audio data into a sparse buffer for streaming decode.
///
/// Local reads serve bytes from disk; attached files are read through coven,
/// which verifies and decrypts their stored contents.
pub trait AudioDataReader: Send + 'static {
    /// Start reading data into the buffer.
    ///
    /// Spawns an async task that fetches what the buffer's policy asks for: the
    /// windows each reader needs next (read-ahead), and the runs playback hinted.
    /// It idles when the readers have all they need -- so playback starts after
    /// one window and memory stays bounded to a window behind each reader and
    /// eight ahead, plus the file's first window and one AVIO buffer past it,
    /// instead of the whole file. Coven's opened file stream supplies verified
    /// plaintext for each requested window.
    ///
    /// Returns the fill task, which holds the source open until the buffer is
    /// stopped or dropped. A caller that must know the source is closed awaits
    /// [`FillTask::ended`] after stopping the buffer; one that need not drops it.
    fn start_reading(
        self: Box<Self>,
        buffer: SharedSparseBuffer,
        on_error: FillErrorHandler,
    ) -> FillTask;
}

/// The task filling a buffer from its source. It holds the source open until
/// the buffer is stopped or dropped; dropping this detaches it.
#[derive(Debug)]
pub struct FillTask {
    task: ReportedTask,
}

impl FillTask {
    /// Wait for the fill to end, which is when its source is closed. A panic in
    /// the fill's work, or in reporting its failure, was reported, and a panic
    /// in the work failed the buffer, so its readers have already stopped on it.
    pub async fn ended(self) {
        self.task.ended().await;
    }
}

/// Spawn the task running `fill` into `buffer`, on the runtime the caller
/// runs on. The fill fails its buffer itself and returns the failure, which
/// goes to `on_error`. A panic in `fill` is reported as a bug and fails the
/// buffer the same way, so its readers stop and `on_error` runs instead of every
/// reader waiting for bytes that never come. The task holds the buffer only
/// weakly, as the fill does, so dropping its last reader still ends the fill.
#[expect(
    clippy::disallowed_methods,
    reason = "the fill runs on the runtime its caller runs on, and ends when the buffer it holds weakly loses its last reader"
)]
fn spawn_fill(
    diagnostics: Diagnostics,
    buffer: &SharedSparseBuffer,
    on_error: FillErrorHandler,
    fill: impl std::future::Future<Output = Result<(), Arc<TrackReadError>>> + Send + 'static,
) -> FillTask {
    let buffer = Arc::downgrade(buffer);
    let task = diagnostics.spawn_ending(
        &tokio::runtime::Handle::current(),
        "fill a playback buffer",
        fill,
        move |ended| {
            let error = match ended {
                Ok(Ok(())) => return,
                Ok(Err(error)) => error,
                Err(bug) => {
                    let error = Arc::new(TrackReadError::task(bug));
                    let failed = buffer
                        .upgrade()
                        .is_some_and(|buffer| buffer.fail(SourceReadError::new(error.clone())));
                    if !failed {
                        debug!("a fill panicked after its buffer had stopped: {error}");
                        return;
                    }
                    error
                }
            };
            error!("audio read failed: {error}");
            on_error(error);
        },
    );
    FillTask { task }
}

/// Preserve the actionable storage failure when opening or reading the coven
/// file `file` through `release_files`: when the file is only on another device,
/// or the computer that keeps the library can't read its original, report the
/// device that coven's read error names, as coven's registration names it.
async fn read_error_for_file_read(
    release_files: &Arc<dyn bae_store::ReleaseFileSource>,
    file: coven::FileId,
    error: bae_store::DbError,
) -> TrackReadError {
    let bae_store::DbError::FileRead(read_error) = error else {
        return TrackReadError::Store(error);
    };
    match *read_error {
        coven::FileReadError::NoStorage => TrackReadError::SyncDisconnected,
        // Audio another device holds: a release nobody uploaded is on the
        // device that imported it, or made it local again.
        coven::FileReadError::DeviceOnly { device, .. } => {
            match release_files.other_device(device).await {
                Ok(device) => TrackReadError::OnOtherDevice(device),
                Err(error) => TrackReadError::internal(format!(
                    "coven file {file} is on device {device:?} only, which bae couldn't name: {error}"
                )),
            }
        }
        coven::FileReadError::OriginalUnavailable { device, problem, .. } => {
            match release_files.other_device(device).await {
                Ok(device) => TrackReadError::OriginalUnavailable {
                    computer: device.name().to_owned(),
                    problem,
                },
                Err(error) => TrackReadError::internal(format!(
                    "the original of coven file {file} is unavailable ({problem:?}) on device \
                     {device:?}, which bae couldn't name: {error}"
                )),
            }
        }
        coven::FileReadError::UserFileMissing { .. }
        | coven::FileReadError::UserFileChanged { .. } => TrackReadError::OriginalMissing,
        error => TrackReadError::Store(bae_store::DbError::FileRead(Box::new(error))),
    }
}

/// Streams a release file's plaintext from one opened source. The single
/// reader of release files: coven resolves locality and proves the file's
/// identity when the stream opens, so no reader branches on locality and every
/// window after that costs only its own bytes.
pub struct CovenFileReader {
    release_files: Arc<dyn bae_store::ReleaseFileSource>,
    /// The coven file the release file's row references.
    file: coven::FileId,
    reads: ReadsFor,
    diagnostics: Diagnostics,
    /// The place the fill opens the file's stream in; the stream holds it
    /// until its last read ends.
    lease: FileLease,
}

/// Whom a reader reads a release file for, which decides what follows a fetch
/// that storage's connection lost.
enum ReadsFor {
    /// Work that reads the file start to finish with nobody waiting to hear
    /// it. The first failed fetch fails the read, for the work to report.
    Work,
    /// A client that plays the bytes as they come: the reader asks storage
    /// again for as long as the client waits for bytes.
    Client,
    /// Playback: the reader asks storage again while the person listens.
    Playback(PlaybackRead),
}

/// How playback reads a release file: its fetches gated by the arbiter that
/// puts the playing track's first, and the windows it fetches up front.
struct PlaybackRead {
    arbiter: Arc<FetchArbiter>,
    /// The byte the decode first reads past the file's header, when known
    /// (`StreamDecodeParams::first_read_byte`): a track's landing byte, or the
    /// scrub point a decode from a position starts at. The reader fetches
    /// this window up front, in parallel with the demuxer's header probe, so
    /// the decoder's jump finds the bytes already buffered instead of paying a
    /// second serial round-trip. `None` when the decode reads on from the
    /// header or only the demuxer knows where it lands.
    prefetch_byte: Option<u64>,
    /// Whether to also prefetch the file's end window. `true` for APE, whose
    /// demuxer reads the tail (its mandatory index lives there) when it opens, so
    /// the open would otherwise stall on a serial ranged fetch. The shared album
    /// buffer keeps the window, so it's pulled once per image.
    prefetch_file_end: bool,
}

impl CovenFileReader {
    /// A reader of `file` start to finish, for work nobody listens to
    /// while it reads — a save, a transcode, a decode for import. The fill
    /// opens the file's stream in one place of `lease`.
    pub fn new(
        release_files: Arc<dyn bae_store::ReleaseFileSource>,
        file: coven::FileId,
        diagnostics: Diagnostics,
        lease: FileLease,
    ) -> Self {
        Self { release_files, file, reads: ReadsFor::Work, diagnostics, lease }
    }

    /// A reader of `file` for a client that plays its bytes as they come. The
    /// fill opens the file's stream in one place of `lease`.
    pub fn for_client(
        release_files: Arc<dyn bae_store::ReleaseFileSource>,
        file: coven::FileId,
        diagnostics: Diagnostics,
        lease: FileLease,
    ) -> Self {
        Self { release_files, file, reads: ReadsFor::Client, diagnostics, lease }
    }

    /// A reader of `file` for playback: its fetches gated by `arbiter`,
    /// with the window at `prefetch_byte` and, when `prefetch_file_end`, the
    /// file's last window fetched up front. The fill opens the file's stream
    /// in one place of `lease`.
    pub fn for_playback(
        release_files: Arc<dyn bae_store::ReleaseFileSource>,
        file: coven::FileId,
        arbiter: Arc<FetchArbiter>,
        prefetch_byte: Option<u64>,
        prefetch_file_end: bool,
        diagnostics: Diagnostics,
        lease: FileLease,
    ) -> Self {
        let playback = PlaybackRead { arbiter, prefetch_byte, prefetch_file_end };
        Self { release_files, file, reads: ReadsFor::Playback(playback), diagnostics, lease }
    }
}

impl ReadsFor {
    /// How much the fill fetches at a time: playback names its window, and
    /// another reader fetches the production one.
    fn window(&self) -> u64 {
        match self {
            Self::Playback(playback) => playback.arbiter.window(),
            Self::Work | Self::Client => FILL_WINDOW_SIZE,
        }
    }
}

/// One release file as a buffer's fill reads it.
struct StoredFileFill {
    release_files: Arc<dyn bae_store::ReleaseFileSource>,
    file: coven::FileId,
    lease: FileLease,
    /// Orders the fill's fetches among playback's; `None` for another reader.
    arbiter: Option<Arc<FetchArbiter>>,
    buffer_id: u64,
    /// The bytes read off the file's streams so far, and since when, so each
    /// window's log shows the start-up bandwidth and a preload that competes
    /// with the playing track.
    fetched: AtomicU64,
    started: Instant,
}

impl StoredFileFill {
    /// Open the file's stream, which has the fill's place of the lease until
    /// it drops.
    async fn open(&self) -> Result<bae_store::FileStream, bae_store::DbError> {
        let stream = self.release_files.open(self.file, &self.lease).await?;
        info!("buffer={} source_size={}", self.buffer_id, stream.plaintext_size());
        Ok(stream)
    }

    /// `read`, one window's read, with its time and size in the log.
    async fn logged<E: std::fmt::Display>(
        &self,
        kind: &str,
        offset: u64,
        len: u64,
        read: impl std::future::Future<Output = Result<Vec<u8>, E>>,
    ) -> Result<Vec<u8>, E> {
        let buffer_id = self.buffer_id;
        debug!(
            "fetch start buffer={buffer_id} {kind} off={offset} len={len} {}ms",
            self.started.elapsed().as_millis(),
        );
        let fetch_started = Instant::now();
        let data = read.await;
        match &data {
            Ok(data) => {
                let total = self.fetched.fetch_add(data.len() as u64, Ordering::Relaxed)
                    + data.len() as u64;
                debug!(
                    "fetch buffer={buffer_id} {kind} off={offset} len={len} total={total}B {}ms",
                    self.started.elapsed().as_millis(),
                );
            }
            Err(error) => debug!(
                "fetch failed buffer={buffer_id} {kind} off={offset} len={len} waited={}ms error={error}",
                fetch_started.elapsed().as_millis(),
            ),
        }
        data
    }

    /// Fill the buffer from one stream of the file, whose first failed fetch
    /// fails it.
    async fn read_once(&self, fill: &mut BufferFill) -> Result<(), Arc<TrackReadError>> {
        let read = async {
            let stream = &self.open().await?;
            let window = |offset, len| {
                self.logged("read", offset, len, async move {
                    let bytes = stream.read_at(offset, len).await;
                    Ok(bytes.map_err(bae_store::DbError::from)?)
                })
            };
            fill.from_source(window).await
        };
        match read.await {
            Ok(()) => Ok(()),
            Err(failure) => fill.fail(self.read_error(failure).await),
        }
    }

    /// Fill the buffer to its end, asking storage again for what `tries` says
    /// was lost. The fill opens the file's stream again once the last one has
    /// closed: the stream has the fill's place of the lease, and coven's own
    /// read-ahead on it can hang on a dead connection with the file's lock.
    async fn read_asking_again(
        &self,
        fill: &mut BufferFill,
        tries: &StorageTries,
    ) -> Result<(), Arc<TrackReadError>> {
        loop {
            let lost = match self.read_one_stream(fill, tries).await {
                Ok(()) => return Ok(()),
                Err(FetchError::Failed(failure)) => {
                    return fill.fail(self.read_error(failure).await)
                }
                Err(FetchError::Lost(lost)) => lost,
            };
            let mark = || self.arbiter.as_ref().map(|arbiter| arbiter.fetches.lost(self.buffer_id));
            tokio::select! {
                () = tries.next(&lost, mark, || self.release_files.storage_needed()) => {}
                () = fill.stopped() => return Ok(()),
            }
        }
    }

    /// Open the file's stream and fetch from it what `fill`'s buffer asks for,
    /// until the buffer stops or a fetch fails. The stream closes as this
    /// returns, and the fetches in flight and coven's own read-ahead with it.
    async fn read_one_stream(
        &self,
        fill: &mut BufferFill,
        tries: &StorageTries,
    ) -> Result<(), FetchError> {
        let stream = self.open().await?;
        tries.begin_stream(stream.is_stored());
        fill.from_source(|offset, len| self.window(&stream, tries, offset, len)).await
    }

    /// One window's read off `stream`: for playback, gated so the playing
    /// track fetches immediately and a preload waits while the playing track
    /// has a fetch in flight, and told to the arbiter while it fetches from
    /// storage; otherwise read as it comes.
    async fn window(
        &self,
        stream: &bae_store::FileStream,
        tries: &StorageTries,
        offset: u64,
        len: u64,
    ) -> Result<Vec<u8>, FetchError> {
        let read = |told: FetchProgress| async move {
            let read = stream.read_at_reporting(offset, len, told.progress());
            if stream.is_stored() {
                tries.unless_lost(read, &told).await
            } else {
                Ok(read.await.map_err(bae_store::DbError::from)?)
            }
        };
        let Some(arbiter) = &self.arbiter else {
            let read = read(FetchProgress::unwatched());
            return self.logged("client", offset, len, read).await;
        };
        let told = if stream.is_stored() {
            arbiter.read_progress(self.buffer_id, tries.stream_fetched())
        } else {
            FetchProgress::unwatched()
        };
        let foreground = arbiter.is_foreground(self.buffer_id);
        let kind = if foreground { "playing" } else { "preload" };
        self.logged(kind, offset, len, arbiter.run_gated(foreground, read(told))).await
    }

    /// `failure` as the fill's owner hears of it.
    async fn read_error(&self, failure: ReadFailure) -> TrackReadError {
        match failure {
            ReadFailure::Store(error) => {
                read_error_for_file_read(&self.release_files, self.file, error).await
            }
            ReadFailure::Short(short) => short.into(),
        }
    }
}

impl AudioDataReader for CovenFileReader {
    fn start_reading(
        self: Box<Self>,
        buffer: SharedSparseBuffer,
        on_error: FillErrorHandler,
    ) -> FillTask {
        let CovenFileReader { release_files, file, reads, diagnostics, lease } = *self;
        // The buffer works to the reader's window before a decoder reads, so
        // its first fetch is no larger.
        let window = reads.window();
        buffer.set_window(window);
        if let ReadsFor::Playback(playback) = &reads {
            // Ask for the decode's first window in parallel with the demuxer's
            // header probe. The decoder reads the header at byte 0, then jumps
            // to where it starts, and the buffer only fetches what a
            // registered reader demands -- so without this the jump blocks
            // while the fill notices the new demand and comes round to it. The
            // byte is exact (a track's stored landing, which a by-byte FLAC
            // seek jumps straight to and APE sample-seeks its index to, or a
            // stored scrub point), so the fill pulls that window now,
            // concurrent with the probe, and the buffer keeps it until the
            // jump lands on buffered bytes.
            if let Some(start) = playback.prefetch_byte {
                buffer.hint_window(start, window);
            }

            // APE reads the file's end when its demuxer opens (its index lives
            // in the tail), so fetch that window too -- otherwise the open
            // stalls the same way, waiting for the fill to come round to a
            // tail nobody had demanded yet. Skipped when the file is a single
            // window (the fill covers it).
            if playback.prefetch_file_end && buffer.get_total_size() > window {
                buffer.pin_end(window);
            }
        }
        // Work asks storage once; a client and playback ask it again.
        let clock = release_files.clock();
        let (tries, arbiter) = match reads {
            ReadsFor::Work => (None, None),
            ReadsFor::Client => (Some(StorageTries::new(clock, None)), None),
            ReadsFor::Playback(PlaybackRead { arbiter, .. }) => {
                let listened = arbiter.fetches.listened();
                (Some(StorageTries::new(clock, Some(listened))), Some(arbiter))
            }
        };
        let mut fill = BufferFill::new(&buffer);
        let waits = buffer.subscribe_waits();
        let stored = StoredFileFill {
            release_files,
            file,
            lease,
            arbiter,
            buffer_id: buffer.id(),
            fetched: AtomicU64::new(0),
            started: Instant::now(),
        };

        spawn_fill(diagnostics, &buffer, on_error, async move {
            let Some(tries) = tries else { return stored.read_once(&mut fill).await };
            let reading = stored.read_asking_again(&mut fill, &tries);
            match tries.during(&*stored.release_files, waits, reading).await {
                Some(filled) => filled,
                None => fill.fail(TrackReadError::StorageUnreachable),
            }
        })
    }
}

#[cfg(test)]
#[path = "data_source_tests.rs"]
mod tests;
