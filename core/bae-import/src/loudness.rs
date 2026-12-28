//! Loudness measurement for an import's tracks.
//!
//! Decodes each track's sample window on a blocking thread, streams it through
//! an EBU R128 meter, and reports the per-track loudness/true-peak plus the
//! album aggregate. Progress ticks ride the import event channel passed in by
//! the service, so the analyzer needs no reference back to it.

pub mod meter;

use crate::release_editor::save_measurements::SaveMeasurement;
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use tracing::{debug, warn};

use crate::types::TrackFile;
use bae_audio::sparse_buffer::SharedSparseBuffer;
use bae_track_audio::data_source::LocalReader;
use bae_track_audio::track_sources::{run_tracks_over_sources, SourceStream};
use bae_track_audio::{SegmentDecodeParams, StreamDecodeParams};

/// The album loudness/peak and the scrub points the decodes gave.
pub(crate) struct LoudnessResult {
    pub album_loudness_lufs: Option<f64>,
    pub album_peak_linear: Option<f64>,
    /// The frames a scrub starts its decode at, for every segment whose file
    /// is a FLAC the demuxer can only binary-search or an MP3.
    pub scrub_points: Vec<bae_records::DbScrubPoints>,
}

/// One track's decode outcome from the blocking measure task.
/// One track's measurement, as its failure names it.
const MEASURE_TRACK: &str = "measure a track's loudness";

enum TrackOutcome {
    /// The source was read through: the measurement (absent when
    /// unmeasured/silent/failed), the broken-decode reason (absent when the
    /// decode produced enough of the expected window to be usable), and the
    /// scrub points its segments gave.
    Decoded {
        measured: Option<(ebur128::EbuR128, f64, f64)>,
        broken: Option<String>,
        scrub_points: Vec<bae_records::DbScrubPoints>,
    },
    /// A read of the source failed, so the decode never saw the track's bytes.
    /// Says nothing about the audio.
    Unreadable(bae_audio::sparse_buffer::SourceReadError),
    /// A read of the source panicked: a bug, already reported. What the
    /// decode got is not known, so the track is neither measured nor judged.
    ReadPanicked(bae_util::task_failure::Bug),
}

/// Where one loudness pass reports its scan: the candidate row's phase percent,
/// like every other running phase. Tracks measured at once all advance one
/// shared frame count. The decode calls in every ~0.1s of audio, but the
/// percent is only sent when its whole number rises, so the row's retained
/// snapshot rebuilds at most a hundred times over the pass instead of once per
/// call, and never moves backward when tracks finish out of order.
#[derive(Clone)]
struct LoudnessProgress {
    /// Who hears the pass's percent; `None` for a pass nothing shows.
    report: Option<ProgressReport>,
    /// Expected frames across the whole candidate, absent when any track's
    /// frame count cannot be established; the bar is then indeterminate.
    scan_total_frames: Option<u64>,
    /// Frames measured (or skipped) so far across every track.
    frames_done: Arc<AtomicU64>,
    /// The highest percent sent so far, held while a higher one is sent so
    /// tracks finishing on several threads cannot send percents out of order.
    last_percent: Arc<std::sync::Mutex<u8>>,
}

/// Who hears a loudness pass's percent.
#[derive(Clone)]
enum ProgressReport {
    /// The candidate row of the import that runs the pass.
    Import {
        event_tx: crate::ImportEventBus,
        candidate_key: crate::CandidateKey,
        release_id: String,
        import_id: String,
    },
    /// The release save that runs the pass, whose measurement is told the
    /// share of the audio measured as its whole percent rises.
    Save(Arc<SaveMeasurement>),
}

impl LoudnessProgress {
    fn new(
        event_tx: &crate::ImportEventBus,
        candidate_key: &crate::CandidateKey,
        release_id: &str,
        import_id: &str,
        scan_total_frames: Option<u64>,
    ) -> Self {
        let report = ProgressReport::Import {
            event_tx: event_tx.clone(),
            candidate_key: candidate_key.clone(),
            release_id: release_id.to_string(),
            import_id: import_id.to_string(),
        };
        Self { report: Some(report), ..Self::unreported(scan_total_frames) }
    }

    /// The progress of a release save's pass, whose share `measurement` is
    /// told.
    fn of_save(measurement: Arc<SaveMeasurement>, scan_total_frames: Option<u64>) -> Self {
        Self {
            report: Some(ProgressReport::Save(measurement)),
            ..Self::unreported(scan_total_frames)
        }
    }

    /// The progress of a pass nothing shows.
    fn unreported(scan_total_frames: Option<u64>) -> Self {
        Self {
            report: None,
            scan_total_frames,
            frames_done: Arc::new(AtomicU64::new(0)),
            last_percent: Arc::new(std::sync::Mutex::new(0)),
        }
    }

    fn report_initial(&self) {
        self.send(self.scan_total_frames.is_some_and(|total| total > 0).then_some(0));
    }

    /// Count `frames` more of the scan as done and report where it stands.
    /// Nothing is reported when the bar is indeterminate.
    fn advance(&self, frames: u64) {
        let Some(total) = self.scan_total_frames else {
            return;
        };
        let done = self.frames_done.fetch_add(frames, Ordering::Relaxed) + frames;
        let Some(fraction) = progress_fraction(done, Some(total)) else {
            return;
        };
        let percent = (fraction * 100.0).round().clamp(0.0, 100.0) as u8;
        let mut last_percent = self.last_percent.lock().expect("loudness progress mutex poisoned");
        if *last_percent >= percent {
            return;
        }
        *last_percent = percent;
        self.send(Some(percent));
    }

    fn send(&self, percent: Option<u8>) {
        match &self.report {
            None => {}
            Some(ProgressReport::Import { event_tx, candidate_key, release_id, import_id }) => {
                event_tx.send(crate::ImportEvent::ImportProgress {
                    candidate_key: candidate_key.clone(),
                    progress: crate::types::ImportProgress::Progress {
                        id: release_id.clone(),
                        percent,
                        phase: crate::types::ImportPhase::MeasuringLoudness,
                        import_id: import_id.clone(),
                    },
                });
            }
            Some(ProgressReport::Save(measurement)) => {
                if let Some(percent) = percent {
                    measurement.measured(f64::from(percent) / 100.0);
                }
            }
        }
    }
}

/// The meter and the format-derived constants it needs, set together once the
/// decode probes the format. Held as one `Option` so "no format yet" is a single
/// absence, not several fields each separately nullable.
struct MeterState {
    meter: meter::LoudnessMeter,
    channels: u32,
    /// Emit a progress tick once this many frames have been measured since the
    /// last one (~0.1s of audio), so the bar creeps without an event per frame.
    emit_every_frames: u64,
}

/// Streams one track's decode into a [`meter::LoudnessMeter`], reporting
/// the pass's progress as it advances, throttled to ~0.1s of audio per report.
/// A failed `add_chunk` is recorded and the meter dropped (later chunks are
/// ignored); `into_result` surfaces the failure to the caller.
struct LoudnessProgressSink {
    state: Option<MeterState>,
    error: Option<String>,
    /// This track's total frame count, used for decode verification and as its
    /// share of overall progress. `None` when neither the sample window nor a
    /// track duration is known; that makes overall progress indeterminate.
    total_frames: Option<u64>,
    done_frames: u64,
    /// This track's frames already counted into the pass's progress.
    reported_frames: u64,
    /// Fatal FFmpeg errors reported by the decoder after the stream ends (0 for a
    /// clean decode). Accumulated across every segment; a non-zero count flags
    /// the track as broken for import decode-verify.
    decode_error_count: u32,
    /// Invalid compressed packets the verifying decode discarded while
    /// continuing through the stream. They are acceptable only when the frame
    /// count proves the requested window was substantially decoded.
    discarded_packet_count: u32,
    frames_since_emit: u64,
    progress: LoudnessProgress,
    /// One entry per segment decoded so far, in order: the taker of its scrub
    /// points, when its file needs them.
    scrub_point_takers: Vec<Option<bae_track_audio::scrub_points::ScrubPointTaker>>,
}

impl LoudnessProgressSink {
    fn new(total_frames: Option<u64>, progress: LoudnessProgress) -> Self {
        Self {
            state: None,
            error: None,
            total_frames,
            done_frames: 0,
            reported_frames: 0,
            decode_error_count: 0,
            discarded_packet_count: 0,
            frames_since_emit: 0,
            progress,
            scrub_point_takers: Vec::new(),
        }
    }

    /// Each decoded segment's scrub points, in decode order: `None` for a
    /// segment whose file needs none.
    fn take_scrub_points(&mut self) -> Vec<Option<Vec<bae_types::track_audio::ScrubPoint>>> {
        std::mem::take(&mut self.scrub_point_takers)
            .into_iter()
            .map(|taker| taker.map(bae_track_audio::scrub_points::ScrubPointTaker::finish))
            .collect()
    }

    /// Count this track's newly measured frames, capped at its expected total,
    /// into the pass's progress. Without that total the bar is indeterminate
    /// and nothing is counted.
    fn emit(&mut self) {
        let Some(total) = self.total_frames else {
            return;
        };
        let counted = self.done_frames.min(total);
        let newly = counted.saturating_sub(self.reported_frames);
        self.reported_frames = counted;
        self.progress.advance(newly);
    }

    /// Count the rest of this track's expected frames as done, however much of
    /// it the decode produced.
    fn finish_progress(&mut self) {
        if let Some(total) = self.total_frames {
            let rest = total.saturating_sub(self.reported_frames);
            self.reported_frames = total;
            self.progress.advance(rest);
        }
    }

    /// Why this track's decode looks broken, if it does: a fatal FFmpeg error, or
    /// output frames far short of the expected window (a valid header over a
    /// truncated body — the decode stops early). Invalid packets are acceptable
    /// only when the decoded frame count proves the window is substantially
    /// complete.
    fn broken_reason(&self) -> Option<String> {
        if self.decode_error_count > 0 {
            return Some(format!("{} fatal decode error(s)", self.decode_error_count));
        }
        // A duration-derived `total_frames` (a whole-file / last track with no
        // end_sample) is approximate, hence the 5% slack: a truncated body decodes
        // a fraction of its window, far past that, while boundary rounding on the
        // expected count stays well under it.
        if let Some(total) = self.total_frames {
            let complete_floor = total - total / 20;
            if total > 0 && self.done_frames < complete_floor {
                return Some(format!(
                    "decoded {} of {} expected frames (truncated body)",
                    self.done_frames, total
                ));
            }
        } else if self.discarded_packet_count > 0 {
            return Some(format!(
                "{} invalid packet(s) with no expected frame count",
                self.discarded_packet_count
            ));
        }
        None
    }

    /// Finish the meter, surfacing any stored decode/measure failure.
    fn into_result(self) -> Result<(ebur128::EbuR128, Option<meter::TrackLoudness>), String> {
        if let Some(e) = self.error {
            return Err(e);
        }
        let state = self.state.ok_or_else(|| "decode produced no audio format".to_string())?;
        state.meter.finish()
    }
}

fn progress_fraction(frames_done: u64, total_frames: Option<u64>) -> Option<f32> {
    total_frames.and_then(|total| (total > 0).then(|| frames_done.min(total) as f32 / total as f32))
}

impl bae_audio::DecodedSink for LoudnessProgressSink {
    fn on_format(&mut self, sample_rate: u32, channels: u32) {
        match meter::LoudnessMeter::new(channels, sample_rate) {
            Ok(meter) => {
                self.state = Some(MeterState {
                    meter,
                    channels,
                    emit_every_frames: (sample_rate as u64 / 10).max(1),
                })
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn add_decode_error_count(&mut self, count: u32) {
        self.decode_error_count = self.decode_error_count.saturating_add(count);
    }

    fn add_discarded_packet_count(&mut self, count: u32) {
        self.discarded_packet_count = self.discarded_packet_count.saturating_add(count);
    }

    fn on_stream(&mut self, stream: &bae_audio::DecodedStream) {
        self.scrub_point_takers
            .push(bae_track_audio::scrub_points::ScrubPointTaker::for_stream(stream));
    }

    fn on_packet(&mut self, packet: bae_audio::DecodedPacket) {
        if let Some(Some(taker)) = self.scrub_point_takers.last_mut() {
            taker.observe(packet);
        }
    }

    fn on_samples(&mut self, samples: &[i32]) {
        // No meter: either creation failed (`error` is set and surfaced by
        // `into_result`) or a prior chunk failed and dropped it. Either way this
        // track is already accounted for; stop feeding.
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let channels = state.channels;
        let emit_every_frames = state.emit_every_frames;
        if let Err(e) = state.meter.add_chunk(samples) {
            self.error = Some(e);
            self.state = None;
            return;
        }
        let frames = (samples.len() / channels.max(1) as usize) as u64;
        self.done_frames += frames;
        self.frames_since_emit += frames;
        if self.frames_since_emit >= emit_every_frames {
            self.frames_since_emit = 0;
            self.emit();
        }
    }
}

/// One track the pass measures: where its audio lives and how many frames it
/// is expected to yield.
struct MeasuredTrack {
    /// Its index in the pass's track list.
    index: usize,
    title: String,
    /// Frames in its window: the sample window when known, else duration ×
    /// sample rate. With neither, the whole bar is indeterminate.
    total_frames: Option<u64>,
    /// Its segments in play order.
    segments: Vec<bae_records::DbAudioSegment>,
    /// Whether the demuxer may jump to a segment's recorded start byte (not
    /// APE, which sample-seeks its index).
    byte_seekable: bool,
}

/// Decode and meter one track's segments from their open streams, counting
/// its frames into the pass's progress as they are measured. A read that
/// panics fails the track as a read that panicked.
fn measure_track(
    track: &MeasuredTrack,
    streams: &HashMap<String, SharedSparseBuffer>,
    progress: LoudnessProgress,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> TrackOutcome {
    let mut sink = LoudnessProgressSink::new(track.total_frames, progress);
    let decoded = decode_track(track, streams, &mut sink);
    sink.finish_progress();
    match decoded {
        Err(DecodeStop::Unreadable(error)) => TrackOutcome::Unreadable(error),
        Err(DecodeStop::ReadPanicked(bug)) => TrackOutcome::ReadPanicked(diagnostics.panicked(bug)),
        Err(DecodeStop::Failed(reason)) => {
            TrackOutcome::Decoded { measured: None, broken: Some(reason), scrub_points: Vec::new() }
        }
        Ok(scrub_points) => {
            let (measured, broken) = settle_sink(sink, track.index);
            TrackOutcome::Decoded { measured, broken, scrub_points }
        }
    }
}

/// What a track's decode, fully fed to `sink`, measured and whether it looks
/// broken. A decode that fails outright is broken, but so is one that returns
/// Ok over fatal errors or a truncated body (`broken_reason` reads the error
/// count and frame shortfall the sink captured), and so is one whose meter
/// failed: a failed measurement is not a silent track, so the import fails
/// rather than store the track as having no loudness.
fn settle_sink(
    sink: LoudnessProgressSink,
    track_index: usize,
) -> (Option<(ebur128::EbuR128, f64, f64)>, Option<String>) {
    let broken = sink.broken_reason();
    match sink.into_result() {
        Ok((meter, Some(m))) => (Some((meter, m.loudness_lufs, m.peak_linear)), broken),
        Ok((_, None)) => {
            debug!(
                "loudness: track {} has no usable loudness (silent); unmeasured",
                track_index + 1
            );
            (None, broken)
        }
        Err(e) => {
            let measure_failure = format!("loudness measurement failed: {e}");
            let reason = match broken {
                Some(decode) => format!("{decode}; {measure_failure}"),
                None => measure_failure,
            };
            (None, Some(reason))
        }
    }
}

/// Why a track's decode could not go on.
enum DecodeStop {
    /// A read of the source failed.
    Unreadable(bae_audio::sparse_buffer::SourceReadError),
    /// A read of the source panicked.
    ReadPanicked(bae_util::task_failure::Bug),
    /// The decode itself failed, for the reason given.
    Failed(String),
}

/// Stream every segment of `track` through `sink`, seeking each the way
/// playback does, and return the scrub points the segments' decodes gave.
fn decode_track(
    track: &MeasuredTrack,
    streams: &HashMap<String, SharedSparseBuffer>,
    sink: &mut LoudnessProgressSink,
) -> Result<Vec<bae_records::DbScrubPoints>, DecodeStop> {
    let segments = track
        .segments
        .iter()
        .map(|segment| {
            let buffer = streams
                .get(&segment.file_id)
                .expect("every segment's file is open for its track")
                .clone();
            SegmentDecodeParams::new(buffer, segment.span(), 0)
        })
        .collect();
    let decode = StreamDecodeParams::new(segments, track.byte_seekable, 0, 0);
    let never_cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    match decode.verify_to_sink(sink, never_cancelled) {
        Ok(()) => {
            let per_segment = sink.take_scrub_points();
            if per_segment.len() != track.segments.len() {
                warn!(
                    "loudness: track {} decoded {} streams for {} segments; storing no scrub points",
                    track.index + 1,
                    per_segment.len(),
                    track.segments.len()
                );
                return Ok(Vec::new());
            }
            // A segment whose file needs no points, or got none (an MP3
            // shorter than their spacing), stores no row.
            Ok(track
                .segments
                .iter()
                .zip(per_segment)
                .filter_map(|(segment, points)| {
                    let points = points.filter(|points| !points.is_empty())?;
                    Some(bae_records::DbScrubPoints {
                        audio_segment_id: segment.id.clone(),
                        points,
                    })
                })
                .collect())
        }
        Err(bae_audio::DecodeError::SourceRead(error)) => Err(DecodeStop::Unreadable(error)),
        Err(bae_audio::DecodeError::ReadPanicked(failed)) => Err(DecodeStop::ReadPanicked(failed)),
        Err(e) => {
            warn!(
                "loudness: decode failed for track {}: {e}; track stays unmeasured",
                track.index + 1
            );
            Err(DecodeStop::Failed(format!("decode failed: {e}")))
        }
    }
}

/// Measure each track's loudness + true peak and the album's combined loudness,
/// attaching the per-track measurements to `audio_formats` and returning the
/// album-level `(loudness_lufs, peak_linear)`.
///
/// Up to `parallelism` tracks are decoded and metered at once, each on a
/// blocking thread (FFmpeg decode is blocking CPU work). A source file is open
/// only while tracks reading it run (see [`run_tracks_over_sources`]): tracks
/// of one CUE image share its stream, each through its own reader, and the fill
/// keeps a window ahead of each decode and evicts behind them. The pass takes
/// its places of `files`, the budget of open files, in one wait, and keeps no
/// more source files open than it has places, however many tracks there are.
/// A track whose audio is in more files than the budget has fails the pass with
/// [`crate::ImportError::TooManyFilesAtOnce`] before any file opens.
///
/// A track that is too quiet to have a usable loudness keeps NULL loudness/peak
/// and still imports. A track whose meter fails is broken like one whose decode
/// fails, and so is the album's combined loudness failing: the import fails
/// rather than store a failed measurement as silence.
///
/// The full decode doubles as verification: a track whose decode stops, reports
/// a fatal error, or gives output frames far short of the expected window (a
/// truncated body under a valid header) would import and then fail at play
/// time. Each such track is logged, and the pass fails the import with
/// [`crate::ImportError::DecodeVerification`] naming every one, before
/// anything is committed.
///
/// A source that can't be read is neither: the pass stops admitting tracks at
/// the first read failure and fails the import with
/// [`crate::ImportError::SourceRead`] carrying the read's own error.
/// Nothing has been committed yet, so importing again once the source is
/// readable is the whole remedy; carrying on would commit tracks that were
/// never measured or verified. A measurement that panics, or a read of its
/// source that does, fails the import the same way, reported to
/// `diagnostics`: what the panicking code got wrong is not known, so nothing
/// it measured is committed.
pub(super) async fn measure_loudness(
    event_tx: &crate::ImportEventBus,
    files: &coven::FileBudget,
    parallelism: NonZeroUsize,
    audio_formats: &mut [bae_records::DbAudioFormat],
    audio_segments: &[bae_records::DbAudioSegment],
    file_ids: &HashMap<PathBuf, String>,
    source_file_sizes: &HashMap<PathBuf, u64>,
    tracks_to_files: &[TrackFile],
    candidate_key: &crate::CandidateKey,
    release_id: &str,
    import_id: &str,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<LoudnessResult, crate::ImportError> {
    // Every source's validated size is established before any is opened, so a
    // missing size fails the pass before a single file is read.
    let mut sources: HashMap<String, (PathBuf, u64)> = HashMap::new();
    for (path, file_id) in file_ids {
        let size = *source_file_sizes.get(path).ok_or_else(|| crate::ImportError::Internal {
            detail: format!("validated source size is missing for {}", path.display()),
        })?;
        sources.insert(file_id.clone(), (path.clone(), size));
    }
    let tracks: Vec<&bae_records::DbTrack> =
        tracks_to_files.iter().map(|track| &track.db_track).collect();
    measure_tracks(
        files,
        parallelism,
        audio_formats,
        audio_segments,
        &tracks,
        |file_id| sources.contains_key(file_id),
        |file_id: String, lease: coven::FileLease| {
            let (path, size) = sources[&file_id].clone();
            let diagnostics = diagnostics.clone();
            async move { open_source_stream(path, size, lease, diagnostics).await }
        },
        |total| LoudnessProgress::new(event_tx, candidate_key, release_id, import_id, total),
        diagnostics,
    )
    .await
}

/// Measure each of `tracks`, whose formats are `audio_formats` and whose
/// segments are among `audio_segments` (all index-aligned), as
/// [`measure_loudness`] says, reading each file `readable` says the pass
/// has a source for through the stream `open` starts, and reporting the
/// pass's percent as the progress `progress` makes of the frames it expects
/// does. The pass names each track by its title, and counts the frames it
/// expects of a track whose segments don't say from its length. A track
/// reading a file the pass has no source for stays unmeasured.
async fn measure_tracks<Opening>(
    files: &coven::FileBudget,
    parallelism: NonZeroUsize,
    audio_formats: &mut [bae_records::DbAudioFormat],
    audio_segments: &[bae_records::DbAudioSegment],
    tracks: &[&bae_records::DbTrack],
    readable: impl Fn(&str) -> bool,
    open: impl Fn(String, coven::FileLease) -> Opening,
    progress: impl FnOnce(Option<u64>) -> LoudnessProgress,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<LoudnessResult, crate::ImportError>
where
    Opening: std::future::Future<Output = SourceStream> + Send,
{
    // Each track's segments in play order. `audio_formats` and
    // `tracks` are index-aligned (the formats are built from the same
    // tracks), so an index keys all three.
    let track_segments: Vec<Vec<&bae_records::DbAudioSegment>> = audio_formats
        .iter()
        .map(|audio_format| {
            let mut segments: Vec<_> = audio_segments
                .iter()
                .filter(|segment| segment.audio_format_id == audio_format.id)
                .collect();
            segments.sort_by_key(|segment| segment.segment_index);
            segments
        })
        .collect();

    // The bar uses actual frame work rather than equal track slices: a candidate
    // is determinate only when every track provides a usable sample-window or
    // duration denominator.
    let track_total_frames: Vec<Option<u64>> = audio_formats
        .iter()
        .zip(tracks)
        .zip(&track_segments)
        .map(|((audio_format, track), segments)| {
            let sample_rate = u64::from(audio_format.sample_rate.get());
            segments
                .iter()
                .try_fold(0u64, |total, segment| {
                    segment
                        .end_sample
                        .map(|end| total.saturating_add(end.saturating_sub(segment.start_sample)))
                })
                .or_else(|| {
                    let ms = track.duration_ms;
                    (ms > 0 && sample_rate > 0).then(|| ms * sample_rate / 1000)
                })
        })
        .collect();
    let scan_total_frames =
        track_total_frames.iter().copied().try_fold(0u64, |total, track_total| {
            track_total.map(|frames| total.saturating_add(frames))
        });
    let progress = progress(scan_total_frames);
    progress.report_initial();

    // A track with no segments, or one reading a file the pass holds no
    // source for, stays unmeasured; its frames count as done.
    let mut measured_tracks = Vec::new();
    for (index, segments) in track_segments.iter().enumerate() {
        if segments.is_empty() {
            warn!(
                "loudness: audio format {} has no segments; track stays unmeasured",
                audio_formats[index].id
            );
            progress.advance(track_total_frames[index].unwrap_or(0));
            continue;
        }
        if let Some(segment) = segments.iter().find(|segment| !readable(&segment.file_id)) {
            warn!(
                "loudness: cannot read segment source file {} for track {}; track stays unmeasured",
                segment.file_id,
                index + 1
            );
            progress.advance(track_total_frames[index].unwrap_or(0));
            continue;
        }
        measured_tracks.push(MeasuredTrack {
            index,
            title: tracks[index].title.clone(),
            total_frames: track_total_frames[index],
            segments: segments.iter().map(|segment| (*segment).clone()).collect(),
            byte_seekable: bae_audio::byte_jump_keeps_place(&audio_formats[index].content_type),
        });
    }

    let outcomes = run_tracks_over_sources(
        measured_tracks,
        files,
        parallelism,
        |track: &MeasuredTrack| {
            track.segments.iter().map(|segment| segment.file_id.clone()).collect()
        },
        open,
        |track, streams| {
            let progress = progress.clone();
            let diagnostics = diagnostics.clone();
            async move {
                let index = track.index;
                let label = format!("{} (track {})", track.title, index + 1);
                let track_diagnostics = diagnostics.clone();
                let outcome = diagnostics
                    .blocking(MEASURE_TRACK, move || {
                        measure_track(&track, &streams, progress, &track_diagnostics)
                    })
                    .await?;
                match outcome {
                    TrackOutcome::Unreadable(error) => {
                        Err(crate::ImportError::SourceRead { track: label, error })
                    }
                    TrackOutcome::ReadPanicked(bug) => {
                        Err(bae_util::task_failure::TaskFailed::Panicked(bug).into())
                    }
                    TrackOutcome::Decoded { measured, broken, scrub_points } => {
                        Ok((index, measured, broken, scrub_points))
                    }
                }
            }
        },
        |failed| diagnostics.bug(failed).into(),
        crate::ImportError::TooManyFilesAtOnce,
    )
    .await?;

    let mut meters: Vec<ebur128::EbuR128> = Vec::new();
    let mut track_peaks: Vec<f64> = Vec::new();
    let mut broken_tracks: Vec<String> = Vec::new();
    let mut all_scrub_points: Vec<bae_records::DbScrubPoints> = Vec::new();
    for (index, measured, broken, scrub_points) in outcomes {
        all_scrub_points.extend(scrub_points);
        if let Some((meter, loudness_lufs, peak_linear)) = measured {
            audio_formats[index].track_loudness_lufs = Some(loudness_lufs);
            audio_formats[index].track_peak_linear = Some(peak_linear);
            meters.push(meter);
            track_peaks.push(peak_linear);
        }
        if let Some(reason) = broken {
            warn!("import verify: track source for track {} looks broken: {reason}", index + 1);
            broken_tracks.push(format!("{} (track {}): {reason}", tracks[index].title, index + 1));
        }
    }

    if !broken_tracks.is_empty() {
        return Err(crate::ImportError::DecodeVerification { broken: broken_tracks });
    }

    let album_loudness =
        meter::album_loudness(&meters).map_err(|detail| crate::ImportError::Internal { detail })?;
    let album_peak = meter::album_peak(&track_peaks);
    Ok(LoudnessResult {
        album_loudness_lufs: album_loudness,
        album_peak_linear: album_peak,
        scrub_points: all_scrub_points,
    })
}

/// Measure the loudness of a library release's tracks, whose formats are
/// `audio_formats` and whose segments are among `audio_segments`, as
/// [`measure_loudness`] measures an import's, up to `parallelism` tracks at once.
/// coven reads each file the segments name among `release_files`
/// from wherever it has it; a file `release_files` doesn't hold leaves its
/// tracks unmeasured. `measurement` hears the share of the audio measured.
pub(crate) async fn measure_library_tracks(
    records: &bae_records::Records,
    files: &coven::FileBudget,
    parallelism: NonZeroUsize,
    audio_formats: &mut [bae_records::DbAudioFormat],
    audio_segments: &[bae_records::DbAudioSegment],
    tracks: &[&bae_records::DbTrack],
    release_files: &[bae_records::DbFile],
    measurement: Arc<SaveMeasurement>,
    diagnostics: &bae_diagnostics::Diagnostics,
) -> Result<LoudnessResult, crate::ImportError> {
    let by_id: HashMap<&str, &bae_records::DbFile> =
        release_files.iter().map(|file| (file.id.as_str(), file)).collect();
    measure_tracks(
        files,
        parallelism,
        audio_formats,
        audio_segments,
        tracks,
        |file_id| by_id.contains_key(file_id),
        |file_id: String, lease: coven::FileLease| {
            let file = by_id[file_id.as_str()];
            let stream = SourceStream::of_release_file(
                std::sync::Arc::new(records.clone()),
                file.file,
                file.file_size,
                diagnostics.clone(),
                lease,
                "loudness",
            );
            async move { stream }
        },
        |total| LoudnessProgress::of_save(measurement, total),
        diagnostics,
    )
    .await
}

/// Open the source file at `path` in a place of `lease` and start streaming
/// its `size` bytes. A file that won't open fails the stream's readers like a
/// failed read of it.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: reads a source file the import holds before coven records it"
)]
async fn open_source_stream(
    path: PathBuf,
    size: u64,
    lease: coven::FileLease,
    diagnostics: bae_diagnostics::Diagnostics,
) -> SourceStream {
    let opened = lease.place().await.open_async(&path).await;
    let error_path = path.clone();
    SourceStream::start(
        Box::new(LocalReader::new(opened, path, diagnostics)),
        size,
        Box::new(move |error| {
            warn!("loudness: streaming {error_path:?} failed: {error}");
        }),
    )
}

#[cfg(test)]
#[path = "loudness_tests.rs"]
mod tests;
