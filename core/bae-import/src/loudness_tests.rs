use super::*;
use bae_audio::sparse_buffer::create_sparse_buffer;
use bae_util::running_shares::{RunningShares, ShownRun};
use bae_util::test_files::TestFolder;

fn progress(event_tx: &crate::ImportEventBus, total: Option<u64>) -> LoudnessProgress {
    LoudnessProgress::new(
        event_tx,
        &crate::CandidateKey::test("test"),
        "release-1",
        "import-1",
        total,
    )
}

async fn sink_with(total: Option<u64>, done: u64, errors: u32) -> LoudnessProgressSink {
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let mut sink = LoudnessProgressSink::new(total, progress(&event_tx, total));
    sink.done_frames = done;
    sink.decode_error_count = errors;
    sink
}

/// A sink whose progress goes to a save's measurement that nothing watches, for
/// a test that reads only the sink's own counts.
fn counting_sink(total: Option<u64>, done: u64, errors: u32) -> LoudnessProgressSink {
    let measurements = RunningShares::new(ShownRun::LastStarted);
    let measurement = Arc::new(measurements.run("release-1".to_string()));
    let progress = LoudnessProgress::of_save(measurement, total);
    let mut sink = LoudnessProgressSink::new(total, progress);
    sink.done_frames = done;
    sink.decode_error_count = errors;
    sink
}

#[test]
fn a_release_saves_pass_reports_the_share_it_measured() {
    let measurements = RunningShares::new(ShownRun::LastStarted);
    let mut watch = measurements.watch_key("release-1".to_string());
    let mut share = move || watch.share();
    let measurement = Arc::new(measurements.run("release-1".to_string()));
    let progress = LoudnessProgress::of_save(measurement, Some(200));
    assert_eq!(share(), None);
    progress.report_initial();
    assert_eq!(share(), Some(0.0));
    progress.advance(50);
    assert_eq!(share(), Some(0.25));
    progress.advance(150);
    assert_eq!(share(), Some(1.0));
    drop(progress);
    assert_eq!(share(), None);
}

#[tokio::test]
async fn measured_frames_control_progress_value_and_determinacy() {
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let mut rx = event_tx.every_event();

    // 100 frames of earlier tracks are done; this track has measured 450 of
    // its 900.
    let determinate = progress(&event_tx, Some(1_000));
    determinate.advance(100);
    let mut sink = LoudnessProgressSink::new(Some(900), determinate);
    sink.done_frames = 450;
    sink.emit();
    // A track with no expected frame count makes the scan indeterminate.
    let mut sink = LoudnessProgressSink::new(None, progress(&event_tx, None));
    sink.done_frames = 44_100;
    sink.emit();

    let mut percents = Vec::new();
    while let Ok(event) = rx.try_recv() {
        match event {
            crate::ImportEvent::ImportProgress {
                progress: crate::types::ImportProgress::Progress { percent, phase, .. },
                ..
            } => {
                assert_eq!(phase, crate::types::ImportPhase::MeasuringLoudness);
                percents.extend(percent);
            }
            other => panic!("unexpected event: {other:?}"),
        }
    }

    // The determinate scan passes 10% and stands at 55%; the indeterminate
    // one has no percent to report, so the row's percent stands where it was.
    assert_eq!(percents, vec![10, 55]);
}

/// The broken signature: a gross frame shortfall (a truncated body under a
/// valid header) or any fatal decode error. A full-window decode, including
/// one that discarded an invalid packet, is not broken.
#[tokio::test]
async fn a_failed_meter_makes_the_track_broken_not_silent() {
    let mut sink = sink_with(Some(1000), 1000, 0).await;
    sink.error = Some("ebur128 add_frames failed: NoMem".to_string());
    let (measured, broken) = settle_sink(sink, 0);
    assert!(measured.is_none());
    let reason = broken.expect("a failed meter is a broken track");
    assert!(reason.contains("add_frames failed"), "{reason}");
}

#[test]
fn broken_reason_flags_shortfall_and_errors_not_clean() {
    assert!(
        counting_sink(Some(1000), 1000, 0).broken_reason().is_none(),
        "a full-window decode is clean"
    );
    assert!(
        counting_sink(Some(1000), 970, 0).broken_reason().is_none(),
        "a 3% shortfall is boundary rounding, within slack"
    );
    assert!(
        counting_sink(Some(1000), 100, 0).broken_reason().is_some(),
        "a 90% shortfall is a truncated body"
    );
    assert!(
        counting_sink(Some(1000), 1000, 1).broken_reason().is_some(),
        "a fatal decode error is broken even with the full window"
    );
    assert!(
        counting_sink(None, 0, 0).broken_reason().is_none(),
        "with no expected count, a shortfall can't be asserted"
    );

    let mut complete_with_discard = counting_sink(Some(1000), 1000, 0);
    bae_audio::DecodedSink::add_discarded_packet_count(&mut complete_with_discard, 1);
    bae_audio::DecodedSink::add_discarded_packet_count(&mut complete_with_discard, 1);
    assert_eq!(complete_with_discard.discarded_packet_count, 2);
    assert!(
        complete_with_discard.broken_reason().is_none(),
        "a discarded packet is recoverable when frame coverage is complete"
    );

    let mut unknown_with_discard = counting_sink(None, 0, 0);
    bae_audio::DecodedSink::add_discarded_packet_count(&mut unknown_with_discard, 1);
    assert!(
        unknown_with_discard.broken_reason().is_some(),
        "a discarded packet needs an expected frame count to prove recovery"
    );
}

/// End-to-end over the real decoder: a window that falls in a truncated
/// FLAC's missing tail is flagged broken (the decode errors out or produces
/// far too few frames), while the same window of the intact fixture decodes
/// clean. Rides the same decode-error count + frame count the import
/// verify uses.
#[tokio::test]
async fn truncated_flac_decode_is_flagged_broken_intact_is_not() {
    bae_audio::init();
    let path = bae_audio::test_fixtures::cue_flac_dir().join("Test Album.flac");
    let clean = bae_util::test_files::read_fixture(path);
    let sr = 44100u64;
    // A one-second window deep in the file (25s, brown noise near the end).
    let start = 25 * sr;
    let end = 26 * sr;
    let total = end - start;

    // Pre-filled buffers: the decode never waits on a fill, so the test
    // exercises the window/verify logic, not streaming.
    let buffer_of = |bytes: &[u8]| {
        let buffer = create_sparse_buffer(bytes.len() as u64);
        buffer.append_at(0, bytes);
        buffer
    };
    let never = || Arc::new(std::sync::atomic::AtomicBool::new(false));

    let mut sink = sink_with(Some(total), 0, 0).await;
    let ok = bae_audio::decode_audio_to_verifying_sink(
        buffer_of(&clean),
        bae_audio::DecodeStart::Sample(start),
        Some(start),
        Some(end),
        &mut sink,
        never(),
    );
    assert!(ok.is_ok(), "intact decode should succeed: {ok:?}");
    assert!(
        sink.broken_reason().is_none(),
        "intact fixture window is not broken (decoded {} of {total})",
        sink.done_frames
    );

    // Truncated to 60% of its bytes: the 25s window is past the surviving
    // audio, so the decode errors out or yields far too few frames.
    let truncated = &clean[..clean.len() * 6 / 10];
    let mut sink = sink_with(Some(total), 0, 0).await;
    let res = bae_audio::decode_audio_to_verifying_sink(
        buffer_of(truncated),
        bae_audio::DecodeStart::Sample(start),
        Some(start),
        Some(end),
        &mut sink,
        never(),
    );
    assert!(
        res.is_err() || sink.broken_reason().is_some(),
        "truncated fixture window must be flagged broken (decode {res:?}, decoded {} of {total})",
        sink.done_frames,
    );
}

// ── measure_loudness ───────────────────────────────────────────

fn now() -> time::UtcDateTime {
    bae_util::timestamp::parse_rfc3339("2024-01-01T00:00:00Z").unwrap()
}

fn audio_format(track_id: &str, id: &str) -> bae_records::DbAudioFormat {
    bae_records::DbAudioFormat::new(
        track_id,
        bae_util::content_type::ContentType::Flac,
        std::num::NonZeroU32::new(44_100).unwrap(),
        Some(std::num::NonZeroU32::new(16).unwrap()),
        std::num::NonZeroU32::new(2).unwrap(),
        id.to_string(),
        now(),
    )
}

fn whole_file_main_segment(format_id: &str, file_id: &str) -> bae_records::DbAudioSegment {
    bae_records::DbAudioSegment {
        id: format!("seg-{format_id}"),
        audio_format_id: format_id.to_string(),
        segment_index: 0,
        role: bae_types::track_audio::DbAudioSegmentRole::Main,
        file_id: file_id.to_string(),
        start_sample: 0,
        end_sample: None,
        start_byte: None,
        end_byte: None,
        created_at: now(),
    }
}

fn standalone_track(track_id: &str, path: &std::path::Path) -> TrackFile {
    TrackFile {
        db_track: bae_records::DbTrack::new_test("release-id", track_id, "Track Title", 1),
        audio: crate::TrackAudio::Standalone {
            file_path: path.to_path_buf(),
            source_audio: crate::folder_scanner::ScannedAudio {
                content_type: bae_util::content_type::ContentType::Flac,
                container: bae_util::audio_container::AudioContainer::Flac,
                duration_ms: 1_000,
                format: bae_types::audio_format::AudioFormat {
                    codec: "FLAC".to_string(),
                    sample_rate_hz: 44_100,
                    bits_per_sample: Some(16),
                    bitrate_kbps: None,
                    channels: 2,
                },
            },
        },
    }
}

/// The whole-percent moves one loudness pass reported, in order.
fn loudness_percents(rx: &mut crate::ImportEvents) -> Vec<u8> {
    let mut percents = Vec::new();
    while let Ok(event) = rx.try_recv() {
        if let crate::ImportEvent::ImportProgress {
            progress: crate::types::ImportProgress::Progress { percent, phase, .. },
            ..
        } = event
        {
            assert_eq!(phase, crate::types::ImportPhase::MeasuringLoudness);
            percents.extend(percent);
        }
    }
    percents
}

/// [`measure_loudness`] under the labels every test in this module uses —
/// none of them varies the candidate key, release id, or import id, and none
/// asserts on one.
async fn measure(
    event_tx: &crate::ImportEventBus,
    audio_formats: &mut [bae_records::DbAudioFormat],
    audio_segments: &[bae_records::DbAudioSegment],
    file_ids: &HashMap<PathBuf, String>,
    source_file_sizes: &HashMap<PathBuf, u64>,
    tracks_to_files: &[TrackFile],
) -> LoudnessResult {
    measure_loudness(
        event_tx,
        &coven::FileBudget::for_test(),
        NonZeroUsize::MIN,
        audio_formats,
        audio_segments,
        file_ids,
        source_file_sizes,
        tracks_to_files,
        &crate::CandidateKey::test("cand"),
        "release-1",
        "import-1",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap()
}

fn cue_flac_fixture(name: &str) -> PathBuf {
    bae_audio::test_fixtures::cue_flac_dir().join(name)
}

/// [`measure_loudness`] over one whole-file track at `path` whose validated
/// size is `size`, returning the pass's error.
async fn measure_failure(path: &std::path::Path, size: u64) -> crate::ImportError {
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let mut audio_formats = vec![audio_format("track-0", "af-0")];
    let audio_segments = vec![whole_file_main_segment("af-0", "file-0")];
    let file_ids = HashMap::from([(path.to_path_buf(), "file-0".to_string())]);
    let source_file_sizes = HashMap::from([(path.to_path_buf(), size)]);
    let tracks = vec![standalone_track("track-0", path)];

    let result = measure_loudness(
        &event_tx,
        &coven::FileBudget::for_test(),
        NonZeroUsize::MIN,
        &mut audio_formats,
        &audio_segments,
        &file_ids,
        &source_file_sizes,
        &tracks,
        &crate::CandidateKey::test("cand"),
        "release-1",
        "import-1",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await;
    assert!(audio_formats[0].track_loudness_lufs.is_none());
    match result {
        Err(error) => error,
        Ok(_) => panic!("an unreadable source must fail the pass"),
    }
}

/// The OS error kind a `SourceRead` import error carries.
fn source_read_kind(error: &crate::ImportError) -> Option<std::io::ErrorKind> {
    match error {
        crate::ImportError::SourceRead { error, .. } => std::error::Error::source(error)
            .and_then(|source| source.downcast_ref::<std::io::Error>())
            .map(std::io::Error::kind),
        _ => None,
    }
}

/// A source that disappears after validation fails the pass with the
/// read's own error — not a "decode failed: Invalid data found" broken
/// track, which would claim the audio is bad.
#[tokio::test]
async fn measure_loudness_fails_on_a_source_that_cannot_be_opened() {
    bae_audio::init();
    let missing = PathBuf::from("/nonexistent/track.flac");

    let error = measure_failure(&missing, 1).await;

    assert_eq!(source_read_kind(&error), Some(std::io::ErrorKind::NotFound), "{error}");
    let text = error.to_string();
    assert!(text.contains("/nonexistent/track.flac"), "{text}");
    assert!(!text.contains("Invalid data found"), "{text}");
    assert!(!text.contains("decode verification"), "{text}");
}

/// A source whose read fails partway (here: shorter than the size the scan
/// validated, so the read runs out) fails the pass with that read's error,
/// even though the bytes that did arrive are valid FLAC.
#[tokio::test]
async fn measure_loudness_fails_on_a_source_whose_read_fails() {
    bae_audio::init();
    let fixture = bae_util::test_files::read_fixture(cue_flac_fixture(
        "03 Test Artist - Track Three (Brown Noise).flac",
    ));
    let temp = TestFolder::new();
    let truncated = temp.write("truncated.flac", &fixture[..fixture.len() / 2]);

    let error = measure_failure(&truncated, fixture.len() as u64).await;

    assert_eq!(source_read_kind(&error), Some(std::io::ErrorKind::UnexpectedEof), "{error}");
    assert!(!error.to_string().contains("Invalid data found"), "{error}");
}

/// A read of a track's source that panics is a bug, which the panic hook
/// reported: the track comes back as a read that panicked, naming where it
/// began, which fails the import as a bug, never as a broken track or as an
/// unmeasured one the import would commit. Measuring doesn't report it again.
/// Sabotage: let `decode_track` treat `ReadPanicked` as any other decode
/// error, and the track comes back broken.
#[tokio::test]
async fn a_read_that_panics_measures_nothing() {
    bae_audio::init();
    let bytes = bae_util::test_files::read_fixture(cue_flac_fixture(
        "03 Test Artist - Track Three (Brown Noise).flac",
    ));
    let buffer = create_sparse_buffer(bytes.len() as u64);
    buffer.append_at(0, &bytes);
    buffer.panic_reads();
    let track = MeasuredTrack {
        index: 0,
        title: "Track Title".to_string(),
        total_frames: None,
        segments: vec![whole_file_main_segment("af-0", "file-0")],
        byte_seekable: true,
    };
    let streams = HashMap::from([("file-0".to_string(), buffer)]);
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let reports = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(reports.clone());

    let outcome = measure_track(&track, &streams, progress(&event_tx, None), &diagnostics);

    let TrackOutcome::ReadPanicked(bug) = outcome else {
        panic!("the track is a read that panicked");
    };
    let at = bug.location.clone().expect("the read's panic names where it began");
    // `file!()` spells the path with the host's separator.
    assert_eq!(at.file.replace('\\', "/"), "core/bae-audio/src/sparse_buffer.rs");
    assert_eq!(reports.reports(), Vec::new());
}

/// A track whose audio format has no segments is skipped (nothing to
/// decode) and stays unmeasured.
#[tokio::test]
async fn measure_loudness_skips_track_with_no_segments() {
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let mut audio_formats = vec![audio_format("track-0", "af-0")];
    let audio_segments: Vec<bae_records::DbAudioSegment> = Vec::new();
    let file_ids = HashMap::new();
    let source_file_sizes = HashMap::new();
    let tracks = vec![standalone_track("track-0", &PathBuf::from("/unused.flac"))];

    let result = measure(
        &event_tx,
        &mut audio_formats,
        &audio_segments,
        &file_ids,
        &source_file_sizes,
        &tracks,
    )
    .await;

    assert!(result.album_loudness_lufs.is_none());
    assert!(audio_formats[0].track_loudness_lufs.is_none());
}

/// A real, non-silent decode yields per-track loudness/peak and an album
/// aggregate over the measured tracks.
#[tokio::test]
async fn measure_loudness_computes_track_and_album_values() {
    bae_audio::init();
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let path = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let mut audio_formats = vec![audio_format("track-0", "af-0")];
    let audio_segments = vec![whole_file_main_segment("af-0", "file-0")];
    let file_ids = HashMap::from([(path.clone(), "file-0".to_string())]);
    let source_file_sizes =
        HashMap::from([(path.clone(), bae_util::test_files::read_fixture(&path).len() as u64)]);
    // The whole-file track's stored length is the probe's, as an import
    // measures it: the decode is checked against it.
    let probe = bae_audio::test_probe::probe_file(&path).expect("fixture probe");
    let mut tracks = vec![standalone_track("track-0", &path)];
    tracks[0].db_track.duration_ms =
        u64::try_from(probe.duration.as_millis()).expect("the probe's length fits");

    let result = measure(
        &event_tx,
        &mut audio_formats,
        &audio_segments,
        &file_ids,
        &source_file_sizes,
        &tracks,
    )
    .await;

    assert!(
        audio_formats[0].track_loudness_lufs.is_some(),
        "brown-noise track has a measurable loudness"
    );
    assert!(audio_formats[0].track_peak_linear.is_some());
    assert!(result.album_loudness_lufs.is_some(), "one measured track yields an album aggregate");
    assert!(result.album_peak_linear.is_some());
}

#[tokio::test]
async fn measure_loudness_progress_weights_tracks_by_frames() {
    bae_audio::init();
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let mut rx = event_tx.every_event();
    let path = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let mut audio_formats = vec![audio_format("track-0", "af-0"), audio_format("track-1", "af-1")];
    let mut short = whole_file_main_segment("af-0", "file-0");
    short.end_sample = Some(2_205);
    let mut long = whole_file_main_segment("af-1", "file-0");
    long.end_sample = Some(6_615);
    let audio_segments = vec![short, long];
    let file_ids = HashMap::from([(path.clone(), "file-0".to_string())]);
    let source_file_sizes =
        HashMap::from([(path.clone(), bae_util::test_files::read_fixture(&path).len() as u64)]);
    let tracks = vec![standalone_track("track-0", &path), standalone_track("track-1", &path)];

    measure(&event_tx, &mut audio_formats, &audio_segments, &file_ids, &source_file_sizes, &tracks)
        .await;

    // The first track holds 2,205 of the 8,820 measured frames, so the pass
    // stands at 25% when it finishes — a quarter, not the half an
    // equal-track-slices bar would report.
    assert!(
        loudness_percents(&mut rx).contains(&25),
        "the first of two tracks completing is a quarter of the frame work",
    );
}

/// A window shorter than one EBU R128 gated block (400 ms) produces no
/// usable loudness — the same "unmeasured" outcome the code labels silent
/// (`into_result` returns `Ok((_, None))`). The track keeps NULL
/// loudness/peak and contributes nothing to the album. (The available
/// "silence" fixture measures above the −70 LUFS floor over its full length,
/// so a sub-gate window is the deterministic way to reach this branch with a
/// real decode.)
#[tokio::test]
async fn measure_loudness_leaves_ungated_track_unmeasured() {
    bae_audio::init();
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let path = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let mut audio_formats = vec![audio_format("track-0", "af-0")];
    // ~50 ms at 44.1 kHz — far short of a 400 ms gated block.
    let mut segment = whole_file_main_segment("af-0", "file-0");
    segment.end_sample = Some(2_205);
    let audio_segments = vec![segment];
    let file_ids = HashMap::from([(path.clone(), "file-0".to_string())]);
    let source_file_sizes =
        HashMap::from([(path.clone(), bae_util::test_files::read_fixture(&path).len() as u64)]);
    let tracks = vec![standalone_track("track-0", &path)];

    let result = measure(
        &event_tx,
        &mut audio_formats,
        &audio_segments,
        &file_ids,
        &source_file_sizes,
        &tracks,
    )
    .await;

    assert!(
        audio_formats[0].track_loudness_lufs.is_none(),
        "a sub-gate window has no usable loudness and stays unmeasured"
    );
    assert!(result.album_loudness_lufs.is_none(), "no measured track means no album loudness");
}

/// Run the pass at `parallelism` over tracks whose sources were copied into
/// `dir`, returning the most places the budget saw holding an open file at
/// once. The pass closes every source before it returns.
async fn peak_open_sources(
    dir: &TestFolder,
    budget: coven::FileBudget,
    parallelism: usize,
    audio_formats: &mut [bae_records::DbAudioFormat],
    audio_segments: &[bae_records::DbAudioSegment],
    file_ids: &HashMap<PathBuf, String>,
    tracks: &[TrackFile],
) -> usize {
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let source_file_sizes: HashMap<PathBuf, u64> =
        file_ids.keys().map(|path| (path.clone(), dir.metadata(path).len())).collect();
    let watch = budget.watch();
    measure_loudness(
        &event_tx,
        &budget,
        NonZeroUsize::new(parallelism).unwrap(),
        audio_formats,
        audio_segments,
        file_ids,
        &source_file_sizes,
        tracks,
        &crate::CandidateKey::test("cand"),
        "release-1",
        "import-1",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .expect("the pass measures every track");
    assert_eq!(watch.holding(), 0, "every place is back when the pass returns");
    assert_eq!(watch.leased(), 0);
    coven::assert_no_open_files_under(dir.path());
    watch.most_holding()
}

/// Each track's measured loudness, in track order.
fn track_loudness(audio_formats: &[bae_records::DbAudioFormat]) -> Vec<Option<f64>> {
    audio_formats.iter().map(|format| format.track_loudness_lufs).collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn measure_loudness_opens_at_most_parallelism_track_files() {
    bae_audio::init();
    let dir = TestFolder::new();
    let fixture = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let count = 24;
    let mut audio_formats = Vec::new();
    let mut audio_segments = Vec::new();
    let mut file_ids = HashMap::new();
    let mut tracks = Vec::new();
    for n in 0..count {
        let path = dir.path().join(format!("{n:02} Track.flac"));
        dir.copy_fixture(&fixture, &path);
        let path = dir.canonicalize(&path);
        audio_formats.push(audio_format(&format!("track-{n}"), &format!("af-{n}")));
        let mut segment = whole_file_main_segment(&format!("af-{n}"), &format!("file-{n}"));
        segment.end_sample = Some(44_100);
        audio_segments.push(segment);
        file_ids.insert(path.clone(), format!("file-{n}"));
        tracks.push(standalone_track(&format!("track-{n}"), &path));
    }

    let mut measured = Vec::new();
    for parallelism in [1, 4] {
        let mut formats = audio_formats.clone();
        let peak = peak_open_sources(
            &dir,
            coven::FileBudget::for_test(),
            parallelism,
            &mut formats,
            &audio_segments,
            &file_ids,
            &tracks,
        )
        .await;
        assert!(
            peak <= parallelism,
            "{peak} of {count} track files open at once at parallelism {parallelism}"
        );
        measured.push(track_loudness(&formats));
    }
    assert!(measured[0].iter().all(Option::is_some), "every track is measured");
    assert_eq!(measured[0], measured[1], "measuring at once changes no result");
}

/// Every track of one image reads it through one open file, however many
/// of them are measured at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn measure_loudness_reads_a_cue_image_through_one_open_file() {
    bae_audio::init();
    let dir = TestFolder::new();
    let image = dir.path().join("Test Album.flac");
    dir.copy_fixture(cue_flac_fixture("Test Album.flac"), &image);
    let image = dir.canonicalize(&image);
    let count = 12u64;
    let mut audio_formats = Vec::new();
    let mut audio_segments = Vec::new();
    let mut tracks = Vec::new();
    for n in 0..count {
        audio_formats.push(audio_format(&format!("track-{n}"), &format!("af-{n}")));
        let mut segment = whole_file_main_segment(&format!("af-{n}"), "image");
        segment.start_sample = n * 2 * 44_100;
        segment.end_sample = Some((n * 2 + 1) * 44_100);
        audio_segments.push(segment);
        tracks.push(standalone_track(&format!("track-{n}"), &image));
    }
    let file_ids = HashMap::from([(image.clone(), "image".to_string())]);

    let mut measured = Vec::new();
    for parallelism in [1, 4] {
        let mut formats = audio_formats.clone();
        let peak = peak_open_sources(
            &dir,
            coven::FileBudget::for_test(),
            parallelism,
            &mut formats,
            &audio_segments,
            &file_ids,
            &tracks,
        )
        .await;
        assert!(peak <= 1, "the image is one open file at parallelism {parallelism}, not {peak}");
        measured.push(track_loudness(&formats));
    }
    assert!(measured[0].iter().any(Option::is_some), "the image's audible tracks are measured");
    assert_eq!(
        measured[0], measured[1],
        "tracks sharing the image's stream measure as they do one at a time"
    );
}

/// With a budget of one place, the pass measures every track: it opens each
/// track's file after it closes the one before.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn measure_loudness_with_a_budget_of_one_measures_every_track() {
    bae_audio::init();
    let dir = TestFolder::new();
    let fixture = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let mut audio_formats = Vec::new();
    let mut audio_segments = Vec::new();
    let mut file_ids = HashMap::new();
    let mut tracks = Vec::new();
    for n in 0..8 {
        let path = dir.path().join(format!("{n:02} Track.flac"));
        dir.copy_fixture(&fixture, &path);
        let path = dir.canonicalize(&path);
        audio_formats.push(audio_format(&format!("track-{n}"), &format!("af-{n}")));
        let mut segment = whole_file_main_segment(&format!("af-{n}"), &format!("file-{n}"));
        segment.end_sample = Some(44_100);
        audio_segments.push(segment);
        file_ids.insert(path.clone(), format!("file-{n}"));
        tracks.push(standalone_track(&format!("track-{n}"), &path));
    }

    let peak = peak_open_sources(
        &dir,
        coven::FileBudget::new(NonZeroUsize::MIN),
        4,
        &mut audio_formats,
        &audio_segments,
        &file_ids,
        &tracks,
    )
    .await;

    assert_eq!(peak, 1, "one place held one file at a time");
    assert!(
        track_loudness(&audio_formats).iter().all(Option::is_some),
        "the pass measures every track"
    );
}

/// The pass opens both files of a track whose audio is in two files (a
/// pregap in the file before), so with a budget of two it measures the
/// track, and with a budget of one it fails before it opens any file.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn measure_loudness_of_a_track_reading_two_files_needs_two_places() {
    bae_audio::init();
    let dir = TestFolder::new();
    let fixture = cue_flac_fixture("03 Test Artist - Track Three (Brown Noise).flac");
    let before = dir.path().join("before.flac");
    let main = dir.path().join("main.flac");
    dir.copy_fixture(&fixture, &before);
    dir.copy_fixture(&fixture, &main);
    let before = dir.canonicalize(&before);
    let main = dir.canonicalize(&main);
    let file_ids =
        HashMap::from([(before.clone(), "before".to_string()), (main.clone(), "main".to_string())]);
    let mut pregap = whole_file_main_segment("af-0", "before");
    pregap.id = "seg-pregap".to_string();
    pregap.role = bae_types::track_audio::DbAudioSegmentRole::AudioPregap;
    pregap.start_sample = 0;
    pregap.end_sample = Some(22_050);
    let mut body = whole_file_main_segment("af-0", "main");
    body.segment_index = 1;
    body.end_sample = Some(44_100);
    let segments = vec![pregap, body];
    let tracks = vec![standalone_track("track-0", &main)];

    let mut formats = vec![audio_format("track-0", "af-0")];
    let peak = peak_open_sources(
        &dir,
        coven::FileBudget::new(NonZeroUsize::new(2).unwrap()),
        1,
        &mut formats,
        &segments,
        &file_ids,
        &tracks,
    )
    .await;
    assert_eq!(peak, 2, "the track held both its files open");
    assert!(formats[0].track_loudness_lufs.is_some(), "the pass measures the track");

    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let source_file_sizes: HashMap<PathBuf, u64> =
        file_ids.keys().map(|path| (path.clone(), dir.metadata(path).len())).collect();
    let budget = coven::FileBudget::new(NonZeroUsize::MIN);
    let watch = budget.watch();
    let mut formats = vec![audio_format("track-0", "af-0")];
    let error = measure_loudness(
        &event_tx,
        &budget,
        NonZeroUsize::MIN,
        &mut formats,
        &segments,
        &file_ids,
        &source_file_sizes,
        &tracks,
        &crate::CandidateKey::test("cand"),
        "release-1",
        "import-1",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .err()
    .expect("the pass fails when a track needs two places and the budget has one");
    assert!(
        matches!(error, crate::ImportError::TooManyFilesAtOnce(too_many) if too_many.requested == 2 && too_many.size == 1),
        "{error:?}"
    );
    assert_eq!(watch.most_holding(), 0, "no file opened");
    assert!(formats[0].track_loudness_lufs.is_none());
}

#[tokio::test]
async fn measure_loudness_accepts_complete_audio_with_an_invalid_terminal_packet() {
    bae_audio::init();
    let clean = bae_util::test_files::read_fixture(
        bae_audio::test_fixtures::audio_format_dir().join("placeholder-mp3.mp3"),
    );
    let frame_start = clean
        .windows(2)
        .position(|bytes| bytes[0] == 0xff && bytes[1] & 0xe0 == 0xe0)
        .expect("MP3 frame");
    let mut damaged = clean.clone();
    damaged.extend_from_slice(&clean[frame_start..frame_start + 16]);
    damaged.extend_from_slice(b"LYRICSBEGININD0000000LYRICS200TAG");

    let temp = TestFolder::new();
    let damaged_path = temp.write("damaged.mp3", damaged);
    let probe = bae_audio::test_probe::probe_file(&damaged_path).expect("damaged MP3 probe");
    let now = bae_util::timestamp::parse_rfc3339("2024-01-01T00:00:00Z").unwrap();
    // The track's stored length is the probe's, as an import measures it.
    let mut db_track = bae_records::DbTrack::new_test("release-id", "track-id", "Track Title", 1);
    db_track.duration_ms =
        u64::try_from(probe.duration.as_millis()).expect("the probe's length fits");
    let track = TrackFile {
        db_track,
        audio: crate::TrackAudio::Standalone {
            file_path: damaged_path.clone(),
            source_audio: crate::folder_scanner::ScannedAudio {
                content_type: probe.content_type.clone(),
                container: probe.container.clone(),
                duration_ms: probe.duration.as_millis() as u64,
                format: bae_types::audio_format::AudioFormat {
                    codec: "MP3".to_string(),
                    sample_rate_hz: i64::from(probe.sample_rate.get()),
                    bits_per_sample: probe.bits_per_sample.map(i64::from),
                    bitrate_kbps: Some(128),
                    channels: i64::from(probe.channels.get()),
                },
            },
        },
    };
    let mut formats = vec![bae_records::DbAudioFormat::new(
        "track-id",
        probe.content_type,
        probe.sample_rate,
        probe.bits_per_sample.map(|bits| std::num::NonZeroU32::new(bits).unwrap()),
        probe.channels,
        "format-id".to_string(),
        now,
    )];
    let segments = vec![bae_records::DbAudioSegment {
        id: "segment-id".to_string(),
        audio_format_id: "format-id".to_string(),
        segment_index: 0,
        role: bae_types::track_audio::DbAudioSegmentRole::Main,
        file_id: "file-id".to_string(),
        start_sample: 0,
        end_sample: None,
        start_byte: None,
        end_byte: None,
        created_at: now,
    }];
    let file_ids = HashMap::from([(damaged_path.clone(), "file-id".to_string())]);
    let source_file_sizes =
        HashMap::from([(damaged_path.clone(), temp.metadata(&damaged_path).len())]);
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);

    measure_loudness(
        &event_tx,
        &coven::FileBudget::for_test(),
        NonZeroUsize::MIN,
        &mut formats,
        &segments,
        &file_ids,
        &source_file_sizes,
        &[track],
        &crate::CandidateKey::test("candidate"),
        "release-id",
        "import-id",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .expect("complete audio with an invalid terminal packet passes the decode check");
}

/// Every track of a seektable-less FLAC image gets scrub points from the
/// import's own decode, a later track's too. Import records the byte each CUE
/// track starts at, so that decode begins on the frame holding the track's
/// first sample (a byte jump), never on a sample seek, which would hand the
/// scrub points no frame to date from.
#[tokio::test]
async fn a_seektable_less_cue_image_gets_scrub_points_for_every_track() {
    use crate::types::{CueAnalyzedAudioFile, CueFlacAnalysis};

    bae_audio::init();
    let sample_rate = 44_100u32;
    let mut state = 0x2545_f491_u32;
    let samples: Vec<i32> = (0..sample_rate * 2 * 40)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state as i32 >> 16) << 16
        })
        .collect();
    let bytes = bae_audio::encode_i32(
        bae_audio::EncodeFormat::Flac { bits_per_sample: 16 },
        &samples,
        sample_rate,
        2,
    )
    .expect("encode the image");
    let dir = TestFolder::new();
    let image = dir.canonicalize(dir.path()).join("image.flac");
    dir.write(&image, &bytes);
    let cue_path = dir.path().join("image.cue");
    dir.write(
        &cue_path,
        "FILE \"image.flac\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n  \
         TRACK 02 AUDIO\n    INDEX 01 00:15:00\n  TRACK 03 AUDIO\n    INDEX 01 00:30:00\n",
    );
    let cue_pair = Arc::new(CueFlacAnalysis {
        sheet_id: "Album.cue".to_string(),
        cue_sheet: crate::cue_sheet::parse_cue_sheet(&cue_path, bae_util::test_files::place())
            .expect("parse the sheet"),
        audio_files: vec![CueAnalyzedAudioFile {
            file_reference: "image.flac".to_string(),
            path: image.clone(),
            probe: bae_audio::test_probe::probe_file(&image).expect("probe the image"),
        }],
    });
    let tracks: Vec<TrackFile> = (0..3u32)
        .map(|index| TrackFile {
            db_track: bae_records::DbTrack {
                duration_ms: 10_000,
                ..bae_records::DbTrack::new_test(
                    "release-id",
                    &format!("track-{index}"),
                    "Track Title",
                    index + 1,
                )
            },
            audio: crate::TrackAudio::CueBacked {
                cue_pair: Arc::clone(&cue_pair),
                cue_index: index as usize,
            },
        })
        .collect();
    let file_ids = HashMap::from([(image.clone(), "image".to_string())]);
    let built = crate::service::build_audio_formats(
        &tracks,
        &file_ids,
        &coven::FixedClock::new(std::time::SystemTime::UNIX_EPOCH),
        &coven::SequentialIds::new(),
        &coven::FileBudget::for_test(),
    )
    .expect("build the audio formats");

    let mut audio_formats = built.audio_formats.clone();
    let event_tx = crate::ImportEventBus::new(crate::CandidateRuntime::for_test().await);
    let result = measure(
        &event_tx,
        &mut audio_formats,
        &built.audio_segments,
        &file_ids,
        &HashMap::from([(image, bytes.len() as u64)]),
        &tracks,
    )
    .await;

    assert_eq!(built.audio_segments.len(), 3);
    for segment in &built.audio_segments {
        let stored = result
            .scrub_points
            .iter()
            .find(|stored| stored.audio_segment_id == segment.id)
            .unwrap_or_else(|| {
                panic!("no scrub points for the segment at {}", segment.start_sample)
            });
        let first = stored.points.first().expect("a stored row has points");
        assert!(
            first.sample <= segment.start_sample,
            "the first point is the frame the segment starts in: {first:?} for {}",
            segment.start_sample
        );
        if let Some(start_byte) = segment.start_byte {
            assert_eq!(first.byte, start_byte, "the decode began at the recorded start byte");
        }
    }
}
