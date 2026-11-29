//! The library fixture a debug build seeds: its albums, credits and covers, its
//! import candidates in their states, and the album it plays.

use super::*;
use crate::manager::tests::*;
use bae_util::test_files::TestFolder;

/// One album of a library fixture, credited to `artists`, with no cover.
fn fixture_album(title: &str, artists: &[&str], tracks: &[&str]) -> crate::FixtureAlbum {
    crate::FixtureAlbum {
        title: title.to_string(),
        artists: artists.iter().map(|artist| artist.to_string()).collect(),
        tracks: tracks.iter().map(|track| track.to_string()).collect(),
        cover: None,
    }
}

/// The library fixture holding `albums` and nothing else.
fn fixture_of_albums(albums: Vec<crate::FixtureAlbum>) -> crate::LibraryFixture {
    crate::LibraryFixture { albums, watched_folders: Vec::new(), playing: None, other_device: None }
}

/// A fixture's albums land as the grid lists them: added in the fixture's
/// order, so newest first is that order reversed, each with its artist and
/// its tracks in order.
#[tokio::test]
async fn fixture_albums_land_in_the_order_they_were_added() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = fixture_of_albums(vec![
        fixture_album("First", &["Artist A"], &["One"]),
        fixture_album("Second", &["Artist A"], &["One"]),
        fixture_album("Third", &["Artist B"], &["Opening", "Closing"]),
    ]);

    manager.write_fixture(&fixture).await.unwrap();

    let newest_first = views(manager)
        .get_albums(&[bae_views::AlbumSortCriterion {
            field: bae_views::AlbumSortField::DateAdded,
            direction: bae_store::SortDirection::Descending,
        }])
        .await
        .unwrap();
    let titles: Vec<&str> = newest_first.iter().map(|album| album.title.as_str()).collect();
    assert_eq!(titles, ["Third", "Second", "First"]);
    let second_artists = manager.get_artists_for_album(&newest_first[1].id).await.unwrap();
    let first_artists = manager.get_artists_for_album(&newest_first[2].id).await.unwrap();
    assert_eq!(second_artists[0].artist.id, first_artists[0].artist.id);

    let third = &newest_first[0];
    let artists = manager.get_artists_for_album(&third.id).await.unwrap();
    assert_eq!(artists.len(), 1);
    assert_eq!(artists[0].artist.name, "Artist B");
    let release_id = manager.records.get_releases_for_album(&third.id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    let track_titles: Vec<&str> = tracks.iter().map(|track| track.title.as_str()).collect();
    assert_eq!(track_titles, ["Opening", "Closing"]);
}

/// An album credited to two artists is credited to both in order, and the
/// grid grouped by artist lists it under each.
#[tokio::test]
async fn a_fixture_album_credited_to_two_artists_is_listed_under_each() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = fixture_of_albums(vec![
        fixture_album("Shared Album", &["Artist A", "Artist B"], &["One"]),
        fixture_album("Own Album", &["Artist B"], &["One"]),
    ]);

    manager.write_fixture(&fixture).await.unwrap();

    let albums = views(manager).get_albums(&[]).await.unwrap();
    let shared = albums
        .iter()
        .find(|album| album.title == "Shared Album")
        .expect("the shared album is in the library");
    let credited: Vec<String> = manager
        .get_artists_for_album(&shared.id)
        .await
        .unwrap()
        .into_iter()
        .map(|artist| artist.artist.name)
        .collect();
    assert_eq!(credited, ["Artist A", "Artist B"]);

    let mut browse =
        views(manager).subscribe_album_window(&[], true, bae_store::ListWindow::top(10));
    let grouped = browse.next_inline().await.expect("the query stays open").result.unwrap();
    let rows = &grouped.rows;
    let found = views(manager)
        .subscribe_album_sections(&[])
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    let sections: Vec<(String, Vec<String>)> = found
        .iter()
        .map(|section| {
            let start = section.first_position as usize;
            let end = start + section.album_count as usize;
            (
                section.title.clone(),
                rows[start..end].iter().map(|(row, _key)| row.album.title.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(
        sections,
        [
            ("Artist A".to_string(), vec!["Shared Album".to_string()]),
            ("Artist B".to_string(), vec!["Own Album".to_string(), "Shared Album".to_string()]),
        ]
    );
}

/// An album's cover is stored as its release's cover: the image resized as
/// every stored cover is.
#[tokio::test]
async fn a_fixture_albums_cover_is_its_releases_cover() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let cover = temp_dir.write("cover.png", {
        let mut png = std::io::Cursor::new(Vec::new());
        ::image::RgbImage::from_pixel(4, 4, ::image::Rgb([200, 40, 40]))
            .write_to(&mut png, ::image::ImageFormat::Png)
            .unwrap();
        png.into_inner()
    });
    let mut album = fixture_album("Covered Album", &["Artist A"], &["One"]);
    album.cover = Some(cover.clone());

    manager.write_fixture(&fixture_of_albums(vec![album])).await.unwrap();

    let albums = views(manager).get_albums(&[]).await.unwrap();
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let stored = manager
        .read_cover_image_bytes(&release_id)
        .await
        .unwrap()
        .expect("the release has a cover");
    assert_eq!(stored, bae_util::stored_image::stored_jpeg(&temp_dir.read(&cover)).unwrap());
}

/// An album that credits no artist is no album a library holds, and the
/// fixture naming it writes nothing.
#[tokio::test]
async fn a_fixture_album_crediting_no_artist_writes_nothing() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = fixture_of_albums(vec![
        fixture_album("Credited Album", &["Artist A"], &["One"]),
        fixture_album("Uncredited Album", &[], &["One"]),
    ]);

    let error = manager.write_fixture(&fixture).await.unwrap_err();

    assert!(matches!(
        error,
        crate::LibraryFixtureError::NoArtist { ref album } if album == "Uncredited Album"
    ));
    assert!(views(manager).get_albums(&[]).await.unwrap().is_empty());
}

/// A fixture candidate in `state`, its folder named `folder`, of two tracks.
fn fixture_candidate(folder: &str, state: crate::FixtureCandidateState) -> crate::FixtureCandidate {
    crate::FixtureCandidate {
        folder: folder.to_string(),
        tracks: vec!["01 Track.flac".to_string(), "02 Track.flac".to_string()],
        state,
    }
}

/// Found's rows the import list reads, by display path, newest first.
async fn found_rows(manager: &LibraryManager) -> bae_import::ImportListRead {
    let tables = bae_import::tables::ImportTables::new(manager.store.clone());
    let list = bae_import::ImportListRequest::of(bae_import::ImportListView::default());
    tables.read_import_list_for_test(list, Vec::new()).await.unwrap()
}

/// Each candidate of a watched folder lands on Found in the state the
/// fixture gives it, read back from the stored rows the list reads, and the
/// folder reads as read through.
#[tokio::test]
async fn fixture_candidates_land_on_found_in_their_states() {
    use crate::FixtureCandidateState as State;
    use bae_import::PendingStanding;
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let tables = bae_import::tables::ImportTables::new(manager.store.clone());
    let root = temp_dir.path().join("watched").to_path_buf();
    let states = [
        ("Not Looked Up", State::NotLookedUp),
        ("Needs You", State::NeedsYou),
        ("Identified", State::Identified),
        ("Unmatched", State::Unmatched),
        ("Lookup Error", State::LookupError),
        ("Error", State::Error),
        ("Import Error", State::ImportError),
    ];
    let fixture = crate::LibraryFixture {
        albums: Vec::new(),
        watched_folders: vec![crate::FixtureWatchedFolder {
            path: root.display().to_string(),
            candidates: states
                .iter()
                .map(|(folder, state)| fixture_candidate(folder, *state))
                .collect(),
        }],
        playing: None,
        other_device: None,
    };

    manager.write_fixture(&fixture).await.unwrap();

    let projection = found_rows(manager).await;
    let standings: std::collections::BTreeMap<String, Option<PendingStanding>> = projection
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            bae_import::ImportListItem::Candidate { row, live, .. } => {
                Some((row.folder_name.clone(), live.standing.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        standings,
        std::collections::BTreeMap::from([
            ("Not Looked Up".to_string(), Some(PendingStanding::NotLookedUp)),
            (
                "Needs You".to_string(),
                Some(PendingStanding::NeedsYou { reason: bae_import::NeedsYouReason::NotFound })
            ),
            ("Identified".to_string(), Some(PendingStanding::Identified)),
            ("Unmatched".to_string(), Some(PendingStanding::Unmatched)),
            ("Lookup Error".to_string(), Some(PendingStanding::LookupError)),
            (
                "Error".to_string(),
                Some(PendingStanding::Error {
                    failure: bae_catalogs::InternalFailure {
                        detail: crate::FIXTURE_LOOKUP_FAILURE.to_string(),
                    }
                })
            ),
            ("Import Error".to_string(), Some(PendingStanding::ImportError)),
        ])
    );
    assert_eq!(tables.load_tab_counts().await.unwrap().pending, states.len() as u32);
    assert!(projection.summary.has_watched_folders);
    let scans = tables.load_stored_folder_scans().await.unwrap();
    assert_eq!(
        scans
            .iter()
            .map(|scan| {
                let outcome = scan.last_scan.as_ref().map(|scan| scan.outcome.clone());
                (scan.watched_folder_path.clone(), outcome)
            })
            .collect::<Vec<_>>(),
        [(root, Some(bae_import::StoredScanOutcome::Complete))],
        "the fixture's folder stores a finished read"
    );
}

/// An identified candidate leads with the release it is linked to, and a
/// candidate whose import failed says why.
#[tokio::test]
async fn fixture_candidates_carry_what_their_states_name() {
    use crate::FixtureCandidateState as State;
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = crate::LibraryFixture {
        albums: Vec::new(),
        watched_folders: vec![crate::FixtureWatchedFolder {
            path: temp_dir.path().join("watched").to_string_lossy().into_owned(),
            candidates: vec![
                fixture_candidate("Identified Folder", State::Identified),
                fixture_candidate("Failed Folder", State::ImportError),
            ],
        }],
        playing: None,
        other_device: None,
    };

    manager.write_fixture(&fixture).await.unwrap();

    let rows: Vec<bae_import::TriageRow> = found_rows(manager)
        .await
        .windows
        .into_iter()
        .flat_map(|window| window.rows.into_iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            bae_import::ImportListItem::Candidate { row, .. } => Some(row),
            _ => None,
        })
        .collect();
    let row = |path: &str| {
        rows.iter()
            .find(|row| row.folder_name == path)
            .unwrap_or_else(|| panic!("{path} is listed"))
    };
    assert!(
        matches!(
            row("Identified Folder").reading,
            bae_import::triage::TriageReading::Identified { .. }
        ),
        "the row reads as linked to its release"
    );
    assert!(
        matches!(
            row("Identified Folder").reading.album(),
            Some(
                bae_import::AlbumLine::TitleAlone { title }
                    | bae_import::AlbumLine::TitleAndArtists { title, .. }
            ) if title == "Identified Folder"
        ),
        "the row shows the draft read from the release"
    );
    assert_eq!(
        row("Failed Folder").import_status,
        Some(bae_import::TriageImportStatus::Error {
            failure: bae_import::ImportFailureReason {
                detail: crate::FIXTURE_IMPORT_FAILURE.to_string()
            }
        })
    );
}

/// `seconds` of silent stereo 16-bit CD audio as a WAV file's bytes.
fn silent_wav(seconds: u32) -> Vec<u8> {
    let samples: u32 = 44_100 * seconds;
    let data_size = samples * 4;
    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&44_100u32.to_le_bytes());
    wav.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.resize(44 + data_size as usize, 0);
    wav
}

/// A disc image in `folder`: ten seconds of silent CD audio as a WAV file, and
/// a sheet carving it into two tracks, the second after an INDEX 00 two
/// seconds before its INDEX 01. Returns the sheet's path.
fn fixture_disc_image(folder: &TestFolder) -> std::path::PathBuf {
    folder.write("disc.wav", silent_wav(10));
    folder.write(
        "disc.cue",
        "PERFORMER \"Artist Name\"\n\
         TITLE \"Album Title\"\n\
         FILE \"disc.wav\" WAVE\n\
         \x20 TRACK 01 AUDIO\n\
         \x20   TITLE \"Opening Track\"\n\
         \x20   INDEX 01 00:00:00\n\
         \x20 TRACK 02 AUDIO\n\
         \x20   TITLE \"Pregap Track\"\n\
         \x20   INDEX 00 00:03:00\n\
         \x20   INDEX 01 00:05:00\n",
    )
}

/// The fixture of nothing but `playing`.
fn fixture_playing(playing: crate::FixturePlaying) -> crate::LibraryFixture {
    crate::LibraryFixture {
        albums: Vec::new(),
        watched_folders: Vec::new(),
        playing: Some(playing),
        other_device: None,
    }
}

/// The playing album is laid out over its disc image as an import lays out a
/// CUE image's tracks: each track a window of the image, the second starting
/// with its pregap, which the library reads from the user's own file.
#[tokio::test]
async fn a_fixtures_playing_album_lays_its_tracks_over_the_disc_image() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let sheet = fixture_disc_image(&temp_dir);

    manager
        .write_fixture(&fixture_playing(crate::FixturePlaying {
            title: "Album Title".to_string(),
            artists: vec!["Artist Name".to_string()],
            audio: crate::FixturePlayingAudio::CueSheet(sheet),
            track: 2,
            position_ms: 0,
        }))
        .await
        .unwrap();

    let albums = views(manager).get_albums(&[]).await.unwrap();
    assert_eq!(
        albums.iter().map(|album| album.title.as_str()).collect::<Vec<_>>(),
        ["Album Title"]
    );
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(
        tracks.iter().map(|track| (track.title.as_str(), track.duration_ms)).collect::<Vec<_>>(),
        [("Opening Track", 3_000), ("Pregap Track", 5_000)]
    );
    let pregap =
        bae_records::ResolvedTrackAudio::resolve(&manager.records, &tracks[1].id).await.unwrap();
    assert_eq!(pregap.pregap(), std::time::Duration::from_secs(2));
    assert_eq!(
        pregap
            .segments
            .iter()
            .map(|segment| (
                segment.role.clone(),
                segment.span.start_sample,
                segment.span.end_sample
            ))
            .collect::<Vec<_>>(),
        [
            (bae_records::DbAudioSegmentRole::AudioPregap, 132_300, Some(220_500)),
            (bae_records::DbAudioSegmentRole::Main, 220_500, None),
        ]
    );
    let files = manager.get_files_for_release(&release_id).await.unwrap();
    let image = manager
        .file_local_path(&files[0].id)
        .await
        .unwrap()
        .expect("the image is the user's own file");
    assert_eq!(image, temp_dir.path().join("disc.wav"));
}

/// Playback starts on the fixture's resume row: paused on the track it
/// names, at the start of that track's pregap.
#[tokio::test(flavor = "multi_thread")]
async fn playback_resumes_the_fixtures_playing_album_in_the_pregap() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let sheet = fixture_disc_image(&temp_dir);
    manager
        .write_fixture(&fixture_playing(crate::FixturePlaying {
            title: "Album Title".to_string(),
            artists: vec!["Artist Name".to_string()],
            audio: crate::FixturePlayingAudio::CueSheet(sheet),
            track: 2,
            position_ms: 0,
        }))
        .await
        .unwrap();
    let album_id = views(manager).get_albums(&[]).await.unwrap()[0].id.clone();
    let release_id = manager.records.get_releases_for_album(&album_id).await.unwrap()[0].id.clone();
    let pregap_track =
        manager.records.get_tracks_for_release(&release_id).await.unwrap()[1].id.clone();

    let (device, _capture, _audio_clock) = bae_playback::test_capture::manual_capture_device();
    let playback = test
        .library
        .start_playback_on(device, bae_playback::test_capture::wall_playback_clock(), true)
        .await;
    let values = manager.values_until_closed(manager.subscribe_now_playing());
    let mut positions = playback.subscribe_positions();
    let restored = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let value = values.next().await.expect("the playback values resolve");
            if let bae_playback::PlaybackState::Paused { track, .. } = value.playback.state {
                return track;
            }
        }
    })
    .await
    .expect("playback resumes the fixture's track");
    assert_eq!(restored.track.track_id, pregap_track);
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        positions.wait_for(|positions| {
            positions.library.as_ref().is_some_and(|position| {
                position.track_id == pregap_track && position.position_ms == -2_000
            })
        }),
    )
    .await
    .expect("playback restores the fixture's track at its pregap")
    .unwrap();
    playback.shutdown().await;
}

/// Three tracks of silent CD audio in `folder`, one WAV file each, of 3, 4
/// and 5 seconds, titled in order.
fn fixture_track_files(folder: &TestFolder) -> crate::FixturePlayingAudio {
    let tracks = [("First Track", 3), ("Second Track", 4), ("Third Track", 5)]
        .into_iter()
        .enumerate()
        .map(|(index, (title, seconds))| crate::FixtureTrackFile {
            title: title.to_string(),
            file: folder.write(format!("{:02}.wav", index + 1), silent_wav(seconds)),
        })
        .collect();
    crate::FixturePlayingAudio::TrackFiles(tracks)
}

/// The playing album of track files is laid out as an import lays out a
/// folder of track files: each track plays its own file whole, which the
/// library reads from the user's own file.
#[tokio::test]
async fn a_fixtures_playing_album_plays_each_track_file_whole() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let audio = fixture_track_files(&temp_dir);

    manager
        .write_fixture(&fixture_playing(crate::FixturePlaying {
            title: "Album Title".to_string(),
            artists: vec!["Artist Name".to_string()],
            audio,
            track: 2,
            position_ms: 0,
        }))
        .await
        .unwrap();

    let albums = views(manager).get_albums(&[]).await.unwrap();
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(
        tracks.iter().map(|track| (track.title.as_str(), track.duration_ms)).collect::<Vec<_>>(),
        [("First Track", 3_000), ("Second Track", 4_000), ("Third Track", 5_000)]
    );
    let files = manager.get_files_for_release(&release_id).await.unwrap();
    for (track, name) in tracks.iter().zip(["01.wav", "02.wav", "03.wav"]) {
        let audio =
            bae_records::ResolvedTrackAudio::resolve(&manager.records, &track.id).await.unwrap();
        assert_eq!(audio.pregap(), std::time::Duration::ZERO);
        let segment = audio.whole_file().expect("the track plays its file whole");
        let file = files
            .iter()
            .find(|file| file.id == segment.file_id)
            .expect("the track's file is the release's");
        assert_eq!(file.original_filename, name);
        assert_eq!(
            manager.file_local_path(&file.id).await.unwrap(),
            Some(temp_dir.path().join(name)),
            "the file is the user's own"
        );
    }
}

/// Playback starts on the fixture's resume row of an album of track files:
/// paused on the track it names, where it names.
#[tokio::test(flavor = "multi_thread")]
async fn playback_resumes_the_fixtures_playing_track_file() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let audio = fixture_track_files(&temp_dir);
    manager
        .write_fixture(&fixture_playing(crate::FixturePlaying {
            title: "Album Title".to_string(),
            artists: vec!["Artist Name".to_string()],
            audio,
            track: 2,
            position_ms: 1_000,
        }))
        .await
        .unwrap();
    let album_id = views(manager).get_albums(&[]).await.unwrap()[0].id.clone();
    let release_id = manager.records.get_releases_for_album(&album_id).await.unwrap()[0].id.clone();
    let second_track =
        manager.records.get_tracks_for_release(&release_id).await.unwrap()[1].id.clone();

    let (device, _capture, _audio_clock) = bae_playback::test_capture::manual_capture_device();
    let playback = test
        .library
        .start_playback_on(device, bae_playback::test_capture::wall_playback_clock(), true)
        .await;
    let values = manager.values_until_closed(manager.subscribe_now_playing());
    let mut positions = playback.subscribe_positions();
    let restored = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let value = values.next().await.expect("the playback values resolve");
            if let bae_playback::PlaybackState::Paused { track, .. } = value.playback.state {
                return track;
            }
        }
    })
    .await
    .expect("playback resumes the fixture's track");
    assert_eq!(restored.track.track_id, second_track);
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        positions.wait_for(|positions| {
            positions.library.as_ref().is_some_and(|position| {
                position.track_id == second_track && position.position_ms == 1_000
            })
        }),
    )
    .await
    .expect("playback restores the fixture's track where it was")
    .unwrap();
    playback.shutdown().await;
}

/// A fixture names its playing album's audio by a sheet or by track files,
/// under the key of each.
#[test]
fn a_fixtures_playing_album_reads_its_sheet_or_its_track_files() {
    let read = |audio: &str| {
        let json = format!(
            r#"{{"albums": [], "watched_folders": [], "playing": {{"title": "Album Title",
            "artists": ["Artist Name"], {audio}, "track": 1, "position_ms": 0}}}}"#
        );
        serde_json::from_str::<crate::LibraryFixture>(&json).unwrap().playing.unwrap().audio
    };
    assert!(matches!(
        read(r#""cue_sheet": "/disc.cue""#),
        crate::FixturePlayingAudio::CueSheet(sheet) if sheet == std::path::Path::new("/disc.cue")
    ));
    let crate::FixturePlayingAudio::TrackFiles(tracks) =
        read(r#""track_files": [{"title": "First Track", "file": "/01.wav"}]"#)
    else {
        panic!("a fixture of track files reads as track files");
    };
    assert_eq!(tracks[0].title, "First Track");
    assert_eq!(tracks[0].file, std::path::Path::new("/01.wav"));
}

/// A fixture's other device holds its albums' files alone: this device lists
/// each of its albums, and reads them as on that device, by its name.
#[test]
fn a_fixtures_other_device_holds_its_albums_files_on_that_device() {
    bae_store::test_devices::on_device_runtime(async || {
        let directory = TestFolder::new();
        let sources = crate::test_libraries::TestSources::system();
        let app_dir = bae_app_dir::AppDir::under_home(directory.path()).unwrap();
        let installation = sources.installation(app_dir.coven_app_dir());
        let staging =
            crate::OtherDeviceStaging::new(&installation, sources.clock().clone()).unwrap();
        let handle = bae_store::test_devices::create_test_store(
            staging.library_builder(sources.builder(&installation)),
            crate::SCHEMA,
            "Test Library",
            "Test Device",
        )
        .await
        .unwrap();
        let library = crate::test_libraries::test_library_from_handle(
            handle,
            directory.path(),
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
            bae_util::http::Http::for_test(),
            &sources,
        )
        .await;
        let manager = library.manager();
        manager.start().unwrap();
        let originals = TestFolder::new();
        let fixture = crate::LibraryFixture {
            albums: vec![fixture_album("Here Album", &["Artist Name"], &["Here Track"])],
            watched_folders: Vec::new(),
            playing: None,
            other_device: Some(crate::FixtureOtherDevice {
                name: "Other Device".to_string(),
                albums: vec![crate::FixtureOtherDeviceAlbum {
                    title: "Elsewhere Album".to_string(),
                    artists: vec!["Artist Name".to_string()],
                    tracks: vec![crate::FixtureTrackFile {
                        title: "Elsewhere Track".to_string(),
                        file: originals.write("01.wav", silent_wav(3)),
                    }],
                }],
            }),
        };

        manager.write_fixture_staging(&fixture, &staging).await.unwrap();

        let newest_first = views(manager)
            .get_albums(&[bae_views::AlbumSortCriterion {
                field: bae_views::AlbumSortField::DateAdded,
                direction: bae_store::SortDirection::Descending,
            }])
            .await
            .unwrap();
        let titles: Vec<&str> = newest_first.iter().map(|album| album.title.as_str()).collect();
        assert_eq!(titles, ["Elsewhere Album", "Here Album"]);
        let release_id = manager.records.get_releases_for_album(&newest_first[0].id).await.unwrap()
            [0]
        .id
        .clone();
        assert_eq!(
            views(manager).find_release_detail(&release_id).await.unwrap().unwrap().playability,
            bae_views::album_detail::ReleasePlayability::OnOtherDevice(
                bae_records::OtherDevice::Active { name: "Other Device".to_string() }
            )
        );
        manager.close().await.unwrap();
    });
}

/// A fixture that names another device is refused by an open that stages
/// none, before it writes the other device's albums.
#[tokio::test]
async fn a_fixtures_other_device_needs_an_open_that_stages_one() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = crate::LibraryFixture {
        albums: Vec::new(),
        watched_folders: Vec::new(),
        playing: None,
        other_device: Some(crate::FixtureOtherDevice {
            name: "Other Device".to_string(),
            albums: Vec::new(),
        }),
    };

    assert!(matches!(
        manager.write_fixture(&fixture).await,
        Err(LibraryFixtureError::NoStaging { device }) if device == "Other Device"
    ));
}
