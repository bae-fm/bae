//! The signal-extraction service: one pass over a candidate's files that
//! streams whole [`Signals`] snapshots to the run it feeds (through an
//! [`ExtractionWatch`]) and to the import event bus.
//!
//! Everything that needs no OCR is read first. A run that answers a folder
//! whose pictures bae has not read ends there and says they are unread, so that
//! a match shows without waiting for them; the check of that answer reads them.
//! Where pictures are read, they are read several at a time and taken in their
//! order, a snapshot per image, and the barcode and text signals settle at the
//! end.
//!
//! An extraction that cannot gather its inputs, or that panics, sends one
//! snapshot that fails every signal, so its run ends as bae's own error
//! instead of waiting. A replaced extraction sends nothing more.

use super::analyzer::ArtworkAnalyzer;
use super::fast_pass::{gather_non_ocr_sources, ArtworkImage, FastPass};
use super::pool::Pool;
use super::release::{resolve_release_artwork, resolve_release_identity};
use crate::file_tag_snapshot::FileTagFact;
use crate::left_out::FolderInputs;
use crate::scan_counts::ScansRunningWatch;
use crate::IdentifyRunId;
use crate::{CandidateRuntime, CandidateWork, ImportEvent, ImportEventBus};
use bae_catalogs::{AudioOrigin, InternalFailure};
use bae_identify::signals::{
    ArtworkScan, AudioFacts, BarcodeSignal, DiscIdSignal, PaneSignals, Signals, SourcedValue,
    TextSignal,
};
use bae_util::session_cache::SessionCache;
use pictures::{awaited_reader, out_of_reach, CheckReading, PictureClues};
use std::sync::Arc;
use stream::stream_extraction;
use tokio::sync::{watch, Semaphore};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, info};

mod image_reads;
mod pictures;
mod stream;
use image_reads::hold_back_during_scans;
pub(crate) use image_reads::IMAGES_IN_FLIGHT;
pub use pictures::Pictures;

/// Where a candidate's signals come from: a folder on disk, or an existing
/// library release being re-identified.
#[derive(Debug, Clone)]
pub enum ExtractionSource {
    Candidate { candidate: crate::folder_scanner::FolderCandidate },
    Release { release_id: String },
}

/// One snapshot of a candidate's signals, with the audio they were read
/// beside and where the artwork pass that produced them had got to.
#[derive(Debug, Clone)]
pub struct SignalsSnapshot {
    pub signals: Signals,
    pub audio: AudioFacts,
    pub artwork: ArtworkScan,
}

/// The latest snapshot of the extraction feeding a run, from the extraction
/// service that started it; closed once the extraction is over.
pub struct ExtractionWatch(watch::Receiver<Option<SignalsSnapshot>>);

impl ExtractionWatch {
    /// The latest snapshot, `None` before the first; the value seen from
    /// here on.
    pub fn snapshot(&mut self) -> Option<SignalsSnapshot> {
        self.0.borrow_and_update().clone()
    }

    /// Wait until a snapshot newer than the one last seen is sent; an error
    /// once the extraction is over.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.0.changed().await
    }

    /// Wait until the latest snapshot satisfies `done`; an error once the
    /// extraction is over.
    #[cfg(test)]
    pub(crate) async fn wait_for(
        &mut self,
        done: impl FnMut(&Option<SignalsSnapshot>) -> bool,
    ) -> Result<(), watch::error::RecvError> {
        self.0.wait_for(done).await.map(drop)
    }

    /// A watch over `snapshots`, for a test that feeds a run its snapshots
    /// itself.
    #[cfg(test)]
    pub(crate) fn of_test_channel(snapshots: watch::Receiver<Option<SignalsSnapshot>>) -> Self {
        Self(snapshots)
    }
}

/// The signal-extraction service.
#[derive(Clone)]
pub struct ExtractionService {
    inner: Arc<ExtractionServiceInner>,
}

struct ExtractionServiceInner {
    /// The import service's set, which each extraction runs in: its close
    /// drops the ones under way.
    tasks: bae_diagnostics::OwnedTasks,
    event_tx: ImportEventBus,
    /// The platform's picture reader, once the app has registered it.
    reader: watch::Sender<Option<Arc<dyn ArtworkAnalyzer>>>,
    /// The library a `Release` re-identify reads the release's files from.
    store: bae_store::Store,
    /// The library tables a `Release` re-identify reads the release's sheet
    /// bindings from.
    tables: crate::tables::ImportTables,
    /// The library a `Release` re-identify reads the release's rows from.
    records: bae_records::Records,
    /// The installation's budget of open files, which each pass's reads of
    /// files take their places from.
    files: coven::FileBudget,
    /// Where a panic in a pass is reported as the bug it is.
    diagnostics: bae_diagnostics::Diagnostics,
    /// Each folder's settled reading this session, by the hash of its files,
    /// so a later run over the same files does not read every image again.
    settled: SessionCache<SettledReading>,
    /// The record the bus keeps each candidate in, which holds the
    /// candidate's extraction in flight.
    candidates: CandidateRuntime,
    /// `IMAGES_IN_FLIGHT` permits, one held by each image being read, so
    /// passes running at once share the limit.
    image_reads: Arc<Semaphore>,
}

/// A folder's settled snapshot with what it was read from.
#[derive(Clone)]
struct SettledReading {
    /// The files as the person's decisions had settled them: a sheet bound or
    /// ignored since hashes other discs from the same files.
    files: crate::folder_scanner::CategorizedFiles,
    snapshot: SignalsSnapshot,
}

/// One extraction in flight.
struct RunningExtraction {
    run: IdentifyRunId,
    key: crate::CandidateKey,
    /// Whether this is still the key's current extraction.
    generation: u64,
    snapshots: watch::Sender<Option<SignalsSnapshot>>,
}

struct ExtractionRelease {
    inner: Arc<ExtractionServiceInner>,
    key: crate::CandidateKey,
    generation: u64,
}

impl Drop for ExtractionRelease {
    fn drop(&mut self) {
        // A drop may run during an unwind, where a second panic ends the
        // process: a poisoned lock is reported, not unwrapped.
        if let Err(error) = self.inner.candidates.release_work(
            CandidateWork::Extraction,
            &self.key,
            self.generation,
        ) {
            self.inner.diagnostics.report_bug("release a finished extraction", &error);
        }
    }
}

/// How many folders' settled snapshots a session keeps.
const SETTLED_CAPACITY: usize = 1024;

impl ExtractionService {
    /// Its extractions are tasks of `tasks`, and `candidates` is the runtime
    /// `event_tx` records into.
    pub fn new(
        tasks: bae_diagnostics::OwnedTasks,
        event_tx: ImportEventBus,
        candidates: CandidateRuntime,
        store: bae_store::Store,
        tables: crate::tables::ImportTables,
        records: bae_records::Records,
        files: coven::FileBudget,
        diagnostics: bae_diagnostics::Diagnostics,
    ) -> ExtractionService {
        let inner = Arc::new(ExtractionServiceInner {
            tasks,
            event_tx,
            reader: watch::Sender::new(None),
            store,
            tables,
            records,
            files,
            diagnostics,
            settled: SessionCache::new("Settled folder signals", SETTLED_CAPACITY),
            candidates,
            image_reads: Arc::new(Semaphore::new(IMAGES_IN_FLIGHT)),
        });
        ExtractionService { inner }
    }
}

impl ExtractionService {
    /// Read fewer images at once for as long as `scans` says that a scan of a
    /// watched folder runs.
    pub(crate) fn read_fewer_during(&self, scans: ScansRunningWatch) {
        let started = self.inner.tasks.spawn_supervised(
            "read fewer pictures during a scan",
            hold_back_during_scans(self.inner.image_reads.clone(), scans),
            |_| {},
        );
        // A library that is closing reads no more pictures.
        if let Err(closed) = started {
            debug!("signals: {closed}");
        }
    }

    /// Register the platform's artwork analyzer, once at boot.
    pub fn register_analyzer(&self, analyzer: Arc<dyn ArtworkAnalyzer>) {
        self.inner.reader.send_replace(Some(analyzer));
    }

    /// Whether the app has yet to register its picture reader.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) fn reader_awaited(&self) -> bool {
        self.inner.reader.borrow().is_none()
    }

    /// Start extraction for candidate `key` from `source`, feeding `run`, and
    /// return the watch the run reads its snapshots off. Replaces any
    /// extraction in flight for the key. `pictures` says what a candidate's
    /// extraction does with pictures bae has not read; a library release's
    /// always reads them. Extraction itself calls no provider.
    pub fn start(
        &self,
        run: IdentifyRunId,
        key: crate::CandidateKey,
        source: ExtractionSource,
        pictures: Pictures,
    ) -> ExtractionWatch {
        let inner = self.inner.clone();
        let (snapshots, snapshots_rx) = watch::channel(None);
        self.inner.candidates.start_work(
            CandidateWork::Extraction,
            key.clone(),
            self.inner.tasks.stop_token(),
            move |token, generation| {
                let extraction = RunningExtraction { run, key: key.clone(), generation, snapshots };
                let tasks = inner.tasks.clone();
                let refused = inner.clone();
                // It only reads, so the set's close drops it where it stands.
                // The extraction catches its own panic and fails its signals;
                // one outside that is reported by the set.
                let started = tasks.spawn_supervised(
                    "run a candidate's extraction",
                    run_extraction(inner, extraction, source, pictures, token),
                    |_| {},
                );
                if let Err(closed) = started {
                    debug!("signals: {closed}");
                    refused
                        .candidates
                        .release_work(CandidateWork::Extraction, &key, generation)
                        .expect("candidate work lock poisoned");
                }
            },
        );
        ExtractionWatch(snapshots_rx)
    }

    /// Cancel a candidate's in-flight extraction.
    pub fn cancel(&self, key: &crate::CandidateKey) {
        self.inner.candidates.cancel_work(CandidateWork::Extraction, key);
    }

    /// What ends once `key`'s extraction in flight is cancelled.
    #[cfg(test)]
    pub(crate) fn cancelled_for_test(
        &self,
        key: &crate::CandidateKey,
    ) -> Option<impl std::future::Future<Output = ()> + Send + 'static> {
        self.inner.candidates.work_cancelled_for_test(CandidateWork::Extraction, key)
    }
}

/// Drive extraction for one candidate from its source. One that panics is
/// reported, and fails every signal, as one that cannot gather its inputs
/// does.
async fn run_extraction(
    inner: Arc<ExtractionServiceInner>,
    extraction: RunningExtraction,
    source: ExtractionSource,
    pictures: Pictures,
    token: CancellationToken,
) {
    let _release = ExtractionRelease {
        inner: inner.clone(),
        key: extraction.key.clone(),
        generation: extraction.generation,
    };
    let extracted = bae_util::task_failure::caught(
        "extract a candidate's signals",
        extract(&inner, &extraction, source, pictures, &token),
    )
    .await;
    if let Err(failed) = extracted {
        let failure = InternalFailure::from(inner.diagnostics.panicked(failed));
        emit_aborted_signals(
            &inner,
            &extraction,
            DiscIdSignal::Failed { failure: failure.clone() },
            failure,
        );
    }
}

/// [`run_extraction`]'s work.
async fn extract(
    inner: &Arc<ExtractionServiceInner>,
    extraction: &RunningExtraction,
    source: ExtractionSource,
    pictures: Pictures,
    token: &CancellationToken,
) {
    if token.is_cancelled() {
        return;
    }

    match source {
        ExtractionSource::Candidate { candidate } => {
            let settled = inner
                .settled
                .get_cloned(&candidate.files.content_hash())
                .filter(|settled| settled.files == candidate.files);
            if let Some(settled) = settled {
                debug!(
                    "signals: {} was read before with these files; reusing that reading",
                    extraction.key
                );
                emit_signals(inner, extraction, settled.snapshot);
                return;
            }
            let folders = candidate.source_folders();
            let handed_out = match pictures {
                Pictures::Defer => None,
                Pictures::Check { handed_out } => Some(handed_out),
            };
            // A check of a folder that cannot be reached ends having said
            // nothing, and stays owed.
            if handed_out.is_some() {
                if let Some(why) = out_of_reach(inner, folders.clone()).await {
                    info!("signals: the check of {} can't reach it: {why}", extraction.key);
                    return;
                }
            }
            let volume = match inner.tables.folder_scan_volume(&candidate.watched_folder_path).await
            {
                Ok(volume) => volume,
                Err(error) => {
                    inner.diagnostics.report_failure("read which volume a folder is on", &error);
                    let failure =
                        InternalFailure::logged("reading which volume a folder is on", error);
                    emit_aborted_signals(
                        inner,
                        extraction,
                        DiscIdSignal::Failed { failure: failure.clone() },
                        failure,
                    );
                    return;
                }
            };
            let songs = match stored_songs(inner, &candidate).await {
                Ok(Some(songs)) => songs,
                // The run is of files that are gone. It ends having said
                // nothing, which cancels the identification it feeds.
                Ok(None) => {
                    debug!("signals: {}'s files changed before its run read them", extraction.key);
                    return;
                }
                Err(failure) => {
                    emit_aborted_signals(
                        inner,
                        extraction,
                        DiscIdSignal::Failed { failure: failure.clone() },
                        failure,
                    );
                    return;
                }
            };
            let inputs = Arc::new(FolderInputs::new(inner.diagnostics.clone(), volume));
            let pass_inputs = inputs.clone();
            let files = candidate.files.clone();
            let content_hash = files.content_hash();
            let fast = match run_fast_pass_blocking(&inner.diagnostics, move || {
                gather_non_ocr_sources(
                    &candidate.source_folders(),
                    &candidate.files,
                    &songs,
                    &pass_inputs,
                )
            })
            .await
            {
                Ok(fast) => fast,
                Err(detail) => {
                    if handed_out.is_some() {
                        if let Some(why) = out_of_reach(inner, folders).await {
                            info!(
                                "signals: the check of {} can't reach it: {why}; its reading \
                                 failed: {detail}",
                                extraction.key
                            );
                            return;
                        }
                    }
                    let failure = InternalFailure { detail };
                    emit_aborted_signals(
                        inner,
                        extraction,
                        DiscIdSignal::Failed { failure: failure.clone() },
                        failure,
                    );
                    return;
                }
            };
            let (pictures_read, stored) = match stored_clues(inner, &content_hash).await {
                Ok(read) => read,
                Err(failure) => {
                    emit_aborted_signals(
                        inner,
                        extraction,
                        DiscIdSignal::Failed { failure: failure.clone() },
                        failure,
                    );
                    return;
                }
            };
            let clues = stored
                .filter(|_| !fast.artwork.is_empty())
                .and_then(|stored| PictureClues::of_stored(stored, &fast.artwork));
            let check = handed_out.map(|handed_out| CheckReading::new(handed_out, folders));
            let mut pool = Pool::default();
            for line in fast.lines {
                pool.push(line);
            }
            for catalog in fast.bracket_catalogs {
                pool.push_bracket(catalog);
            }
            let mut barcodes = fast.cue_barcodes;
            let stored_pictures = clues.map(|clues| {
                clues.add_to(&mut barcodes, &mut pool);
                fast.artwork.len() as u32
            });
            // Pictures that bae has read once, and whose reading it no longer
            // has, are read again before the run answers.
            let defer = check.is_none() && !pictures_read && !fast.artwork.is_empty();
            let artwork = if let Some(total) = stored_pictures {
                Artwork::Stored { total }
            } else if defer {
                Artwork::Unread
            } else if fast.artwork.is_empty() {
                Artwork::Absent
            } else {
                let Some(analyzer) = awaited_reader(inner, token).await else {
                    return;
                };
                Artwork::read(analyzer, fast.artwork)
            };
            // A reading that left the pictures for the check is not the
            // folder's, so it is not kept for a later run.
            let files = (!defer).then_some(files);
            stream_extraction(
                inner,
                extraction,
                token,
                files,
                ExtractionInputs {
                    gathered: Gathered {
                        origin: fast.origin,
                        disc_id: fast.disc_id,
                        barcodes,
                        pool,
                        audio: fast.audio,
                        isrcs: fast.isrcs,
                        track_titles: fast.track_titles,
                    },
                    artwork,
                    inputs,
                    check,
                },
            )
            .await;
        }

        // A library release has no folder text; its rip files and artwork come
        // from the library.
        ExtractionSource::Release { release_id } => {
            // The identity and the artwork both take the release's files from
            // this one read.
            let read = match inner.records.find_release_with_files(&release_id).await {
                Ok(Some(release)) => Ok(release),
                Ok(None) => Err("the library holds no such release".to_string()),
                Err(error) => Err(error.to_string()),
            };
            let release = match read {
                Ok(release) => release,
                Err(error) => {
                    let failure =
                        InternalFailure::logged(&format!("reading release {release_id}"), error);
                    emit_aborted_signals(
                        inner,
                        extraction,
                        DiscIdSignal::Failed { failure: failure.clone() },
                        failure,
                    );
                    return;
                }
            };
            let (origin, audio, disc_id) = match resolve_release_identity(
                &inner.tables,
                &inner.records,
                &inner.files,
                &inner.diagnostics,
                &release_id,
                &release,
            )
            .await
            {
                Ok(identity) => {
                    (identity.rip.origin, identity.audio, identity.rip.disc_id.into_signal())
                }
                Err(error) => (
                    AudioOrigin::default(),
                    AudioFacts::default(),
                    DiscIdSignal::Failed {
                        failure: InternalFailure::logged(
                            &format!("resolving release {release_id}"),
                            error,
                        ),
                    },
                ),
            };
            if token.is_cancelled() {
                return;
            }
            let Some(analyzer) = awaited_reader(inner, token).await else {
                return;
            };
            let inputs = Arc::new(FolderInputs::new(inner.diagnostics.clone(), None));
            let images = resolve_release_artwork(&inner.store, &release, &inputs).await;
            let artwork = Artwork::read(
                analyzer,
                images
                    .into_iter()
                    .map(|(name, file)| ArtworkImage::Library { name, file })
                    .collect(),
            );
            stream_extraction(
                inner,
                extraction,
                token,
                None,
                ExtractionInputs {
                    gathered: Gathered {
                        origin,
                        disc_id,
                        barcodes: Vec::new(),
                        pool: Pool::default(),
                        audio,
                        isrcs: Vec::new(),
                        track_titles: Vec::new(),
                    },
                    artwork,
                    inputs,
                    check: None,
                },
            )
            .await;
        }
    }
}

/// Whether the candidate has been answered with its pictures read, and, where
/// it has, the clues stored with that answer.
async fn stored_clues(
    inner: &ExtractionServiceInner,
    content_hash: &str,
) -> Result<(bool, Option<Signals>), InternalFailure> {
    const READING: &str = "reading a folder's stored clues";
    let failed = |error: bae_store::DbError| {
        inner.diagnostics.report_failure("read a folder's stored clues", &error);
        InternalFailure::logged(READING, error)
    };
    if !inner.tables.pictures_read(content_hash).await.map_err(failed)? {
        return Ok((false, None));
    }
    let stored = inner.tables.load_candidate_preparation(content_hash).await.map_err(failed)?;
    Ok((
        true,
        match stored {
            Some(crate::tables::CandidatePreparationRead::Stored(stored)) => {
                stored.preparation.signals
            }
            Some(crate::tables::CandidatePreparationRead::Imported { .. }) | None => None,
        },
    ))
}

/// The tags the scan stored for each of `candidate`'s audio files, in their
/// order, or `None` when the release stored at its key no longer reads the
/// files `candidate` reads: one changed or left since the run was asked for. A
/// scan stores the tags with every release it offers, so one that is missing
/// them is reported as the bug it is.
async fn stored_songs(
    inner: &ExtractionServiceInner,
    candidate: &crate::FolderCandidate,
) -> Result<Option<Vec<FileTagFact>>, InternalFailure> {
    const READING: &str = "reading a folder's stored tags";
    let key = candidate.key();
    let loaded = inner.tables.load_candidate_file_tags(&key).await.map_err(|error| {
        inner.diagnostics.report_failure("read a folder's stored tags", &error);
        InternalFailure::logged(READING, error)
    })?;
    let Some((entry, stored)) = loaded else {
        return Ok(None);
    };
    // Each file's name and version, not its role: a decision about a CUE sheet
    // changes roles and no file.
    let versions = |files: &crate::folder_scanner::CategorizedFiles| {
        files
            .files
            .iter()
            .map(|entry| (entry.file.relative_path.clone(), entry.file.version.clone()))
            .collect::<Vec<_>>()
    };
    if versions(&entry.candidate.files) != versions(&candidate.files) {
        return Ok(None);
    }
    let stored = stored.unwrap_or_default();
    candidate
        .files
        .audio()
        .map(|file| {
            stored
                .iter()
                .find(|fact| fact.observation.relative_path == file.relative_path)
                .cloned()
                .ok_or_else(|| {
                    let missing = format!("the scan of {key} stored no tags of an audio file");
                    inner.diagnostics.report_bug(
                        "read a folder's stored tags",
                        &bae_diagnostics::LocalDetail(format_args!(
                            "{missing}: {}",
                            file.relative_path
                        )),
                    );
                    InternalFailure::logged(READING, missing)
                })
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// The fast pass, or why it panicked or the folder's audio facts do not
/// read.
async fn run_fast_pass_blocking<F>(
    diagnostics: &bae_diagnostics::Diagnostics,
    task: F,
) -> Result<FastPass, String>
where
    F: FnOnce() -> Result<FastPass, crate::ImportError> + Send + 'static,
{
    let pass = diagnostics
        .blocking("read a folder's signals", task)
        .await
        .map_err(|failed| failed.to_string())?;
    pass.map_err(|error| {
        error!("signals: the folder's audio cannot be read: {error}; aborting extraction");
        error.to_string()
    })
}

/// What the pass has gathered so far, which every snapshot is built from.
/// Barcodes are the CUE's first, then each image's.
struct Gathered {
    origin: AudioOrigin,
    disc_id: DiscIdSignal,
    barcodes: Vec<SourcedValue>,
    pool: Pool,
    audio: AudioFacts,
    isrcs: Vec<String>,
    track_titles: Vec<String>,
}

/// What the streaming pass consumes: what is already gathered, and the
/// artwork that adds to it.
struct ExtractionInputs {
    gathered: Gathered,
    artwork: Artwork,
    /// The reads of the inputs, which what was gathered came from and the
    /// artwork is read through. A reading that left one out is not kept, so
    /// the next run reads that input again.
    inputs: Arc<FolderInputs>,
    /// Set for the check of an answer.
    check: Option<CheckReading>,
}

/// What the pass does with the candidate's artwork.
enum Artwork {
    /// No images.
    Absent,
    /// Images left for the check of the run's answer.
    Unread,
    /// Images read before, whose clues are gathered already.
    Stored {
        total: u32,
    },
    Read(ArtworkPass),
}

impl Artwork {
    /// The pass over `images` with `analyzer`.
    fn read(analyzer: Arc<dyn ArtworkAnalyzer>, images: Vec<ArtworkImage>) -> Self {
        if images.is_empty() {
            return Artwork::Absent;
        }
        Artwork::Read(ArtworkPass { analyzer, images })
    }
}

/// The images to read and the analyzer that reads them.
struct ArtworkPass {
    analyzer: Arc<dyn ArtworkAnalyzer>,
    /// Never empty.
    images: Vec<ArtworkImage>,
}

/// Send one snapshot with every signal failed, for an extraction that could
/// not gather its inputs, so its run ends as an error. The audio could
/// not be read either, so it is none.
fn emit_aborted_signals(
    inner: &ExtractionServiceInner,
    extraction: &RunningExtraction,
    disc_id: DiscIdSignal,
    failure: InternalFailure,
) {
    emit_signals(
        inner,
        extraction,
        SignalsSnapshot {
            signals: Signals {
                pane: PaneSignals {
                    origin: AudioOrigin::default(),
                    disc_id,
                    barcode: BarcodeSignal::Failed { failure: failure.clone() },
                    text: TextSignal::Failed { failure: failure.clone() },
                    isrcs: Vec::new(),
                    track_titles: Vec::new(),
                },
                text_pool: Vec::new(),
            },
            audio: AudioFacts::default(),
            artwork: ArtworkScan::Failed { failure },
        },
    );
}

/// Send a snapshot to the run's watch and the bus while the extraction is
/// still its key's current one, so a successor starting mid-pass never sees a
/// stale snapshot after its own.
fn emit_signals(
    inner: &ExtractionServiceInner,
    extraction: &RunningExtraction,
    snapshot: SignalsSnapshot,
) {
    let key = &extraction.key;
    let sent = inner.candidates.while_work_current(
        CandidateWork::Extraction,
        key,
        extraction.generation,
        || {
            let signals = snapshot.signals.clone();
            let artwork = snapshot.artwork.clone();
            extraction.snapshots.send_replace(Some(snapshot));
            inner.event_tx.send(ImportEvent::SignalsUpdated {
                candidate_key: key.clone(),
                run: extraction.run,
                signals,
                artwork,
            });
        },
    );
    if sent.is_none() {
        debug!("signals: {key} extraction was replaced; its snapshot is not sent");
    }
}

#[cfg(test)]
#[path = "service_tests.rs"]
mod tests;
