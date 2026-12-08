use super::*;

/// Regression: CUE+APE imports must store per-track durations, not the full file duration.
///
/// Bug: `extract_and_store_durations` only entered the CUE duration path for .flac files.
/// For CUE+APE, all 8 tracks got the full APE file duration (37:29).
#[tokio::test]
async fn test_cue_ape_records_correct_durations() {
    let (library, release_id, _temp_root) = import_cue_ape_fixture().await;
    info!("Import completed, release_id: {}", release_id);

    let tracks = library.records().get_tracks_for_release(&release_id).await.expect("get tracks");
    assert_eq!(tracks.len(), 3, "Should have 3 tracks");

    // Core assertion: each track must have its own duration, NOT the full file duration
    for (i, track) in tracks.iter().enumerate() {
        let duration_ms = track.duration_ms;

        // Must NOT be the full file duration
        assert_ne!(
            duration_ms,
            FULL_FILE_DURATION_MS,
            "BUG: Track {} '{}' has full file duration ({}ms). \
             CUE+APE duration extraction is not using CUE sheet timings.",
            i + 1,
            track.title,
            FULL_FILE_DURATION_MS,
        );

        let expected = EXPECTED_DURATIONS_MS[i];
        // Allow 1 second tolerance for the last track (FFmpeg probe vs CUE timing)
        let tolerance = if i == 2 { 1000 } else { 50 };
        assert!(
            duration_ms.abs_diff(expected) < tolerance,
            "Track {} '{}': expected ~{}ms, got {}ms (diff {}ms)",
            i + 1,
            track.title,
            expected,
            duration_ms,
            duration_ms.abs_diff(expected),
        );

        info!(
            "Track {} '{}': duration={}ms (expected ~{}ms)",
            i + 1,
            track.title,
            duration_ms,
            expected,
        );
    }
}

/// Track 2's decoded audio via full-file decode + sample skip must match XLD reference.
///
/// This tests the decoder level: decode the full APE file and extract track 2's
/// samples by skipping the first 30s and stopping at 60s (same approach as the
/// playback service uses). Compare against the XLD-split reference FLAC.
#[tokio::test]
async fn test_cue_ape_track2_samples_match_xld_reference() {
    use bae_audio::decode_audio;

    bae_util::test_logs::install();

    let fixture_dir = bae_import::test_fixtures::cue_ape_dir();

    let ape_path = fixture_dir.join("Test Album.ape");
    let ref_path = fixture_dir.join("02 Test Artist - Track Two.flac");

    let ape_data = bae_util::test_files::read_fixture(&ape_path);

    // Decode the full APE file (no seeking -- APE frames are stateful)
    let full_decoded =
        decode_audio(bae_audio::test_samples::filled_sparse_buffer(&ape_data), None, None)
            .expect("decode full APE");
    let channels = full_decoded.channels as usize;
    let sample_rate = full_decoded.sample_rate;

    // Extract track 2: skip first 30s, take next 30s
    let skip_samples = 30_000u64 * sample_rate as u64 / 1000 * channels as u64;
    let end_samples = 60_000u64 * sample_rate as u64 / 1000 * channels as u64;
    let track2_samples = &full_decoded.samples[skip_samples as usize..end_samples as usize];

    info!(
        "Extracted {} track 2 samples from full decode ({}Hz, {}ch)",
        track2_samples.len(),
        sample_rate,
        channels,
    );

    // Decode XLD reference
    let ref_data = bae_util::test_files::read_fixture(&ref_path);
    let reference =
        decode_audio(bae_audio::test_samples::filled_sparse_buffer(&ref_data), None, None)
            .expect("decode reference");

    assert_eq!(reference.sample_rate, sample_rate, "sample rate mismatch");
    assert_eq!(reference.channels, full_decoded.channels, "channel count mismatch");

    // Compare first 1 second
    let compare_count =
        (sample_rate as usize * channels).min(track2_samples.len()).min(reference.samples.len());

    let mut mismatches = 0;
    let mut first_mismatch = None;
    for (i, (&actual, &truth)) in
        track2_samples.iter().zip(reference.samples.iter()).enumerate().take(compare_count)
    {
        if actual != truth {
            mismatches += 1;
            if first_mismatch.is_none() {
                first_mismatch = Some((i, actual, truth));
            }
        }
    }

    if mismatches > 0 {
        let (idx, actual, truth) = first_mismatch.unwrap();
        let offset_ms = idx as f64 / channels as f64 / sample_rate as f64 * 1000.0;
        panic!(
            "AUDIO MISMATCH: {} of {} samples differ vs XLD reference!\n\
             First at index {} ({:.1}ms): actual={}, reference={}",
            mismatches, compare_count, idx, offset_ms, actual, truth
        );
    }

    info!("All {} samples match XLD reference.", compare_count);
}

/// CUE+APE imports must record track timing (track_start_ms / track_end_ms)
/// for full-file decode with seek/stop.
#[tokio::test]
async fn test_cue_ape_records_track_timing() {
    let (library, release_id, _temp_root) = import_cue_ape_fixture().await;
    let tracks = library.records().get_tracks_for_release(&release_id).await.expect("get tracks");
    assert_eq!(tracks.len(), 3);

    // Expected CUE timings in samples at 44100Hz:
    // CUE frames: 0, 30*75=2250, 60*75=4500
    // Samples: cue_frames * 588
    let expected_start_sample = [0u64, 2250 * 588, 4500 * 588];
    let expected_end_sample: [Option<u64>; 3] = [Some(2250 * 588), Some(4500 * 588), None];

    for (i, track) in tracks.iter().enumerate() {
        let af = library
            .manager()
            .get_audio_format_by_track_id(&track.id)
            .await
            .expect("get audio format")
            .unwrap_or_else(|| panic!("Track {} should have audio format", i + 1));

        assert_eq!(af.content_type, ContentType::Ape, "Track {} should be APE", i + 1);

        let resolved = bae_records::ResolvedTrackAudio::resolve(library.records(), &track.id)
            .await
            .expect("resolve track audio");
        assert_eq!(resolved.segments.len(), 1);
        let segment = &resolved.segments[0];

        // A CUE+APE track is a sample window of the shared file.
        assert_eq!(
            segment.span.start_sample,
            expected_start_sample[i],
            "Track {} start_sample",
            i + 1,
        );
        assert_eq!(segment.span.end_sample, expected_end_sample[i], "Track {} end_sample", i + 1,);

        info!(
            "Track {} '{}': start_sample={}, end_sample={:?}",
            i + 1,
            track.title,
            segment.span.start_sample,
            segment.span.end_sample,
        );
    }
}

// ============================================================================
// Playback fixture — imports the CUE+APE album and sets up playback
// ============================================================================

// ============================================================================
// Playback tests
// ============================================================================

/// Direct playback of each CUE/APE track must produce audio matching its
/// XLD-split reference FLAC: the track's sample window is decoded and trimmed to
/// the right region, with no decode errors shifting the audio.
///
/// The time goes to importing the album once and decoding its APE image for
/// each track: FFmpeg seeks to an APE frame boundary, so each track decodes
/// from up to one frame before its start.
#[tokio::test]
async fn test_cue_ape_track_playback_matches_reference() {
    use bae_audio::decode_audio;

    // One imported album plays each of its tracks in turn.
    let mut fixture = CueApeTestFixture::new()
        .await
        .unwrap_or_else(|e| panic!("failed to set up CUE/APE playback fixture: {e}"));
    for (track_index, reference_file, label) in [
        (0usize, "01 Test Artist - Track One.flac", "track 1"),
        (1usize, "02 Test Artist - Track Two.flac", "track 2"),
    ] {
        let track_id = fixture.track_ids[track_index].clone();
        fixture
            .playback_handle
            .play_release(fixture.release_id.clone(), Some(track_id.clone()), false)
            .await
            .unwrap();
        let mut captured = fixture.next_capture_stream().await;

        // Wait for playback to start.
        bae_playback::test_capture::wait_until_playing(&mut fixture.progress_rx, &track_id).await;

        let fixture_dir = bae_import::test_fixtures::cue_ape_dir();
        let reference_data = bae_util::test_files::read_fixture(fixture_dir.join(reference_file));
        let reference = decode_audio(
            bae_audio::test_samples::filled_sparse_buffer(&reference_data),
            None,
            None,
        )
        .expect("decode reference");
        let channels = reference.channels as usize;
        let sample_rate = reference.sample_rate;
        let reference_f32 = samples_as_f32(&reference);

        // APE frames are ~73728 samples (~1.7s). FFmpeg's seek lands at a frame
        // boundary, so the captured audio may start up to one frame before the
        // track's CUE start time. Search within 2s for alignment.
        let max_alignment = sample_rate as usize * channels * 2;
        let needed = max_alignment + 500 * channels;
        let captured_snapshot = captured.wait_for_samples(needed + 1).await;
        assert!(
            captured_snapshot.len() > needed,
            "not enough captured samples after 60s for {label}: {} (needed {needed})",
            captured_snapshot.len(),
        );

        assert_captured_matches_reference(
            &captured_snapshot,
            &reference_f32,
            channels,
            sample_rate,
            max_alignment,
            sample_rate as usize * channels,
            0.01,
            label,
        );
    }
}

/// Seeking to 27s in track 2 must produce audio matching the reference from that point.
///
/// Verifies seek lands at the correct audio position by comparing captured samples
/// against the XLD reference starting at the 27s mark.
#[tokio::test]
async fn test_cue_ape_seek() {
    use bae_audio::decode_audio;

    let mut fixture = CueApeTestFixture::new()
        .await
        .unwrap_or_else(|e| panic!("failed to set up CUE/APE playback fixture: {e}"));

    let track_id = fixture.track_ids[1].clone();

    fixture
        .playback_handle
        .play_release(fixture.release_id.clone(), Some(track_id.clone()), false)
        .await
        .unwrap();
    // Drain the play stream; the seek below mints a fresh one.
    let _play_stream = fixture.next_capture_stream().await;

    // Wait for playback to start
    bae_playback::test_capture::wait_until_playing(&mut fixture.progress_rx, &track_id).await;

    // Seek to 27s — capture the new stream and wait for new audio post-seek
    fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(27)));
    let mut captured = fixture.next_capture_stream().await;

    bae_playback::test_capture::wait_for_seek(&mut fixture.progress_rx, &track_id).await;

    // Snapshot captured samples after seek has had time to produce audio.
    // The seek allocated its own buffer, so the captured samples start at the
    // seek position (not the original play position).
    let fixture_dir = bae_import::test_fixtures::cue_ape_dir();
    let reference_data =
        bae_util::test_files::read_fixture(fixture_dir.join("02 Test Artist - Track Two.flac"));
    let reference =
        decode_audio(bae_audio::test_samples::filled_sparse_buffer(&reference_data), None, None)
            .expect("decode reference");
    let channels = reference.channels as usize;
    let sample_rate = reference.sample_rate;
    let reference_f32 = samples_as_f32(&reference);

    let needed_for_seek = sample_rate as usize * channels;
    let captured_snapshot = captured.wait_for_samples(needed_for_seek).await;

    assert!(
        captured_snapshot.len() >= needed_for_seek,
        "Not enough captured samples after seek (60s): {} (needed {})",
        captured_snapshot.len(),
        needed_for_seek,
    );

    // The streaming AVIO decoder produces f32 samples through a different FFmpeg code path
    // than decode_audio (which produces i32). After seeking, this conversion difference is
    // larger because the decoder restarts at a frame boundary. Use a looser tolerance (0.02)
    // for the alignment phase and verify the seek landed in the correct region of the track.
    //
    // APE frames are ~73728 samples (~1.67s at 44100Hz). The seek may land at any frame
    // boundary within ~2s of the target.
    let seek_ms: u64 = 27000;
    let seek_sample = (seek_ms * sample_rate as u64 / 1000) as usize * channels;
    let snippet_len = 200 * channels; // Smaller snippet for faster search

    // Search the reference within a 3s window around the seek target
    let search_start = seek_sample.saturating_sub(sample_rate as usize * channels * 2);
    let search_end = seek_sample.min(reference_f32.len().saturating_sub(snippet_len));
    let step = 100 * channels; // ~2.3ms steps

    // Use SAD (sum of absolute differences) for alignment instead of max-diff.
    // This is more robust against individual sample conversion noise.
    let mut best_sad: f64 = f64::MAX;
    let mut best_ref_offset: usize = 0;

    let mut ref_offset = search_end;
    while ref_offset > search_start {
        let mut sad: f64 = 0.0;
        for i in 0..snippet_len {
            sad += (captured_snapshot[i] as f64 - reference_f32[ref_offset + i] as f64).abs();
            if sad > best_sad {
                break;
            }
        }
        if sad < best_sad {
            best_sad = sad;
            best_ref_offset = ref_offset;
        }
        if ref_offset < step {
            break;
        }
        ref_offset -= step;
    }

    let ref_time_ms = best_ref_offset as f64 / channels as f64 / sample_rate as f64 * 1000.0;
    let avg_diff = best_sad / snippet_len as f64;

    // Verify the seek landed reasonably close to the target (within 2s for APE frame alignment)
    let drift_ms = (seek_ms as f64 - ref_time_ms).abs();

    assert!(
        drift_ms < 2000.0,
        "Seek landed too far from target: wanted {:.0}ms, got {:.0}ms ({:.0}ms drift)",
        seek_ms,
        ref_time_ms,
        drift_ms,
    );

    // Verify the audio is roughly correct by checking average difference
    // The streaming decoder's f32 output has ~0.01-0.15 per-sample noise vs i32->f32,
    // but the average should be much lower for correct audio.
    assert!(
        avg_diff < 0.1,
        "Post-seek audio average difference too high ({:.4}), audio may be from wrong position.\n\
         Best ref offset {:.1}ms",
        avg_diff,
        ref_time_ms,
    );

    info!(
        "Post-seek audio aligned at {:.1}ms in reference (drift {:.1}ms, avg_diff {:.4}).",
        ref_time_ms, drift_ms, avg_diff,
    );
}

/// Auto-advance must not replay audio from before the track boundary.
///
/// The preload path must trim the decoder to the track's start sample
/// (`start_at_sample`). APE frames are large (~73728 samples) and a track starts
/// mid-frame, so without the trim the decoder emits the previous track's tail --
/// heard as a 1-6 second "skip back" on transition.
///
/// This test captures raw audio samples via CaptureAudioOutput, plays through
/// the auto-advance path, then compares the captured track 2 samples against
/// the XLD-split reference FLAC (exact ground truth).
#[tokio::test]
async fn test_cue_ape_auto_advance_no_replay() {
    use bae_audio::decode_audio;

    let mut fixture = CueApeTestFixture::new()
        .await
        .unwrap_or_else(|e| panic!("failed to set up CUE/APE playback fixture: {e}"));

    let track1_id = fixture.track_ids[0].clone();
    let track2_id = fixture.track_ids[1].clone();

    // Play track 1 and queue track 2 so auto-advance uses the preload path
    fixture
        .playback_handle
        .play_release(fixture.release_id.clone(), Some(track1_id.clone()), false)
        .await
        .unwrap();
    // Drain track 1's play stream. With gapless playback the auto-advance does
    // NOT mint a new stream — track 2 plays through the seek stream below, so
    // that single buffer holds track 1's tail followed by track 2.
    let _track1_play = fixture.next_capture_stream().await;
    fixture
        .playback_handle
        .add_to_queue(vec![track2_id.clone()])
        .await
        .expect("add_to_queue succeeds");

    // Wait for track 1 to start
    bae_playback::test_capture::wait_until_playing(&mut fixture.progress_rx, &track1_id).await;

    // Seek to 28s into the 30s track so it completes quickly, then gaplessly
    // auto-advances into track 2 within this same stream. This buffer therefore
    // holds track 1's 28s→30s tail followed by track 2.
    fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(28)));
    let mut captured = fixture.next_capture_stream().await;

    // Play track 1 out; track 2 starts via auto-advance, then capture samples.
    bae_playback::test_capture::play_to_track_end(&fixture.playback_handle, &fixture.audio_clock)
        .await;
    bae_playback::test_capture::wait_until_playing(&mut fixture.progress_rx, &track2_id).await;

    // === GROUND TRUTH: XLD-split reference FLAC ===
    let fixture_dir = bae_import::test_fixtures::cue_ape_dir();
    let reference_data =
        bae_util::test_files::read_fixture(fixture_dir.join("02 Test Artist - Track Two.flac"));
    let reference =
        decode_audio(bae_audio::test_samples::filled_sparse_buffer(&reference_data), None, None)
            .expect("decode reference");
    let channels = reference.channels as usize;
    let sample_rate = reference.sample_rate;

    // Convert reference i32 to f32
    let reference_f32 = samples_as_f32(&reference);

    // The capture is one gapless stream: track 1's 28s→30s tail, then track 2.
    // ~2s of track 1's tail precedes track 2, plus APE frame alignment (~1.7s
    // frames, FFmpeg seeks to a frame boundary). Search within 5s so the
    // alignment locks onto track 2's start past track 1's tail. If the
    // start-sample trim is broken, track 2's audio would be shifted and the
    // alignment would exceed tolerance.
    let max_alignment = sample_rate as usize * channels * 5;
    let needed = max_alignment + 500 * channels;
    let captured_snapshot = captured.wait_for_samples(needed + 1).await;
    assert!(
        captured_snapshot.len() > needed,
        "not enough captured samples after 60s: {} (needed {needed})",
        captured_snapshot.len(),
    );

    // The streaming AVIO decoder's SwrContext f32 output can differ slightly from
    // decode_audio's i32→f32 path for the same audio; the decoder-level test
    // (test_cue_ape_track2_samples_match_xld_reference) verifies exact sample
    // correctness. Here the 0.01 tolerance catches the real bug (wrong track
    // audio, diffs > 0.1) while allowing that f32 conversion noise.
    assert_captured_matches_reference(
        &captured_snapshot,
        &reference_f32,
        channels,
        sample_rate,
        max_alignment,
        sample_rate as usize * channels,
        0.01,
        "track 2 after auto-advance",
    );
}
