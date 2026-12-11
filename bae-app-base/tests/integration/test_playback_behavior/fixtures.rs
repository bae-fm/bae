use super::support::*;
use std::sync::LazyLock;

/// Playing a track emits a bare `Loading`, then `Loading` with the prepared
/// track so the UI can show it while audio fills, then `Playing`.
#[tokio::test]
pub(super) async fn play_emits_bare_loading_then_loading_with_metadata_then_playing() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        assert!(!fixture.track_ids.is_empty(), "fixture must import at least one playable track");
        let track_id = fixture.track_ids[0].clone();

        fixture.library.play_track(&fixture.playback_handle, &track_id).await;
        let states =
            fixture.collect_states_until(|s| matches!(s, PlaybackState::Playing { .. })).await;

        let loading: Vec<&PlaybackState> =
            states.iter().filter(|s| matches!(s, PlaybackState::Loading { .. })).collect();
        assert!(
            loading.len() >= 2,
            "expected a bare Loading then a Loading with the prepared track, got {states:?}"
        );

        match loading[0] {
            PlaybackState::Loading { track: LoadingTrack::Unprepared(id), .. } => {
                assert_eq!(id, &track_id)
            }
            other => panic!("first Loading is emitted before the track is prepared, got {other:?}"),
        }

        let prepared_loading = loading
            .iter()
            .find_map(|s| match s {
                PlaybackState::Loading { track: LoadingTrack::Prepared(track), .. } => Some(track),
                _ => None,
            })
            .expect("a Loading carrying the prepared track must be emitted");
        assert_eq!(prepared_loading.track_id, track_id);

        let playing = states.last().expect("at least one state should be collected");
        assert!(
            matches!(playing, PlaybackState::Playing { track, .. } if track.track_id == track_id),
            "the terminal state must be Playing for the requested track, got {playing:?}"
        );
    })
    .await;
}

/// `seek` does no bounds check, so a seek past the end of a track must still
/// produce a `Seeked` or a `PlaybackError` rather than nothing.
#[tokio::test]
pub(super) async fn seek_past_end_of_track_signals_rather_than_hanging() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        fixture.library.play_track(&fixture.playback_handle, &fixture.track_ids[0]).await;
        fixture
            .wait_for_state(|s| matches!(s, PlaybackState::Playing { .. }))
            .await
            .expect("track should start playing");

        // Fixture tracks are 5 s long.
        fixture.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(600)));

        let signaled =
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(
                    event,
                    PlaybackProgress::Seeked { .. } | PlaybackProgress::PlaybackError { .. }
                )
                .then_some(())
            })
            .await;
        assert!(
            signaled.is_some(),
            "a seek past the end must signal (Seeked or PlaybackError), not freeze silently"
        );
    })
    .await;
}

/// On a track with no pregap, `seek_by_ratio` maps the ratio straight onto the
/// duration, so 0.5 lands well past the start and clearly before 1.0.
#[tokio::test]
pub(super) async fn seek_by_ratio_maps_to_a_proportional_position() {
    with_fixture(PlaybackTestFixture::new(), async |fixture| {
        fixture.library.play_track(&fixture.playback_handle, &fixture.track_ids[0]).await;
        fixture
            .wait_for_state(|s| matches!(s, PlaybackState::Playing { .. }))
            .await
            .expect("track should start playing");

        fixture.playback_handle.seek_by_ratio(0.5);
        let mid = fixture.wait_for_seeked().await.expect("Seeked for ratio 0.5");
        fixture.playback_handle.seek_by_ratio(1.0);
        let end = fixture.wait_for_seeked().await.expect("Seeked for ratio 1.0");

        assert!(mid > 1_000, "ratio 0.5 should land well past the start, got {mid}ms");
        assert!(
            end > mid + 1_000,
            "ratio 1.0 should land clearly later than 0.5 (mid={mid}ms end={end}ms)"
        );
    })
    .await;
}

/// The three-track album matching the `flac` fixtures.
pub(super) fn create_test_album() -> DiscogsRelease {
    DiscogsRelease {
        artists: vec![bae_catalogs::test_releases::discogs_artist("test-artist-1", "Test Artist")],
        master_id: Some("test-master-123".to_string()),
        ..bae_catalogs::test_releases::discogs_test_release(
            "test-playback-123",
            "Playback Test Album",
            &[("Test Track 1", "0:10"), ("Test Track 2", "0:10"), ("Test Track 3", "0:10")],
        )
    }
}
/// Copy the `flac` fixtures into `dir` and return their bytes.
pub(super) fn generate_test_flac_files(
    folder: &bae_util::test_files::TestFolder,
    dir: &std::path::Path,
) -> Vec<Vec<u8>> {
    let fixture_dir = bae_import::test_fixtures::flac_dir();
    let fixture_files =
        vec!["01 Test Track 1.flac", "02 Test Track 2.flac", "03 Test Track 3.flac"];
    let mut file_data = Vec::new();
    for fixture_name in fixture_files {
        let fixture_path = fixture_dir.join(fixture_name);
        let test_path = dir.join(fixture_name);
        let data = bae_util::test_files::read_fixture(&fixture_path);
        folder.write(&test_path, &data);
        file_data.push(data);
    }
    file_data
}
/// Copy the `cue_flac` fixture's FLAC and CUE files into `dir`.
pub(super) fn generate_cue_flac_files(
    folder: &bae_util::test_files::TestFolder,
    dir: &std::path::Path,
) {
    let fixture_dir = bae_audio::test_fixtures::cue_flac_dir();

    let flac_src = fixture_dir.join("Test Album.flac");
    let flac_dst = dir.join("Test Album.flac");
    let flac_data = bae_util::test_files::read_fixture(&flac_src);
    folder.write(&flac_dst, &flac_data);

    let cue_src = fixture_dir.join("Test Album.cue");
    let cue_dst = dir.join("Test Album.cue");
    let cue_data = bae_util::test_files::read_fixture(&cue_src);
    folder.write(&cue_dst, &cue_data);
}

/// The three-track album matching the `cue_flac` fixture.
pub(super) fn create_cue_flac_test_album() -> DiscogsRelease {
    DiscogsRelease {
        country: Some("Test Country".to_string()),
        artists: vec![bae_catalogs::test_releases::discogs_artist("test-artist-1", "Test Artist")],
        master_id: Some("test-master-cue-flac".to_string()),
        ..bae_catalogs::test_releases::discogs_test_release(
            "cue-flac-test-release",
            "Test Album",
            &[
                ("Track One (Silence)", "0:10"),
                ("Track Two (White Noise)", "0:10"),
                ("Track Three (Brown Noise)", "0:10"),
            ],
        )
    }
}

/// How an album's audio is laid out in its files. The tracks, their pregaps and
/// their timelines are the same in both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AlbumShape {
    /// One file for the whole album, which a CUE sheet cuts into tracks.
    OneFile,
    /// One file per track, each ending in the next track's pregap, as a rip
    /// with its gaps appended.
    FilePerTrack,
}

/// Where a track is on its album, in CD frames (1/75 s): its pregap (INDEX
/// 00), when it has one, and its start (INDEX 01).
pub(super) struct CueTrack {
    pub(super) pregap_at: Option<u32>,
    pub(super) starts_at: u32,
}

/// The index in interleaved samples of `channels` channels at `sample_rate`
/// where CD frame `cd_frame` starts.
pub(super) fn sample_at(cd_frame: u32, sample_rate: u32, channels: u32) -> usize {
    (u64::from(cd_frame) * u64::from(sample_rate) / 75) as usize * channels as usize
}

/// An album's files, each with its name: its FLACs and its CUE sheet.
pub(super) type AlbumFiles = Vec<(String, Vec<u8>)>;

/// Write `files` into `dir`.
pub(super) fn write_album_files(
    folder: &bae_util::test_files::TestFolder,
    dir: &std::path::Path,
    files: &AlbumFiles,
) {
    for (name, bytes) in files {
        folder.write(dir.join(name), bytes);
    }
}

/// The album of `samples` as FLAC files laid out as `shape`, with the CUE sheet
/// that names its `tracks`.
pub(super) fn cue_album_files(
    shape: AlbumShape,
    tracks: &[CueTrack],
    samples: &[i32],
    sample_rate: u32,
    channels: u32,
) -> AlbumFiles {
    bae_audio::init();
    let encode = |samples: &[i32]| {
        bae_audio::encode_i32(
            bae_audio::EncodeFormat::Flac { bits_per_sample: 16 },
            samples,
            sample_rate,
            channels,
        )
        .expect("encode an album file")
    };
    let time = |cd_frame: u32| {
        format!("{:02}:{:02}:{:02}", cd_frame / 75 / 60, cd_frame / 75 % 60, cd_frame % 75)
    };
    // The file each track's audio is in from INDEX 01, and where that file
    // starts on the album.
    let file_of = |track: usize| match shape {
        AlbumShape::OneFile => ("Album.flac".to_string(), 0),
        AlbumShape::FilePerTrack => (format!("{:02}.flac", track + 1), tracks[track].starts_at),
    };

    let mut cue = String::from("PERFORMER \"Test Artist\"\nTITLE \"Album\"\n");
    let mut named_file = None;
    for (index, track) in tracks.iter().enumerate() {
        // A pregap is in the file of the track before it.
        let (pregap_file, pregap_file_starts) = file_of(index.saturating_sub(1));
        let (file, file_starts) = file_of(index);
        let first_file = if track.pregap_at.is_some() { &pregap_file } else { &file };
        if named_file.as_ref() != Some(first_file) {
            cue += &format!("FILE \"{first_file}\" WAVE\n");
            named_file = Some(first_file.clone());
        }
        cue += &format!("  TRACK {:02} AUDIO\n    TITLE \"Track {}\"\n", index + 1, index + 1);
        if let Some(pregap_at) = track.pregap_at {
            cue += &format!("    INDEX 00 {}\n", time(pregap_at - pregap_file_starts));
        }
        if named_file.as_ref() != Some(&file) {
            cue += &format!("FILE \"{file}\" WAVE\n");
            named_file = Some(file.clone());
        }
        cue += &format!("    INDEX 01 {}\n", time(track.starts_at - file_starts));
    }
    let mut files = vec![("Album.cue".to_string(), cue.into_bytes())];
    match shape {
        AlbumShape::OneFile => files.push(("Album.flac".to_string(), encode(samples))),
        AlbumShape::FilePerTrack => {
            for (index, track) in tracks.iter().enumerate() {
                let start = sample_at(track.starts_at, sample_rate, channels);
                let end = tracks
                    .get(index + 1)
                    .map_or(samples.len(), |next| sample_at(next.starts_at, sample_rate, channels));
                files.push((file_of(index).0, encode(&samples[start..end])));
            }
        }
    }
    files
}

/// `count` samples of seeded white noise.
pub(super) fn noise(count: usize, seed: u64) -> Vec<i32> {
    use rand::{Rng, SeedableRng};
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    (0..count).map(|_| i32::from(rng.random::<i16>()) << 16).collect()
}

/// The `cue_flac` fixture's album laid out as `shape`. One file is the fixture
/// as it is checked in. One file per track cuts the same audio at its tracks,
/// with noise for the first track, which the fixture leaves silent.
pub(super) fn generate_cue_flac_album(
    folder: &bae_util::test_files::TestFolder,
    dir: &std::path::Path,
    shape: AlbumShape,
) {
    match shape {
        AlbumShape::OneFile => generate_cue_flac_files(folder, dir),
        AlbumShape::FilePerTrack => write_album_files(folder, dir, &CUE_FLAC_PER_TRACK),
    }
}

static CUE_FLAC_PER_TRACK: LazyLock<AlbumFiles> = LazyLock::new(|| {
    let data = bae_util::test_files::read_fixture(
        bae_audio::test_fixtures::cue_flac_dir().join("Test Album.flac"),
    );
    let mut audio =
        bae_audio::decode_audio(bae_audio::test_samples::filled_sparse_buffer(&data), None, None)
            .expect("decode the cue_flac fixture");
    // Track 1 runs 0-8 s, track 2's pregap 8-10 s.
    let track_one = sample_at(8 * 75, audio.sample_rate, audio.channels);
    audio.samples[..track_one].copy_from_slice(&noise(track_one, 0x0bae));
    let tracks = [
        CueTrack { pregap_at: None, starts_at: 0 },
        CueTrack { pregap_at: Some(8 * 75), starts_at: 10 * 75 },
        CueTrack { pregap_at: None, starts_at: 20 * 75 },
    ];
    cue_album_files(
        AlbumShape::FilePerTrack,
        &tracks,
        &audio.samples,
        audio.sample_rate,
        audio.channels,
    )
});

/// Playback of a three-track CUE/FLAC album: the `cue_flac` fixture's, or one a
/// test writes through `import`, on a capture device whose audio plays only
/// as the test lets it.
pub(super) struct CueFlacTestFixture {
    pub(super) playback_handle: bae_playback::PlaybackHandle,
    pub(super) progress_rx: bae_playback::PlaybackProgressFeed,
    pub(super) track_ids: Vec<String>,
    pub(super) library: TestLibrary,
    pub(super) capture_stream_rx: bae_playback::test_capture::CaptureStreamRx,
    pub(super) audio_clock: AudioClock,
    pub(super) _temp_dir: TestFolder,
    pub(super) _album_dir: TestFolder,
}

impl PlaybackFixture for CueFlacTestFixture {
    async fn close(self) {
        self.playback_handle.shutdown().await;
        self.library.manager().close().await.expect("close the test library");
    }
}

impl CueFlacTestFixture {
    pub(super) async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Self::of(AlbumShape::OneFile).await
    }

    /// The `cue_flac` album laid out as `shape`.
    pub(super) async fn of(shape: AlbumShape) -> Result<Self, Box<dyn std::error::Error>> {
        Self::import(create_cue_flac_test_album(), |dir| {
            generate_cue_flac_album(dir, dir.path(), shape)
        })
        .await
    }

    /// Import a three-track CUE/FLAC album that `generate_files` writes, and
    /// play it.
    pub(super) async fn import(
        album: DiscogsRelease,
        generate_files: impl FnOnce(&bae_util::test_files::TestFolder),
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let (library, imported) = imported_release_setup(
            album,
            "test",
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            generate_files,
        )
        .await?;
        assert_eq!(imported.track_ids.len(), 3, "Should have 3 tracks from CUE/FLAC");
        let (playback_handle, capture_stream_rx, audio_clock) =
            bae_app_base::test_libraries::start_manual_playback(&library).await;
        let progress_rx = playback_handle.subscribe_progress();
        Ok(Self {
            playback_handle,
            progress_rx,
            track_ids: imported.track_ids,
            library,
            capture_stream_rx,
            audio_clock,
            _temp_dir: imported.temp_dir,
            _album_dir: imported.album_dir,
        })
    }

    /// The next transition's captured stream, in the order streams were created.
    pub(super) async fn next_capture_stream(&mut self) -> bae_playback::CapturedStream {
        bae_playback::test_capture::next_capture_stream(&mut self.capture_stream_rx).await
    }
}

/// The side-pause album playing through a capture sink, plus the library
/// manager the side-pause setting is written through.
pub(super) struct SidePauseTestFixture {
    pub(super) playback_handle: bae_playback::PlaybackHandle,
    pub(super) library: TestLibrary,
    pub(super) progress_rx: bae_playback::PlaybackProgressFeed,
    pub(super) track_ids: Vec<String>,
    pub(super) release_id: String,
    pub(super) capture_stream_rx: bae_playback::test_capture::CaptureStreamRx,
    /// The service's playback clock. Nothing moves it but the test, so a
    /// side-pause countdown runs out exactly when the test says.
    pub(super) clock: Arc<bae_playback::ManualPlaybackClock>,
    /// The capture device's audio time, which only the test moves.
    pub(super) audio_clock: AudioClock,
    pub(super) _temp_dir: TestFolder,
    pub(super) _album_dir: TestFolder,
}

impl PlaybackFixture for SidePauseTestFixture {
    async fn close(self) {
        self.playback_handle.shutdown().await;
        self.library.manager().close().await.expect("close the test library");
    }
}

impl SidePauseTestFixture {
    pub(super) async fn new(
        format: &str,
        positions: [&str; 3],
        pause_between_sides: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_settings(format, positions, pause_between_sides, SidePauseCountdown::Off).await
    }

    /// A vinyl A1/A2/B1 fixture that pauses between sides with `countdown`.
    pub(super) async fn with_countdown(
        countdown: SidePauseCountdown,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_settings("Vinyl", ["A1", "A2", "B1"], true, countdown).await
    }

    pub(super) async fn with_settings(
        format: &str,
        positions: [&str; 3],
        pause_between_sides: bool,
        countdown: SidePauseCountdown,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_settings_on(format, positions, pause_between_sides, countdown, |clock| clock)
            .await
    }

    /// [`Self::with_countdown`] with the service timing the countdown on the
    /// clock `service_clock` makes of the fixture's.
    pub(super) async fn with_countdown_on(
        countdown: SidePauseCountdown,
        service_clock: impl FnOnce(bae_playback::PlaybackClockRef) -> bae_playback::PlaybackClockRef,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_settings_on("Vinyl", ["A1", "A2", "B1"], true, countdown, service_clock).await
    }

    async fn with_settings_on(
        format: &str,
        positions: [&str; 3],
        pause_between_sides: bool,
        countdown: SidePauseCountdown,
        service_clock: impl FnOnce(bae_playback::PlaybackClockRef) -> bae_playback::PlaybackClockRef,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let import_ids = SequentialIds::new();
        let import_id = import_ids.new_id().to_string();
        let (library, imported) = imported_release_setup(
            create_side_pause_test_album(format, positions),
            "side-pause",
            import_id,
            |album_dir| {
                let _track_data = generate_test_flac_files(album_dir, album_dir.path());
            },
        )
        .await?;
        // Set before the playback service starts, so its first preload reads
        // them.
        library.preferences().set_pause_between_sides(pause_between_sides).await?;
        library.preferences().set_side_pause_countdown(countdown).await?;
        assert_eq!(imported.track_ids.len(), 3, "side-pause fixture imports 3 tracks");

        let clock = Arc::new(bae_playback::ManualPlaybackClock::new(side_pause_clock_start()));
        let (playback_handle, capture_stream_rx, audio_clock) =
            bae_app_base::test_libraries::start_manual_playback_with_clock(
                &library,
                service_clock(clock.clone()),
            )
            .await;
        let progress_rx = playback_handle.subscribe_progress();
        Ok(Self {
            playback_handle,
            library,
            progress_rx,
            track_ids: imported.track_ids,
            release_id: imported.release_id,
            capture_stream_rx,
            clock,
            audio_clock,
            _temp_dir: imported.temp_dir,
            _album_dir: imported.album_dir,
        })
    }

    /// Toggle `pause_between_sides` the way `AppServices::set_pause_between_sides`
    /// does; this fixture has no `AppServices`.
    pub(super) async fn set_pause_between_sides_mid_track(&self, enabled: bool) {
        self.library
            .preferences()
            .set_pause_between_sides(enabled)
            .await
            .expect("set_pause_between_sides");
        if enabled {
            self.playback_handle.reevaluate_side_pause_staging();
        }
    }

    pub(super) async fn wait_for_state<F>(&mut self, predicate: F) -> Option<PlaybackState>
    where
        F: Fn(&PlaybackState) -> bool,
    {
        wait_for_state_on(&mut self.progress_rx, predicate).await
    }

    /// See `settled_events_on`.
    pub(super) async fn settled_events(&mut self) -> Vec<PlaybackProgress> {
        settled_events_on(&self.playback_handle, &mut self.progress_rx).await
    }

    pub(super) async fn next_capture_stream(&mut self) -> bae_playback::CapturedStream {
        bae_playback::test_capture::next_capture_stream(&mut self.capture_stream_rx).await
    }

    pub(super) async fn play_release_from(&self, track_id: &str) {
        let played = self
            .playback_handle
            .play_release(self.release_id.clone(), Some(track_id.to_string()), false)
            .await
            .expect("the play is answered");
        assert_eq!(played, bae_playback::PlayOutcome::Playing);
    }

    /// Seek to 200 ms before the end of the 5 s track, and let the device play
    /// it out. Commands run in order, so anything that must apply at the
    /// boundary goes before this.
    pub(super) async fn play_out_from_near_the_end(&self) {
        self.playback_handle
            .seek(TrackTime::from_duration(Duration::from_secs(4) + Duration::from_millis(800)));
        play_to_track_end(&self.playback_handle, &self.audio_clock).await;
    }

    pub(super) async fn wait_for_playing_track(&mut self, track_id: &str, message: &str) {
        self.wait_for_state(
            |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == track_id),
        )
        .await
        .expect(message);
    }

    pub(super) async fn play_track_and_wait(&mut self, track_id: &str) {
        self.play_release_from(track_id).await;
        self.wait_for_playing_track(track_id, "track before side boundary should start").await;
    }

    pub(super) async fn wait_for_side_pause(
        &mut self,
        expected_ended: SideHeading,
    ) -> PlaybackState {
        self.wait_for_state(|s| {
            matches!(
                s,
                PlaybackState::Paused {
                    reason: PlaybackPauseReason::SideEnded(prompt),
                    ..
                } if prompt.ended == expected_ended
            )
        })
        .await
        .expect("side boundary should pause")
    }

    pub(super) async fn play_to_side_pause(
        &mut self,
        track_id: &str,
        expected_ended: SideHeading,
    ) -> PlaybackState {
        self.play_track_and_wait(track_id).await;
        self.play_out_from_near_the_end().await;
        self.wait_for_side_pause(expected_ended).await
    }
}

/// Where a side-pause fixture's playback clock starts.
pub(super) fn side_pause_clock_start() -> time::UtcDateTime {
    bae_util::timestamp::parse_rfc3339("2026-01-01T00:00:00Z").unwrap()
}

pub(super) fn create_side_pause_test_album(format: &str, positions: [&str; 3]) -> DiscogsRelease {
    let mut release = create_test_album();
    release.id = format!("side-pause-{format}-{}", positions.join("_"));
    release.title = format!("{format} Side Pause Fixture");
    // "2xCD" is two of a CD format entry; a bare name is one.
    let (qty, name) = format
        .split_once('x')
        .filter(|(qty, _)| qty.parse::<u32>().is_ok())
        .unwrap_or(("1", format));
    release.formats = vec![bae_catalogs::discogs::DiscogsFormat {
        name: name.to_string(),
        qty: qty.to_string(),
        descriptions: Vec::new(),
        text: None,
    }];
    for (track, position) in release.tracklist.iter_mut().zip(positions) {
        track.position = position.to_string();
    }
    release
}

/// A 3-track CUE album large enough that the streaming reader's fetch windows
/// ([`MULTI_WINDOW_FETCH`] each) cover only slices of it — playing one track
/// buffers a file's head (container probe) and a window at that track's byte
/// offset, leaving the rest unfetched.
///
/// The boundaries are deliberately mixed: track 2 has a 2-second pregap
/// (INDEX 00 at 0:58), so a manual Next into it takes the pregap-skip rebuild
/// path; track 3 has none, so a manual Next into it promotes the preloaded
/// stream. Raw in-track timelines by construction: track 1 spans 0:00–0:58
/// (ends at track 2's INDEX 00), track 2 spans 0:58–2:00 (62 s including its
/// pregap), track 3 spans 2:00–3:00.
pub(super) fn generate_multi_window_cue_flac_files(
    folder: &bae_util::test_files::TestFolder,
    dir: &std::path::Path,
    shape: AlbumShape,
) {
    let files = match shape {
        AlbumShape::OneFile => &MULTI_WINDOW_ONE_FILE,
        AlbumShape::FilePerTrack => &MULTI_WINDOW_PER_TRACK,
    };
    write_album_files(folder, dir, files);
}

static MULTI_WINDOW_ONE_FILE: LazyLock<AlbumFiles> =
    LazyLock::new(|| multi_window_album(AlbumShape::OneFile));
static MULTI_WINDOW_PER_TRACK: LazyLock<AlbumFiles> =
    LazyLock::new(|| multi_window_album(AlbumShape::FilePerTrack));

fn multi_window_album(shape: AlbumShape) -> AlbumFiles {
    let tracks = [
        CueTrack { pregap_at: None, starts_at: 0 },
        CueTrack { pregap_at: Some(58 * 75), starts_at: 60 * 75 },
        CueTrack { pregap_at: None, starts_at: 120 * 75 },
    ];
    let files = cue_album_files(shape, &tracks, &multi_window_samples(), MULTI_WINDOW_RATE, 1);
    let bytes: usize = files.iter().map(|(_, bytes)| bytes.len()).sum();
    assert!(
        bytes as u64 > 8 * MULTI_WINDOW_FETCH,
        "the album must span several fetch windows, got {bytes} bytes"
    );
    files
}

pub(super) fn create_multi_window_cue_album() -> DiscogsRelease {
    DiscogsRelease {
        artists: vec![bae_catalogs::test_releases::discogs_artist("test-artist-1", "Test Artist")],
        master_id: Some("multi-window-cue-master".to_string()),
        ..bae_catalogs::test_releases::discogs_test_release(
            "multi-window-cue-release",
            "Multi Window Album",
            &[
                ("Multi Window One", "1:00"),
                ("Multi Window Two", "1:00"),
                ("Multi Window Three", "1:00"),
            ],
        )
    }
}

/// An imported multi-window CUE album with a playback service over it whose
/// audio plays only as the test lets it, for tests that drive switches,
/// advances, and boundaries against a sparsely buffered file.
pub(super) struct MultiWindowPlayback {
    pub(super) playback_handle: bae_playback::PlaybackHandle,
    pub(super) progress_rx: bae_playback::PlaybackProgressFeed,
    pub(super) track_ids: Vec<String>,
    pub(super) library: TestLibrary,
    pub(super) _capture_stream_rx: bae_playback::test_capture::CaptureStreamRx,
    /// The capture device's audio time, which only the test moves.
    pub(super) audio_clock: AudioClock,
    pub(super) _temp_dir: TestFolder,
    pub(super) _album_dir: TestFolder,
}

impl MultiWindowPlayback {
    /// Import this test's release, in one file, into its own store.
    pub(super) async fn new(name: &str) -> Self {
        Self::of(name, AlbumShape::OneFile).await
    }

    /// Import this test's release, laid out as `shape`, into its own store.
    pub(super) async fn of(name: &str, shape: AlbumShape) -> Self {
        let (library, imported) = imported_release_setup(
            create_multi_window_cue_album(),
            name,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            |dir| generate_multi_window_cue_flac_files(dir, dir.path(), shape),
        )
        .await
        .expect("import the multi-window fixture");
        let temp_dir = imported.temp_dir;
        let album_dir = imported.album_dir;
        let track_ids = imported.track_ids;
        let (playback_handle, capture_stream_rx, audio_clock) =
            start_multi_window_service(&library, true).await;
        let progress_rx = playback_handle.subscribe_progress();
        Self {
            playback_handle,
            progress_rx,
            track_ids,
            library,
            _capture_stream_rx: capture_stream_rx,
            audio_clock,
            _temp_dir: temp_dir,
            _album_dir: album_dir,
        }
    }

    /// Play `track_id` and wait for its Playing state.
    pub(super) async fn play_and_wait(&mut self, track_id: &str) {
        play_and_wait_on(&self.library, &self.playback_handle, &mut self.progress_rx, track_id)
            .await;
    }
}

impl PlaybackFixture for MultiWindowPlayback {
    async fn close(self) {
        self.playback_handle.shutdown().await;
        self.library.manager().close().await.expect("close the test library");
    }
}

/// How much the multi-window tests' playback fetches at a time, where the app
/// fetches 4 MiB: the FLAC below is several windows long at this size, and
/// stays a few hundred KiB.
pub(super) const MULTI_WINDOW_FETCH: u64 = 256 * 1024;

/// A playback service over `library` that fetches [`MULTI_WINDOW_FETCH`] bytes at
/// a time, with a capture device whose audio plays only as the test lets it and
/// the platform's "Restore on launch" preference as `restore_playback`.
pub(super) async fn start_multi_window_service(
    library: &TestLibrary,
    restore_playback: bool,
) -> (bae_playback::PlaybackHandle, bae_playback::test_capture::CaptureStreamRx, AudioClock) {
    start_capture_service_fetching(library, restore_playback, Some(MULTI_WINDOW_FETCH)).await
}

const MULTI_WINDOW_RATE: u32 = 8_000;

/// Three minutes of mono white noise at 8 kHz, which as FLAC is about 2.9 MB:
/// larger than eleven [`MULTI_WINDOW_FETCH`] windows. White noise compresses
/// poorly, so the audio stays near raw PCM size, and a low sample rate keeps
/// that size small while each track still lasts a minute.
fn multi_window_samples() -> Vec<i32> {
    let seconds = |at: u32| (MULTI_WINDOW_RATE * at) as usize;
    let mut samples = noise(seconds(180), 0x0bae);
    // The pregap region (0:58-1:00, track 2's INDEX 00 gap) is silence, like a
    // real rip's pregap. Silence compresses to a few KB, so the pregap becomes
    // a tiny segment whose decode must read past its own end byte (raw-FLAC
    // frame parsing needs lookahead) -- the fill has to serve a reader at its
    // read-ahead ceiling or the preload decoder deadlocks.
    samples[seconds(58)..seconds(60)].fill(0);
    samples
}

/// An imported test library with no playback service running, so a test can
/// write a `playback_state` row and then start its own service to exercise
/// restore without racing a fixture's service for the row.
pub(super) struct RestoreTestLibrary {
    /// The library, which a test's own playback and import services run
    /// over.
    pub(super) library: TestLibrary,
    /// The catalog fakes the library asks, which a test that imports again
    /// seeds.
    pub(super) fakes: bae_catalogs::fake_catalogs::FakeCatalogs,
    pub(super) track_ids: Vec<String>,
    pub(super) _temp_dir: TestFolder,
}

pub(super) async fn restore_test_library() -> RestoreTestLibrary {
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let (library, temp_dir) = bae_app_base::test_libraries::setup_test_library_with(
        fakes.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let album_dir = temp_dir.create_folder("album");
    let _ = generate_test_flac_files(&temp_dir, &album_dir);
    let release_id_key = fakes.seed_discogs_test_release(create_test_album());
    library.import_folder(album_dir, release_id_key).await;
    let releases = library
        .records()
        .get_releases_for_album(
            &bae_views::LibraryViews::new(library.store().clone()).get_albums(&[]).await.unwrap()
                [0]
            .id,
        )
        .await
        .unwrap();
    let tracks = library.records().get_tracks_for_release(&releases[0].id).await.unwrap();
    let track_ids: Vec<String> = tracks.iter().map(|t| t.id.clone()).collect();
    assert!(!track_ids.is_empty(), "the test album imported some tracks");
    RestoreTestLibrary { library, fakes, track_ids, _temp_dir: temp_dir }
}

/// A library with no imports, for the empty-library no-op paths, beside the
/// temp dir that keeps its files.
pub(super) async fn empty_test_library() -> (TestLibrary, TestFolder) {
    bae_util::test_logs::install();
    let temp_dir = bae_util::test_files::TestFolder::new();
    let library = open_test_library(temp_dir.path()).await;
    (library, temp_dir)
}

/// Import a second, distinct-content release (the CUE/FLAC album) into `lib`'s
/// library so a test can have a current track in one release and a
/// preloaded/queued track in another — needed to delete one without the other.
/// Returns the new release's id and track ids; the source `TestFolder` is returned
/// so the caller keeps it alive.
pub(super) async fn import_second_release(
    lib: &RestoreTestLibrary,
) -> (String, Vec<String>, TestFolder) {
    let source = bae_util::test_files::TestFolder::new();
    generate_cue_flac_files(&source, source.path());
    let release_key = lib.fakes.seed_discogs_test_release(create_cue_flac_test_album());
    let import_handle = lib.library.start_discogs_import().await;
    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    import_handle
        .send_command(ImportCommand {
            candidate_key: bae_import::CandidateKey::from(b"second".to_vec()),
            ..bae_import::test_imports::folder_import(
                &import_id,
                source.path().to_path_buf(),
                bae_import::test_imports::discogs_release(release_key),
            )
        })
        .await
        .unwrap();
    let mut progress_rx = import_handle.subscribe_import(import_id);
    let (release_id, _album_id) = wait_for_import_complete(&mut progress_rx).await;
    let tracks = lib
        .library
        .records()
        .get_tracks_for_release(&release_id)
        .await
        .unwrap()
        .iter()
        .map(|t| t.id.clone())
        .collect();
    (release_id, tracks, source)
}
