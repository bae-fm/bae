use crate::test_playback_behavior::fixtures::*;
use crate::test_playback_behavior::support::*;
use std::sync::LazyLock;

// Pregap tests. The CUE/FLAC fixture's track 2 has a 2s pregap (INDEX 00 at
// 8s, INDEX 01 at 10s). Play and Next skip it, so the track's first position
// is 0 or later; auto-advance plays it, so its first position is negative.

async fn test_direct_play_skips_pregap(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let pregapped_track_id = fixture.track_ids[1].clone();

            fixture.library.play_track(&fixture.playback_handle, &pregapped_track_id).await;
            wait_for_state_on(&mut fixture.progress_rx, |s| {
                matches!(s, PlaybackState::Playing { track, .. }
                if track.track_id == pregapped_track_id)
            })
            .await
            .expect("the pregapped track should start playing");

            let first_position = first_position_of(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
            )
            .await;
            assert!(
                first_position >= 0,
                "direct play should skip the 2s pregap and start the track at 0; \
         got {first_position}ms (a played pregap starts below zero)",
            );
            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
                |ms| ms > 600,
            )
            .await
            .expect("the position should climb into the track after the skipped pregap");
        },
    )
    .await;
}

async fn test_next_button_skips_pregap(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let first_track_id = fixture.track_ids[0].clone();
            let pregapped_track_id = fixture.track_ids[1].clone();

            fixture.library.play_track(&fixture.playback_handle, &first_track_id).await;
            wait_for_state_on(&mut fixture.progress_rx, |s| {
                matches!(s, PlaybackState::Playing { .. })
            })
            .await
            .expect("the first track should start playing");

            // Next is a direct selection: it skips the incoming track's pregap.
            fixture.playback_handle.next();
            wait_for_state_on(&mut fixture.progress_rx, |s| {
                matches!(s, PlaybackState::Playing { track, .. }
                if track.track_id == pregapped_track_id)
            })
            .await
            .expect("Next should switch to the pregapped track");

            let first_position = first_position_of(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
            )
            .await;
            assert!(
                first_position >= 0,
                "Next should skip the 2s pregap and start the track at 0; \
         got {first_position}ms (a played pregap starts below zero)",
            );
            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
                |ms| ms > 600,
            )
            .await
            .expect("the position should climb into the track after the skipped pregap");
        },
    )
    .await;
}

async fn test_auto_advance_plays_pregap(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let first_track_id = fixture.track_ids[0].clone();
            let pregapped_track_id = fixture.track_ids[1].clone();

            fixture.library.play_track(&fixture.playback_handle, &first_track_id).await;
            wait_for_state_on(&mut fixture.progress_rx, |s| {
                matches!(s, PlaybackState::Playing { track, .. }
                if track.track_id == first_track_id)
            })
            .await
            .expect("the first track should start playing");

            // Track 1 runs 0–8s; seek near its end so it crosses into track 2's pregap.
            fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(7)));
            play_to_track_end(&fixture.playback_handle, &fixture.audio_clock).await;
            wait_for_state_on(&mut fixture.progress_rx, |s| {
                matches!(s, PlaybackState::Playing { track, .. }
                if track.track_id == pregapped_track_id)
            })
            .await
            .expect("playback should auto-advance into the pregapped track");

            let first_position = first_position_of(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
            )
            .await;
            assert!(
                first_position < 0,
                "auto-advance should play the pregap with a negative countdown; \
         the track's first position was {first_position}ms",
            );

            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
                |ms| ms > 600,
            )
            .await
            .expect("once the pregap passes, position should climb into the track");
        },
    )
    .await;
}

/// Played from its first track, the album runs to its end: every track plays on
/// to its last seconds, track 2 from its pregap, and no boundary rebuilds the
/// stream.
async fn the_whole_album_plays_to_its_end(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let tracks = fixture.track_ids.clone();
            play_and_wait_on(
                &fixture.library,
                &fixture.playback_handle,
                &mut fixture.progress_rx,
                &tracks[0],
            )
            .await;

            let mut spans = std::collections::HashMap::<String, (i64, i64)>::new();
            let mut completed_early = Vec::new();
            play_until(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                |event| match event {
                    PlaybackProgress::PositionUpdate { position_ms, track_id, .. } => {
                        let near_the_end = track_id == tracks[2] && position_ms > 9_000;
                        let span = spans.entry(track_id).or_insert((position_ms, position_ms));
                        *span = (span.0.min(position_ms), span.1.max(position_ms));
                        near_the_end.then_some(())
                    }
                    PlaybackProgress::TrackCompleted { track_id } => {
                        completed_early.push(track_id);
                        None
                    }
                    _ => None,
                },
            )
            .await
            .expect("the album plays on to the last track's last second");
            // Only the last track's end stops the stream: the others hand over.
            assert_eq!(completed_early, Vec::<String>::new());

            play_to_track_end(&fixture.playback_handle, &fixture.audio_clock).await;
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(
                    event,
                    PlaybackProgress::TrackCompleted { track_id } if track_id == tracks[2]
                )
                .then_some(())
            })
            .await
            .expect("the last track completes");

            assert!(spans[&tracks[0]].1 > 7_000, "track 1 plays out: {spans:?}");
            assert!(spans[&tracks[1]].0 < 0, "track 2 plays its pregap: {spans:?}");
            assert!(spans[&tracks[1]].1 > 9_000, "track 2 plays out: {spans:?}");
        },
    )
    .await;
}

/// A seek to a time before the track's start lands in its pregap, which plays,
/// and then the track.
async fn a_seek_into_a_pregap_plays_it_and_then_the_track(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let track_id = fixture.track_ids[1].clone();
            play_and_wait_on(
                &fixture.library,
                &fixture.playback_handle,
                &mut fixture.progress_rx,
                &track_id,
            )
            .await;

            fixture.playback_handle.seek(TrackTime::from_millis(-1_000));
            let landed = bae_util::test_channels::next_matching(
                &mut fixture.progress_rx,
                HANG_GUARD,
                |event| match event {
                    PlaybackProgress::Seeked { position_ms, .. } => Some(position_ms),
                    _ => None,
                },
            )
            .await
            .expect("the seek reports where it landed");
            assert_eq!(landed, -1_000);
            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &track_id,
                |ms| ms > 600,
            )
            .await
            .expect("playback goes on from the pregap into the track");
        },
    )
    .await;
}

/// Seeking 3 s into CUE/FLAC track 2, which starts mid-album after a 2 s
/// pregap, plays audio from 3 s into the XLD reference, which starts at INDEX
/// 01: a seek counts from the track's start, as the player shows it.
async fn test_cue_flac_seek(shape: AlbumShape) {
    use bae_audio::decode_audio;

    // The device plays only as the test lets it: at full speed the decoder
    // could finish track 2 and move to the next track before the seek lands,
    // leaving nothing after the seek.
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let track_id = fixture.track_ids[1].clone();

            fixture.library.play_track(&fixture.playback_handle, &track_id).await;
            // The seek below starts a new capture stream.
            let _play_stream = fixture.next_capture_stream().await;

            let started = bae_util::test_channels::next_matching(
                &mut fixture.progress_rx,
                HANG_GUARD,
                |event| {
                    matches!(
                        event,
                        PlaybackProgress::StateChanged { state: PlaybackState::Playing { .. } }
                    )
                    .then_some(())
                },
            )
            .await;
            assert!(started.is_some(), "Playback should start");

            fixture.playback_handle.seek(TrackTime::from_millis(3_000));
            let mut captured = fixture.next_capture_stream().await;

            bae_playback::test_capture::wait_for_seek(&mut fixture.progress_rx, &track_id).await;

            let fixture_dir = bae_audio::test_fixtures::cue_flac_dir();
            let reference_data = bae_util::test_files::read_fixture(
                fixture_dir.join("02 Test Artist - Track Two (White Noise).flac"),
            );
            let reference = decode_audio(
                bae_audio::test_samples::filled_sparse_buffer(&reference_data),
                None,
                None,
            )
            .expect("decode reference");
            let channels = reference.channels as usize;
            let sample_rate = reference.sample_rate;
            let reference_f32 = samples_as_f32(&reference);

            // One second of samples.
            let target_samples = sample_rate as usize * channels;
            let captured_snapshot = captured.wait_for_samples(target_samples).await;

            assert!(!captured_snapshot.is_empty(), "No samples captured after seek",);

            // Search the whole reference for the match.
            let snippet_len = 200 * channels;
            let step = 100 * channels;

            let mut best_sad: f64 = f64::MAX;
            let mut best_ref_offset: usize = 0;

            let search_end = reference_f32.len().saturating_sub(snippet_len);
            for ref_offset in (0..search_end).step_by(step) {
                let mut sad: f64 = 0.0;
                for i in 0..snippet_len.min(captured_snapshot.len()) {
                    sad +=
                        (captured_snapshot[i] as f64 - reference_f32[ref_offset + i] as f64).abs();
                    if sad > best_sad {
                        break;
                    }
                }
                if sad < best_sad {
                    best_sad = sad;
                    best_ref_offset = ref_offset;
                }
            }

            let ref_time_ms =
                best_ref_offset as f64 / channels as f64 / sample_rate as f64 * 1000.0;
            let avg_diff = best_sad / snippet_len as f64;

            assert!(
                (ref_time_ms - 3_000.0).abs() < 20.0,
                "the seek to 3 s into the track played audio from {ref_time_ms:.1}ms into it",
            );

            // This only checks where the audio came from; test_cue_flac.rs checks exact samples.
            assert!(
        avg_diff < 0.5,
        "Post-seek audio average difference too high ({:.4}), audio may be from wrong position.\n\
         Best alignment at {:.1}ms in reference.",
        avg_diff,
        ref_time_ms,
    );

            debug!(
                "Post-seek CUE/FLAC audio aligned at {:.1}ms in reference (avg_diff {:.4}).",
                ref_time_ms, avg_diff,
            );
        },
    )
    .await;
}

/// A seek counts from the track's start (INDEX 01), as the player shows it: on
/// CUE/FLAC track 2, after its 2 s pregap, a seek to 4 s shows 4 s and plays on
/// from there.
async fn seek_lands_at_the_track_time_it_names(shape: AlbumShape) {
    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let track_id = fixture.track_ids[1].clone();
            play_and_wait_on(
                &fixture.library,
                &fixture.playback_handle,
                &mut fixture.progress_rx,
                &track_id,
            )
            .await;

            fixture.playback_handle.seek(TrackTime::from_millis(4_000));
            let seeked = bae_util::test_channels::next_matching(
                &mut fixture.progress_rx,
                HANG_GUARD,
                |event| match event {
                    PlaybackProgress::Seeked { position_ms, track_id: tid, .. }
                        if tid == track_id =>
                    {
                        Some(position_ms)
                    }
                    _ => None,
                },
            )
            .await
            .expect("the seek reports where it landed");
            assert_eq!(seeked, 4_000, "the seek shows the track time it named");
            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &track_id,
                |ms| (4_000..5_000).contains(&ms),
            )
            .await
            .expect("playback goes on from 4 s into the track");
        },
    )
    .await;
}

/// A restore with no saved position starts CUE/FLAC track 2 at its start, past
/// its 2 s pregap, and shows it there: at 0, not 2 s before it.
async fn restore_without_a_saved_position_shows_the_track_start(shape: AlbumShape) {
    let (library, imported) = imported_release_setup(
        create_cue_flac_test_album(),
        "test",
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        |dir| generate_cue_flac_album(dir, dir.path(), shape),
    )
    .await
    .expect("import the CUE/FLAC album");
    library
        .manager()
        .write_resume_point(&imported.release_id, imported.track_ids[1].clone(), None)
        .await
        .unwrap();

    let (handle, _capture_rx, _audio_clock) = start_capture_service(&library).await;
    let mut progress_rx = handle.subscribe_progress();
    // A restore is a load, not a seek, so it sends its position as a position.
    let shown =
        bae_util::test_channels::next_matching(&mut progress_rx, HANG_GUARD, |event| match event {
            PlaybackProgress::PositionUpdate { position_ms, .. } => Some(Ok(position_ms)),
            PlaybackProgress::Seeked { .. } => Some(Err("the restore sent a Seeked")),
            _ => None,
        })
        .await;
    assert_eq!(shown, Some(Ok(0)), "the restored track shows its start");

    handle.stop();
}

/// Direct play of CUE/FLAC track 2 skips its 2s pregap: the captured audio
/// matches the XLD reference from INDEX 01.
async fn test_direct_play_skips_pregap_cue_flac(shape: AlbumShape) {
    use bae_audio::decode_audio;

    with_fixture(
        async { CueFlacTestFixture::of(shape).await.expect("set up the CUE/FLAC fixture") },
        async |fixture| {
            let track_id = fixture.track_ids[1].clone();

            // The audio the device captures is what shows where playback started.
            fixture.library.play_track(&fixture.playback_handle, &track_id).await;
            let mut captured = fixture.next_capture_stream().await;

            // XLD splits at INDEX 01, so the reference has no pregap.
            let fixture_dir = bae_audio::test_fixtures::cue_flac_dir();
            let reference_data = bae_util::test_files::read_fixture(
                fixture_dir.join("02 Test Artist - Track Two (White Noise).flac"),
            );
            let reference = decode_audio(
                bae_audio::test_samples::filled_sparse_buffer(&reference_data),
                None,
                None,
            )
            .expect("decode reference");
            let channels = reference.channels as usize;
            let sample_rate = reference.sample_rate;
            let reference_f32 = samples_as_f32(&reference);

            // Two seconds of samples.
            let target_samples = sample_rate as usize * channels * 2;
            let captured_snapshot = captured.wait_for_samples(target_samples).await;

            // Had the pregap played, the start of the reference would not be found
            // within the first tenth of a second.
            let snippet_len = 500 * channels;
            let max_alignment = sample_rate as usize * channels / 10;

            assert!(
                captured_snapshot.len() > max_alignment + snippet_len,
                "Not enough captured samples: {}",
                captured_snapshot.len(),
            );

            let mut best_max_diff: f32 = f32::MAX;
            let mut best_offset: usize = 0;
            for offset in 0..max_alignment.min(captured_snapshot.len().saturating_sub(snippet_len))
            {
                let mut max_diff: f32 = 0.0;
                for i in 0..snippet_len.min(reference_f32.len()) {
                    let diff = (captured_snapshot[offset + i] - reference_f32[i]).abs();
                    max_diff = max_diff.max(diff);
                    if max_diff > best_max_diff {
                        break;
                    }
                }
                if max_diff < best_max_diff {
                    best_max_diff = max_diff;
                    best_offset = offset;
                }
            }

            let offset_ms = best_offset as f64 / channels as f64 / sample_rate as f64 * 1000.0;

            assert!(
        best_max_diff < 0.01,
        "Direct play did not skip pregap: captured audio doesn't match reference at INDEX 01.\n\
         Best offset {:.1}ms, max sample diff {:.6}",
        offset_ms,
        best_max_diff,
    );

            let compare_count = (sample_rate as usize * channels)
                .min(captured_snapshot.len() - best_offset)
                .min(reference_f32.len());

            for i in 0..compare_count {
                let diff = (captured_snapshot[best_offset + i] - reference_f32[i]).abs();
                assert!(
                    diff < 0.01,
                    "AUDIO MISMATCH at index {} ({:.1}ms): pregap may not be properly skipped",
                    i,
                    i as f64 / channels as f64 / sample_rate as f64 * 1000.0,
                );
            }

            debug!(
        "Direct play correctly skips pregap ({} samples match after INDEX 01, offset {:.1}ms).",
        compare_count, offset_ms,
    );
        },
    )
    .await;
}

/// A three-track CUE album of noise written here. Track 2 has a 2.5 s pregap of
/// silence (INDEX 00 at 0:05, INDEX 01 188 CD frames later), track 3 has none.
/// On the album: track 1 spans 0:00–0:05, track 2 0:05–0:17.5 (10 s after its
/// pregap), track 3 0:17.5–0:28. Times past 0:07 are ~7 ms later than written,
/// since 2.5 s is 187.5 CD frames.
fn generate_back_album_files(dir: &bae_util::test_files::TestFolder, shape: AlbumShape) {
    let files = match shape {
        AlbumShape::OneFile => &BACK_ALBUM_ONE_FILE,
        AlbumShape::FilePerTrack => &BACK_ALBUM_PER_TRACK,
    };
    write_album_files(dir, dir.path(), files);
}

static BACK_ALBUM_ONE_FILE: LazyLock<AlbumFiles> =
    LazyLock::new(|| back_album(AlbumShape::OneFile));
static BACK_ALBUM_PER_TRACK: LazyLock<AlbumFiles> =
    LazyLock::new(|| back_album(AlbumShape::FilePerTrack));

fn back_album(shape: AlbumShape) -> AlbumFiles {
    const SAMPLE_RATE: u32 = 44_100;
    const FILE_SECONDS: u32 = 28;
    let (pregap_at, starts_at) = (5 * 75, 7 * 75 + 38);
    let tracks = [
        CueTrack { pregap_at: None, starts_at: 0 },
        CueTrack { pregap_at: Some(pregap_at), starts_at },
        CueTrack { pregap_at: None, starts_at: 17 * 75 + 38 },
    ];
    let at = |cd_frame| sample_at(cd_frame, SAMPLE_RATE, 2);
    let mut samples = noise(at(FILE_SECONDS * 75), 0x0bac);
    samples[at(pregap_at)..at(starts_at)].fill(0);
    cue_album_files(shape, &tracks, &samples, SAMPLE_RATE, 2)
}

fn create_back_album() -> DiscogsRelease {
    DiscogsRelease {
        artists: vec![bae_catalogs::test_releases::discogs_artist("test-artist-1", "Test Artist")],
        master_id: Some("back-album-master".to_string()),
        ..bae_catalogs::test_releases::discogs_test_release(
            "back-album-release",
            "Back Album",
            &[("Back One", "0:05"), ("Back Two", "0:10"), ("Back Three", "0:10")],
        )
    }
}

/// Back on track 2, whose 2.5 s pregap a restart skips: the restarted track
/// starts 2.5 s into its audio, but Back 1 s later still counts 1 s and goes
/// to track 1.
async fn back_twice_on_a_pregapped_track_reaches_the_previous_track(shape: AlbumShape) {
    with_fixture(
        async {
            CueFlacTestFixture::import(create_back_album(), |dir| {
                generate_back_album_files(dir, shape)
            })
            .await
            .expect("set up the Back album fixture")
        },
        async |fixture| {
            let first_track_id = fixture.track_ids[0].clone();
            let pregapped_track_id = fixture.track_ids[1].clone();
            assert_back_twice_reaches_previous(fixture, &pregapped_track_id, &first_track_id).await;
        },
    )
    .await;
}

/// Back on track 3, which has no pregap, works the same way.
async fn back_twice_on_a_track_without_pregap_reaches_the_previous_track(shape: AlbumShape) {
    with_fixture(
        async {
            CueFlacTestFixture::import(create_back_album(), |dir| {
                generate_back_album_files(dir, shape)
            })
            .await
            .expect("set up the Back album fixture")
        },
        async |fixture| {
            let pregapped_track_id = fixture.track_ids[1].clone();
            let plain_track_id = fixture.track_ids[2].clone();
            assert_back_twice_reaches_previous(fixture, &plain_track_id, &pregapped_track_id).await;
        },
    )
    .await;
}

/// Play the 10 s `track_id`, press Back 5 s in (it restarts), then press Back
/// again 1 s into the restarted track (it plays `previous_track_id`).
async fn assert_back_twice_reaches_previous(
    fixture: &mut CueFlacTestFixture,
    track_id: &str,
    previous_track_id: &str,
) {
    play_and_wait_on(
        &fixture.library,
        &fixture.playback_handle,
        &mut fixture.progress_rx,
        track_id,
    )
    .await;
    fixture.playback_handle.seek_by_ratio(0.5);
    wait_for_track_position_where(
        &fixture.playback_handle,
        &fixture.audio_clock,
        &mut fixture.progress_rx,
        track_id,
        |ms| ms >= 5_000,
    )
    .await
    .expect("the seek lands halfway into the track and plays on");

    fixture.playback_handle.previous();
    wait_for_state_on(
        &mut fixture.progress_rx,
        |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == track_id),
    )
    .await
    .expect("Back 5 s into the track restarts it");
    // Updates the stream queued before the restart report 5 s or more, so one
    // under 3 s is the restarted track's.
    let restarted_at = wait_for_track_position_where(
        &fixture.playback_handle,
        &fixture.audio_clock,
        &mut fixture.progress_rx,
        track_id,
        |ms| ms < 3_000,
    )
    .await
    .expect("the restarted track reports a position near its start");
    assert!(
        restarted_at >= 0,
        "a restart skips the pregap and starts the track at 0; got {restarted_at}ms",
    );
    wait_for_track_position_where(
        &fixture.playback_handle,
        &fixture.audio_clock,
        &mut fixture.progress_rx,
        track_id,
        |ms| (1_000..3_000).contains(&ms),
    )
    .await
    .expect("the restarted track plays on to 1 s");

    fixture.playback_handle.previous();
    let landed =
        wait_for_state_on(&mut fixture.progress_rx, |s| matches!(s, PlaybackState::Playing { .. }))
            .await
            .expect("Back plays a track");
    let PlaybackState::Playing { track: landed, .. } = landed else {
        unreachable!("the wait matched only Playing");
    };
    assert_eq!(
        landed.track_id, previous_track_id,
        "Back 1 s into the restarted track should play the previous track, not restart \
         {track_id} again",
    );
}

/// Back 5 s into the paused track 2 restarts it at its start, past its 2.5 s
/// pregap, and shows it there. It stays paused, so no playing audio reports
/// that position: the restart has to show it, or the bar keeps showing 5 s.
async fn back_on_a_paused_track_shows_the_track_start(shape: AlbumShape) {
    with_fixture(
        async {
            CueFlacTestFixture::import(create_back_album(), |dir| {
                generate_back_album_files(dir, shape)
            })
            .await
            .expect("set up the Back album fixture")
        },
        async |fixture| {
            let pregapped_track_id = fixture.track_ids[1].clone();
            play_and_wait_on(
                &fixture.library,
                &fixture.playback_handle,
                &mut fixture.progress_rx,
                &pregapped_track_id,
            )
            .await;
            fixture.playback_handle.seek_by_ratio(0.5);
            wait_for_track_position_where(
                &fixture.playback_handle,
                &fixture.audio_clock,
                &mut fixture.progress_rx,
                &pregapped_track_id,
                |ms| ms >= 5_000,
            )
            .await
            .expect("the seek lands halfway into the track and plays on");
            pause_on_back_album(fixture, &pregapped_track_id).await;

            fixture.playback_handle.previous();
            assert_paused_load_shows_start(fixture, &pregapped_track_id).await;
        },
    )
    .await;
}

/// Next on the paused track 2 goes to track 3 still paused, and shows track 3
/// at its start rather than nothing.
async fn next_on_a_paused_track_shows_the_next_track_start(shape: AlbumShape) {
    with_fixture(
        async {
            CueFlacTestFixture::import(create_back_album(), |dir| {
                generate_back_album_files(dir, shape)
            })
            .await
            .expect("set up the Back album fixture")
        },
        async |fixture| {
            let pregapped_track_id = fixture.track_ids[1].clone();
            let next_track_id = fixture.track_ids[2].clone();
            play_and_wait_on(
                &fixture.library,
                &fixture.playback_handle,
                &mut fixture.progress_rx,
                &pregapped_track_id,
            )
            .await;
            pause_on_back_album(fixture, &pregapped_track_id).await;

            fixture.playback_handle.next();
            assert_paused_load_shows_start(fixture, &next_track_id).await;
        },
    )
    .await;
}

/// Pause the playing `track_id` and wait until it reports Paused.
async fn pause_on_back_album(fixture: &mut CueFlacTestFixture, track_id: &str) {
    fixture.playback_handle.pause();
    wait_for_state_on(
        &mut fixture.progress_rx,
        |s| matches!(s, PlaybackState::Paused { track, .. } if track.track_id == track_id),
    )
    .await
    .expect("the track pauses");
}

/// The command just sent loaded `track_id` paused, and the position it sent
/// is `track_id`'s start. A load is not a seek, so it sends no `Seeked`.
async fn assert_paused_load_shows_start(fixture: &mut CueFlacTestFixture, track_id: &str) {
    let events = settled_events_on(&fixture.playback_handle, &mut fixture.progress_rx).await;
    assert!(
        !states_in(&events).iter().any(|s| matches!(s, PlaybackState::Playing { .. })),
        "a load from a paused track stays paused, got {:?}",
        states_in(&events),
    );
    assert!(
        !events.iter().any(|event| matches!(event, PlaybackProgress::Seeked { .. })),
        "a paused load sends no Seeked, got {events:?}",
    );
    assert!(
        events.iter().any(|event| matches!(
            event,
            PlaybackProgress::PositionUpdate { track_id: tid, position_ms: 0, .. } if tid == track_id
        )),
        "the paused load shows {track_id} at its start, got {events:?}",
    );
    let shown = fixture.playback_handle.subscribe_positions().positions().library;
    let shown = shown.expect("the UI has a position to show");
    assert_eq!(
        (shown.track_id.as_str(), shown.position_ms),
        (track_id, 0),
        "the position the UI shows is {track_id} at its start",
    );
}

over_album_shapes!(
    "current_thread":
    test_direct_play_skips_pregap,
    test_next_button_skips_pregap,
    test_auto_advance_plays_pregap,
    test_cue_flac_seek,
    seek_lands_at_the_track_time_it_names,
    restore_without_a_saved_position_shows_the_track_start,
    test_direct_play_skips_pregap_cue_flac,
    the_whole_album_plays_to_its_end,
    a_seek_into_a_pregap_plays_it_and_then_the_track,
    back_twice_on_a_pregapped_track_reaches_the_previous_track,
    back_twice_on_a_track_without_pregap_reaches_the_previous_track,
    back_on_a_paused_track_shows_the_track_start,
    next_on_a_paused_track_shows_the_next_track_start,
);
