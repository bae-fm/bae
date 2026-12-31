//! The byte buffers a track's audio is fetched into.
//!
//! One sparse buffer per release file, shared by every track that plays from
//! that file. [`FileBuffers`] is those buffers' single owner: it creates them as
//! tracks are prepared, hands the playing track's reader fetch priority over a
//! preload's, and cancels a buffer — stopping its on-demand fill task for good —
//! exactly when it leaves the cache. So a cached buffer is live unless a read
//! of its file failed for good, and preparing a track over a live one reuses it
//! as-is.
//!
//! Release is deferred, which is why the retired tracks live here too: a track
//! leaving the live slot is retired with its buffers still alive, and they are
//! released only once its successor is prepared and reveals which files the two
//! share (a CUE album's tracks all play from one file, whose buffer and fill
//! task must survive the switch).

use super::*;
use bae_track_audio::data_source::AudioDataReader;
use coven::{FileBudget, FileLease};

/// The places of the open-files budget playback holds while anything plays: a
/// track reads at most two files (its pregap's and its own), and playback
/// holds the playing track and the preloaded next one.
const PLAYBACK_PLACES: usize = 4;

pub(super) struct FileBuffers {
    /// Full-file buffers keyed by release file id.
    cached: HashMap<String, SharedSparseBuffer>,
    /// Tracks removed from the live slot whose buffers remain available until
    /// the successor is prepared and reveals which files it reuses.
    retired: Vec<PlaybackPreparedTrack>,
    /// Prioritizes byte fetches across tracks: the current track's reader
    /// fetches immediately, a next-track preload's reader yields to it. Shared
    /// into every reader started below; the current track is designated
    /// foreground via `mark_foreground` whenever it becomes current.
    arbiter: Arc<FetchArbiter>,
    /// The current track while it waits on storage, as the arbiter reports
    /// it.
    storage_waits: bae_track_audio::StorageFetchWatch,
    /// The current track's bytes and the buffer holding them; `None` while
    /// no track is current, or the current one plays on another device.
    playing: tokio::sync::watch::Sender<Option<PlayingBytes>>,
    /// The installation's places for open files, which playback takes its
    /// lease of from.
    files: FileBudget,
    /// The places every fill opens its file in while anything plays: those of
    /// the playing track and the preloaded next one, each reading at most two
    /// files. `lease` takes them when playback first prepares a track, and
    /// [`Self::cancel_all`] drops them with the last buffer.
    lease: Option<FileLease>,
    /// Every fill started so far, each holding its file open until it ends,
    /// for a test to wait on.
    #[cfg(any(test, feature = "test-utils"))]
    fills: Vec<bae_track_audio::data_source::FillTask>,
}

impl FileBuffers {
    /// Buffers whose readers `arbiter` prioritizes, telling `playing` the
    /// current track's bytes.
    pub(super) fn new(
        arbiter: Arc<FetchArbiter>,
        playing: tokio::sync::watch::Sender<Option<PlayingBytes>>,
        files: FileBudget,
    ) -> Self {
        Self {
            cached: HashMap::new(),
            retired: Vec::new(),
            storage_waits: arbiter.subscribe_storage_fetches(),
            arbiter,
            playing,
            files,
            lease: None,
            #[cfg(any(test, feature = "test-utils"))]
            fills: Vec::new(),
        }
    }

    /// Designate this track's buffers — one per file it reads — as the
    /// foreground for fetch priority, so its readers fetch immediately and a
    /// next-track preload's reader yields to them, and follow the bytes it
    /// plays from INDEX 01. Called wherever a track becomes the current one.
    pub(super) fn mark_foreground(&self, prepared: &PlaybackPreparedTrack) {
        let buffer_ids = prepared.segments.iter().map(|segment| segment.buffer().id()).collect();
        self.arbiter.set_foreground(buffer_ids, &prepared.track_id);
        self.playing.send_replace(prepared.playing_bytes());
    }

    /// No track is current any more.
    pub(super) fn clear_playing(&self) {
        self.playing.send_replace(None);
    }

    /// `track_id`'s wait on storage, when it is the current track and waits.
    pub(super) fn storage_wait(&self, track_id: &str) -> Option<bae_track_audio::StorageWait> {
        self.storage_waits.waiting().filter(|wait| wait.track_id == track_id)
    }

    /// Whether `track_id` is the current track and waits for bytes to come from
    /// storage.
    pub(super) fn waits_for_a_fetch(&self, track_id: &str) -> bool {
        self.storage_wait(track_id).is_some_and(|wait| wait.is_for_a_fetch())
    }

    /// Wait until what the current track waits on storage for changes.
    pub(super) async fn storage_wait_changed(&mut self) {
        self.storage_waits.changed().await;
    }

    /// Say whether the person listens to what the buffers' readers read,
    /// which ask storage again only while they do.
    pub(super) fn set_listened(&self, listened: bool) {
        self.arbiter.set_listened(listened);
    }

    /// Hold a track that has left the live slot. Its buffers stay cached and
    /// alive until `release_retired` learns which files the successor reuses.
    pub(super) fn retire(&mut self, prepared: PlaybackPreparedTrack) {
        self.retired.push(prepared);
    }

    /// Release every retired track's buffers, keeping the files named by
    /// `retained_file_ids` — the successor's — cached and alive.
    pub(super) fn release_retired(&mut self, retained_file_ids: &HashSet<&str>) {
        for prepared in std::mem::take(&mut self.retired) {
            self.release(&prepared, retained_file_ids);
        }
    }

    /// Release one track's file buffers as it leaves the pipeline. A file the
    /// retained track(s) still play stays cached and alive — its readers are
    /// woken so this track's cancelled decoder observes its token instead of
    /// staying parked on a read. The rest leave the cache and are cancelled,
    /// which stops their fill task and unblocks anything reading them.
    pub(super) fn release(
        &mut self,
        prepared: &PlaybackPreparedTrack,
        retained_file_ids: &HashSet<&str>,
    ) {
        for segment in &prepared.segments {
            if retained_file_ids.contains(segment.file_id.as_str()) {
                segment.buffer().wake_readers();
            } else {
                segment.buffer().cancel();
                self.cached.remove(&segment.file_id);
            }
        }
    }

    /// The fills started so far, handed to a test that waits for them to end.
    #[cfg(any(test, feature = "test-utils"))]
    pub(super) fn take_fills(&mut self) -> Vec<bae_track_audio::data_source::FillTask> {
        std::mem::take(&mut self.fills)
    }

    /// Cancel every cached buffer and empty the cache — the whole-pipeline
    /// teardown, where no track is left to keep a file alive for.
    pub(super) fn cancel_all(&mut self) {
        for buffer in self.cached.values() {
            buffer.cancel();
        }
        self.cached.clear();
        self.lease = None;
    }

    /// The places the fills of the playing and preloaded tracks open their
    /// files in. This method takes them in one wait the first time playback
    /// prepares a track after nothing played. The method waits only while
    /// other work holds the budget, and holds no place of it while it waits.
    async fn lease(&mut self) -> Result<FileLease, PlaybackError> {
        if let Some(lease) = &self.lease {
            return Ok(lease.clone());
        }
        let lease = self
            .files
            .lease(PLAYBACK_PLACES)
            .await
            .map_err(|error| PlaybackError::internal(error.to_string()))?;
        Ok(self.lease.insert(lease).clone())
    }
}

/// The window the tests observe and seed this state through, since nothing in
/// playback reads the cache or the retired list from outside.
#[cfg(test)]
impl FileBuffers {
    /// Whether this release file's buffer is cached, and so still alive.
    pub(super) fn holds(&self, file_id: &str) -> bool {
        self.cached.contains_key(file_id)
    }

    /// Have the playing track's file wait on storage until the returned value
    /// drops.
    pub(super) fn lose_a_fetch(&self, buffer_id: u64) -> impl Sized + use<> {
        self.arbiter.lose_a_fetch(buffer_id)
    }

    pub(super) fn retired_track_ids(&self) -> Vec<&str> {
        self.retired.iter().map(|prepared| prepared.track_id.as_str()).collect()
    }

    /// Seed the cache the way a prepare would, for tests that drive release and
    /// eviction without a resolvable track behind the file.
    pub(super) fn cache_for_test(&mut self, file_id: &str, buffer: SharedSparseBuffer) {
        self.cached.insert(file_id.to_string(), buffer);
    }
}

/// Resolve `track_id`, back each of its segments with the buffer its bytes
/// stream from, and give its decode from `start`: the cached buffer when that
/// file is already being fetched, otherwise a fresh one whose fill task starts
/// here, fetching first the window that decode reads first.
///
/// Not a `FileBuffers` method: the prepared track it builds carries those
/// buffers onward into the slot, and an owner hands its retained state to no
/// caller. Kept in this module so the only reach into the cache stays here.
pub(super) async fn prepare_track_for_playback(
    records: &bae_records::Records,
    diagnostics: &Diagnostics,
    track_id: &str,
    start: TrackStart,
    file_buffers: &mut FileBuffers,
    command_tx: &OwnCommands,
) -> Result<(PlaybackPreparedTrack, StreamDecodeParams), PlaybackError> {
    let resolved = records.track_audio(track_id).await?;
    // The incoming track's files are known: release the outgoing tracks'
    // buffers now, before this track's fills open files, keeping any file the
    // new track also plays. Playback then holds the files of the playing
    // track and of one preloaded track, and no more.
    let incoming_files: HashSet<&str> =
        resolved.segments.iter().map(|segment| segment.file_id.as_str()).collect();
    file_buffers.release_retired(&incoming_files);
    let lease = file_buffers.lease().await?;
    let mut prepared_segments = Vec::with_capacity(resolved.segments.len());
    // The fresh buffers, each with the file its fill reads.
    let mut fresh = Vec::new();
    for segment in &resolved.segments {
        // A cached buffer's fill still serves demand, unless a read failed for
        // good: buffers are cancelled only when they leave the cache (`release`
        // / `cancel_all`), and a fresh one has its fill started below before
        // this returns. One whose read failed gives its place to a fresh one,
        // which reads the file again.
        let cached = file_buffers.cached.get(&segment.file_id);
        let buffer = match cached.filter(|cached| cached.failure().is_none()) {
            Some(cached) => {
                info!("Reusing cached file buffer");
                cached.clone()
            }
            None => {
                let buffer = create_sparse_buffer(segment.file_size);
                file_buffers.cached.insert(segment.file_id.clone(), buffer.clone());
                fresh.push((segment.file, buffer.clone()));
                buffer
            }
        };
        prepared_segments.push(PreparedAudioSegment::of(segment, buffer));
    }

    let prepared = finalize_playback_track(track_id.to_string(), &resolved, prepared_segments);
    let decode = prepared.decode_from(start);
    let is_ape = resolved.content_type == bae_util::content_type::ContentType::Ape;
    for (file, buffer) in fresh {
        let reader = Box::new(bae_track_audio::data_source::CovenFileReader::for_playback(
            std::sync::Arc::new(records.clone()),
            file,
            file_buffers.arbiter.clone(),
            decode.first_read_byte(buffer.id()),
            is_ape,
            diagnostics.clone(),
            lease.clone(),
        ));
        let fill = reader.start_reading(
            buffer.clone(),
            playback_fill_error_handler(command_tx.clone(), buffer.id()),
        );
        #[cfg(any(test, feature = "test-utils"))]
        file_buffers.fills.push(fill);
        #[cfg(not(any(test, feature = "test-utils")))]
        drop(fill);
    }
    Ok((prepared, decode))
}

/// The playback shape of a fill-error handler: a failed byte fill reports itself
/// to the command loop, naming the buffer it failed on. The loop is the only
/// place that knows whether that buffer feeds the current track or a preloaded
/// next, which is what decides whether the failure halts playback. (The fill
/// has already failed the buffer with the same error, unblocking the decoder.)
fn playback_fill_error_handler(
    command_tx: OwnCommands,
    buffer_id: u64,
) -> bae_track_audio::data_source::FillErrorHandler {
    Box::new(move |error| {
        dispatch_command(&command_tx, PlaybackCommand::ReadFailed { buffer_id, error });
    })
}

#[cfg(test)]
#[path = "file_buffers_tests.rs"]
mod tests;
