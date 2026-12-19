//! The library fixture a debug build seeds: its albums, credits and covers, its
//! import candidates in their states, and the album it plays.

use super::*;
use crate::manager::tests::*;
use bae_util::test_files::TestFolder;
use bae_views::test_fixtures::listed_albums;

/// One album of a library fixture, credited to `people`, with no cover.
fn fixture_album(title: &str, artists: &[&str], tracks: &[&str]) -> crate::FixtureAlbum {
    crate::FixtureAlbum {
        title: title.to_string(),
        artists: artists.iter().map(|artist| artist.to_string()).collect(),
        tracks: crate::FixtureTracks::OneDisc(
            tracks.iter().map(|track| track.to_string()).collect(),
        ),
        cover: None,
    }
}

/// The library fixture holding `albums` and nothing else.
fn fixture_of_albums(albums: Vec<crate::FixtureAlbum>) -> crate::LibraryFixture {
    crate::LibraryFixture {
        albums,
        releases: Vec::new(),
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        storage: false,
        track_seconds: 1,
    }
}

/// The entry of a fixture playlist naming the track `track` of the album
/// `album`.
fn playlist_track(album: &str, track: &str) -> crate::FixtureTrackName {
    crate::FixtureTrackName { album: album.to_string(), track: track.to_string() }
}

/// A fixture's playlist lands as the person's own, holding the tracks it
/// names in the fixture's order.
#[tokio::test]
async fn a_fixture_playlist_holds_its_tracks_in_order() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut fixture =
        fixture_of_albums(vec![fixture_album("Album Title", &["Artist A"], &["One", "Two"])]);
    fixture.playlists = vec![crate::FixturePlaylist {
        name: "Evening".to_string(),
        tracks: vec![playlist_track("Album Title", "Two"), playlist_track("Album Title", "One")],
    }];

    manager.write_fixture(&fixture).await.unwrap();

    let listing = manager.profiles.playlists_for_test().await.unwrap();
    let [playlist] = listing.as_slice() else {
        panic!("the fixture makes one playlist: {listing:?}");
    };
    assert_eq!(playlist.name, "Evening");
    assert_eq!(playlist.member, manager.profiles.own_profile().await.unwrap().unwrap().id);
    let album = &listed_albums(&manager.store).await[0];
    let release_id = manager.records.get_releases_for_album(&album.id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    let entries: Vec<String> = manager
        .profiles
        .playlist_entries(playlist.id)
        .await
        .unwrap()
        .into_iter()
        .map(|entry| entry.track_id)
        .collect();
    assert_eq!(entries, [tracks[1].id.clone(), tracks[0].id.clone()]);
}

/// A fixture's work lands with its composer, performed by the tracks it names.
#[tokio::test]
async fn a_fixture_work_is_composed_and_performed() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut fixture =
        fixture_of_albums(vec![fixture_album("Album Title", &["Artist A"], &["One", "Two"])]);
    fixture.works = vec![crate::FixtureWork {
        title: "Work Title".to_string(),
        composers: vec!["Composer C".to_string()],
        tracks: vec![playlist_track("Album Title", "Two")],
        part_of: None,
    }];

    manager.write_fixture(&fixture).await.unwrap();

    assert_eq!(
        bae_records::test_fixtures::library_rows::named_works(&manager.store).await,
        [("Work Title".to_string(), Some("Composer C".to_string()))],
        "the fixture makes one work"
    );
    assert_eq!(
        bae_views::test_fixtures::listed_composers(&manager.store).await,
        [("Composer C".to_string(), 1)],
        "the fixture credits one composer"
    );
}

/// A fixture's part lands under the work it names, in the order the fixture
/// lists the parts.
#[tokio::test]
async fn a_fixture_work_lists_its_parts_in_order() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut fixture =
        fixture_of_albums(vec![fixture_album("Album Title", &["Artist A"], &["One", "Two"])]);
    let work = |title: &str, track: Option<&str>, part_of: Option<&str>| crate::FixtureWork {
        title: title.to_string(),
        composers: vec!["Composer C".to_string()],
        tracks: track.map(|track| playlist_track("Album Title", track)).into_iter().collect(),
        part_of: part_of.map(str::to_string),
    };
    fixture.works = vec![
        work("Suite", None, None),
        work("Second Movement", Some("One"), Some("Suite")),
        work("First Movement", Some("Two"), Some("Suite")),
    ];

    manager.write_fixture(&fixture).await.unwrap();

    assert_eq!(
        bae_records::test_fixtures::library_rows::named_work_parts(&manager.store).await,
        [
            ("Suite".to_string(), "Second Movement".to_string()),
            ("Suite".to_string(), "First Movement".to_string()),
        ],
    );
}

/// A fixture playlist that names a track the fixture lacks refuses the
/// fixture, naming the track.
#[tokio::test]
async fn a_fixture_playlist_naming_a_missing_track_is_refused() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut fixture =
        fixture_of_albums(vec![fixture_album("Album Title", &["Artist A"], &["One"])]);
    fixture.playlists = vec![crate::FixturePlaylist {
        name: "Evening".to_string(),
        tracks: vec![playlist_track("Album Title", "Missing")],
    }];

    let refused = manager.write_fixture(&fixture).await.unwrap_err();

    assert!(
        matches!(&refused, crate::LibraryFixtureError::Invalid(detail) if detail.contains("Missing")),
        "{refused}"
    );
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

    let newest_first = listed_albums(&manager.store).await;
    let titles: Vec<&str> = newest_first.iter().map(|album| album.title.as_str()).collect();
    assert_eq!(titles, ["Third", "Second", "First"]);
    let second_people = manager.get_people_for_album(&newest_first[1].id).await.unwrap();
    let first_people = manager.get_people_for_album(&newest_first[2].id).await.unwrap();
    assert_eq!(second_people[0].artist.id, first_people[0].artist.id);

    let third = &newest_first[0];
    let artists = manager.get_people_for_album(&third.id).await.unwrap();
    assert_eq!(artists.len(), 1);
    assert_eq!(artists[0].artist.name, "Artist B");
    let release_id = manager.records.get_releases_for_album(&third.id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    let track_titles: Vec<&str> = tracks.iter().map(|track| track.title.as_str()).collect();
    assert_eq!(track_titles, ["Opening", "Closing"]);
}

/// A fixture album stores what an imported album stores for its tracks, so
/// the release editor opens it.
#[cfg(desktop)]
#[tokio::test]
async fn the_release_editor_opens_a_fixture_album() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    manager
        .write_fixture(&fixture_of_albums(vec![fixture_album(
            "Album",
            &["Artist"],
            &["Opening", "Closing"],
        )]))
        .await
        .unwrap();
    let albums = listed_albums(&manager.store).await;
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();

    editor.open_release_edit(&release_id).await.unwrap();

    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    let format =
        manager.records.find_audio_format_by_track_id(&tracks[0].id).await.unwrap().unwrap();
    assert_eq!(
        (
            format.sample_rate.get(),
            format.bits_per_sample.map(|bits| bits.get()),
            format.channels.get()
        ),
        (44_100, Some(16), 2)
    );
}

/// Each silent track plays as many seconds as the fixture states, one when
/// its file states none.
#[tokio::test]
async fn a_fixtures_silent_tracks_play_as_long_as_it_states() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut fixture = fixture_of_albums(vec![fixture_album("Album", &["Artist"], &["Opening"])]);
    fixture.track_seconds = 2;

    manager.write_fixture(&fixture).await.unwrap();

    let albums = listed_albums(&manager.store).await;
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(tracks[0].duration_ms, 2_000);
    let unstated: crate::LibraryFixture =
        serde_json::from_str(r#"{"albums":[],"watched_folders":[],"playlists":[],"works":[]}"#)
            .unwrap();
    assert_eq!(unstated.track_seconds, 1);
}

/// An album credited to two artists is credited to both in order.
#[tokio::test]
async fn a_fixture_album_credited_to_two_artists_is_credited_to_both() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let fixture = fixture_of_albums(vec![
        fixture_album("Shared Album", &["Artist A", "Artist B"], &["One"]),
        fixture_album("Own Album", &["Artist B"], &["One"]),
    ]);

    manager.write_fixture(&fixture).await.unwrap();

    let albums = listed_albums(&manager.store).await;
    let shared = albums
        .iter()
        .find(|album| album.title == "Shared Album")
        .expect("the shared album is in the library");
    let credited: Vec<String> = manager
        .get_people_for_album(&shared.id)
        .await
        .unwrap()
        .into_iter()
        .map(|artist| artist.artist.name)
        .collect();
    assert_eq!(credited, ["Artist A", "Artist B"]);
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

    let albums = listed_albums(&manager.store).await;
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let stored = manager
        .records
        .read_cover_image_bytes(&release_id, &manager.files)
        .await
        .unwrap()
        .expect("the release has a cover");
    assert_eq!(stored, bae_util::stored_image::stored_jpeg(&temp_dir.read(&cover)).unwrap());
}

/// A fixture's release is another release of the album it names, after the
/// album's own, with its tracks and its pictures.
#[tokio::test]
async fn a_fixture_release_is_another_release_of_its_album() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let picture = temp_dir.write("front.jpg", {
        let mut jpeg = std::io::Cursor::new(Vec::new());
        ::image::RgbImage::from_pixel(4, 4, ::image::Rgb([200, 40, 40]))
            .write_to(&mut jpeg, ::image::ImageFormat::Jpeg)
            .unwrap();
        jpeg.into_inner()
    });
    let mut fixture =
        fixture_of_albums(vec![fixture_album("Album Title", &["Artist A"], &["One"])]);
    fixture.releases = vec![crate::FixtureRelease {
        album: "Album Title".to_string(),
        tracks: crate::FixtureTracks::OneDisc(vec!["Two".to_string()]),
        pictures: vec![picture],
    }];

    manager.write_fixture(&fixture).await.unwrap();

    let albums = listed_albums(&manager.store).await;
    assert_eq!(albums.len(), 1);
    let releases = manager.records.get_releases_for_album(&albums[0].id).await.unwrap();
    let mut titles = Vec::new();
    for release in &releases {
        let tracks = manager.records.get_tracks_for_release(&release.id).await.unwrap();
        titles.push(tracks.into_iter().map(|track| track.title).collect::<Vec<_>>());
    }
    assert_eq!(titles, [["One"], ["Two"]]);
    let files = manager.records.get_files_for_release(&releases[1].id).await.unwrap();
    let front = files
        .iter()
        .find(|file| file.original_filename == "front.jpg")
        .expect("the release has its picture");
    assert!(manager.records.release_preview_file(&front.id).await.unwrap().is_some());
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
        crate::LibraryFixtureError::NoPerson { ref album } if album == "Uncredited Album"
    ));
    assert!(listed_albums(&manager.store).await.is_empty());
}

/// An album given by discs lands with a medium for each disc, in order, and
/// each disc's tracks on its medium, numbered from 1, in playing order disc
/// by disc.
#[tokio::test]
async fn a_fixture_album_of_discs_lands_a_medium_for_each_disc() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut album = fixture_album("Album Title", &["Artist A"], &[]);
    album.tracks = crate::FixtureTracks::Discs(vec![
        vec!["One".to_string(), "Two".to_string()],
        vec!["Three".to_string()],
    ]);

    manager.write_fixture(&fixture_of_albums(vec![album])).await.unwrap();

    let album_id = listed_albums(&manager.store).await[0].id.clone();
    let release_id = manager.records.get_releases_for_album(&album_id).await.unwrap()[0].id.clone();
    let mediums = manager.records.get_release_mediums(&release_id).await.unwrap();
    let positions: Vec<u16> = mediums.iter().map(|medium| medium.position.get()).collect();
    assert_eq!(positions, [1, 2]);
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    let placed: Vec<(&str, u16, u32)> = tracks
        .iter()
        .map(|track| {
            let medium = mediums
                .iter()
                .find(|medium| medium.id == track.medium_id)
                .expect("the track's medium is its release's");
            (track.title.as_str(), medium.position.get(), track.track_number.get())
        })
        .collect();
    assert_eq!(placed, [("One", 1, 1), ("Two", 1, 2), ("Three", 2, 1)]);
}

/// Write a fixture of one album titled "Album Title" of `discs`, and check
/// that the write refuses it, naming the album, and writes none of it.
async fn assert_fixture_of_discs_refused(discs: Vec<Vec<String>>) {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let mut album = fixture_album("Album Title", &["Artist A"], &[]);
    album.tracks = crate::FixtureTracks::Discs(discs);

    let refused = manager.write_fixture(&fixture_of_albums(vec![album])).await.unwrap_err();

    assert!(
        matches!(&refused, crate::LibraryFixtureError::Invalid(detail) if detail.contains("Album Title")),
        "{refused}"
    );
    assert!(listed_albums(&manager.store).await.is_empty());
}

/// An album that lists no disc refuses the fixture.
#[tokio::test]
async fn a_fixture_album_of_no_disc_writes_nothing() {
    assert_fixture_of_discs_refused(Vec::new()).await;
}

/// An album that lists a disc of no track refuses the fixture.
#[tokio::test]
async fn a_fixture_album_of_an_empty_disc_writes_nothing() {
    assert_fixture_of_discs_refused(vec![vec!["One".to_string()], Vec::new()]).await;
}

/// A fixture album gives its tracks as one disc's under `tracks`, or disc by
/// disc under `discs`.
#[test]
fn a_fixture_album_reads_its_tracks_or_its_discs() {
    let read = |tracks: &str| {
        let json = format!(
            r#"{{"albums": [{{"title": "Album Title", "artists": ["Artist Name"], {tracks},
            "cover": null}}], "watched_folders": [], "playing": null, "playlists": [], "works": []}}"#
        );
        serde_json::from_str::<crate::LibraryFixture>(&json).unwrap().albums.remove(0).tracks
    };
    assert!(matches!(
        read(r#""tracks": ["One", "Two"]"#),
        crate::FixtureTracks::OneDisc(tracks) if tracks == ["One", "Two"]
    ));
    assert!(matches!(
        read(r#""discs": [["One"], ["Two"]]"#),
        crate::FixtureTracks::Discs(discs) if discs == [vec!["One"], vec!["Two"]]
    ));
}

/// A relative path in a fixture file names a file in that file's folder,
/// and an absolute one stays as it is.
#[test]
fn a_fixture_reads_its_relative_paths_in_its_own_folder() {
    let folder = TestFolder::new();
    let elsewhere = folder.join("elsewhere/front.jpg");
    let json = format!(
        r#"{{"albums": [{{"title": "Album Title", "artists": ["Artist Name"], "tracks": [],
        "cover": "front.jpg"}}, {{"title": "Other Title", "artists": ["Artist Name"],
        "tracks": [], "cover": "{}"}}], "watched_folders": [], "playlists": [], "works": [],
        "playing": {{"title": "Playing Title", "artists": ["Artist Name"], "track": 1,
        "position_ms": 0, "track_files": [{{"title": "One", "file": "audio/01.wav"}}]}}}}"#,
        elsewhere.display()
    );
    let path = folder.write("fixture/library.json", json);

    let fixture = crate::LibraryFixture::read(&path).unwrap();

    let covers: Vec<_> = fixture.albums.iter().map(|album| album.cover.clone().unwrap()).collect();
    assert_eq!(covers, [folder.join("fixture/front.jpg"), elsewhere]);
    let Some(crate::FixturePlayingAudio::TrackFiles(tracks)) =
        fixture.playing.map(|playing| playing.audio)
    else {
        panic!("the fixture plays track files");
    };
    assert_eq!(tracks[0].file, folder.join("fixture/audio/01.wav"));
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
    let tables = bae_import::import_list::ImportList::new(manager.store.clone());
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
        releases: Vec::new(),
        watched_folders: vec![crate::FixtureWatchedFolder {
            path: root.display().to_string(),
            candidates: states
                .iter()
                .map(|(folder, state)| fixture_candidate(folder, *state))
                .collect(),
        }],
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        storage: false,
        track_seconds: 1,
    };

    manager.write_fixture(&fixture).await.unwrap();

    let projection = found_rows(manager).await;
    let standings: std::collections::BTreeMap<String, Option<PendingStanding>> = projection
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            bae_import::ImportListItem::Candidate { row, live, .. } => {
                Some((row.folder_name.clone(), live.row.standing.clone()))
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
    assert_eq!(
        bae_import::import_list::ImportList::new(manager.store.clone())
            .load_tab_counts()
            .await
            .unwrap()
            .pending,
        states.len() as u32
    );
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
        releases: Vec::new(),
        watched_folders: vec![crate::FixtureWatchedFolder {
            path: temp_dir.path().join("watched").to_string_lossy().into_owned(),
            candidates: vec![
                fixture_candidate("Identified Folder", State::Identified),
                fixture_candidate("Failed Folder", State::ImportError),
            ],
        }],
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        storage: false,
        track_seconds: 1,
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
                    | bae_import::AlbumLine::TitleAndPeople { title, .. }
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

use super::silence::silent_wav;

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
        releases: Vec::new(),
        watched_folders: Vec::new(),
        playing: Some(playing),
        playlists: Vec::new(),
        works: Vec::new(),
        storage: false,
        track_seconds: 1,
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

    let albums = listed_albums(&manager.store).await;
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
    let pregap = manager.records.track_audio(&tracks[1].id).await.unwrap();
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
            (bae_types::track_audio::DbAudioSegmentRole::AudioPregap, 132_300, Some(220_500)),
            (bae_types::track_audio::DbAudioSegmentRole::Main, 220_500, None),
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
    let album_id = listed_albums(&manager.store).await[0].id.clone();
    let release_id = manager.records.get_releases_for_album(&album_id).await.unwrap()[0].id.clone();
    let pregap_track =
        manager.records.get_tracks_for_release(&release_id).await.unwrap()[1].id.clone();

    let (device, _capture, _audio_clock) = bae_playback::test_capture::manual_capture_device();
    let playback = test
        .library
        .start_playback_on(device, bae_playback::test_capture::wall_playback_clock(), true)
        .await;
    let values = manager
        .values_until_closed(bae_playback::tables::subscribe_now_playing(test.library.store()));
    let mut positions = playback.subscribe_positions();
    let restored = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let value = values.next().await.expect("the playback values resolve");
            if let bae_playback::PlaybackState::Paused { track, .. } = value.state {
                return track;
            }
        }
    })
    .await
    .expect("playback resumes the fixture's track");
    assert_eq!(restored.track_id, pregap_track);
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
        .map(|(index, (title, seconds))| crate::FixturePlayingTrack {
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

    let albums = listed_albums(&manager.store).await;
    let release_id =
        manager.records.get_releases_for_album(&albums[0].id).await.unwrap()[0].id.clone();
    let tracks = manager.records.get_tracks_for_release(&release_id).await.unwrap();
    assert_eq!(
        tracks.iter().map(|track| (track.title.as_str(), track.duration_ms)).collect::<Vec<_>>(),
        [("First Track", 3_000), ("Second Track", 4_000), ("Third Track", 5_000)]
    );
    let files = manager.get_files_for_release(&release_id).await.unwrap();
    for (track, name) in tracks.iter().zip(["01.wav", "02.wav", "03.wav"]) {
        let audio = manager.records.track_audio(&track.id).await.unwrap();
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
    let album_id = listed_albums(&manager.store).await[0].id.clone();
    let release_id = manager.records.get_releases_for_album(&album_id).await.unwrap()[0].id.clone();
    let second_track =
        manager.records.get_tracks_for_release(&release_id).await.unwrap()[1].id.clone();

    let (device, _capture, _audio_clock) = bae_playback::test_capture::manual_capture_device();
    let playback = test
        .library
        .start_playback_on(device, bae_playback::test_capture::wall_playback_clock(), true)
        .await;
    let values = manager
        .values_until_closed(bae_playback::tables::subscribe_now_playing(test.library.store()));
    let mut positions = playback.subscribe_positions();
    let restored = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let value = values.next().await.expect("the playback values resolve");
            if let bae_playback::PlaybackState::Paused { track, .. } = value.state {
                return track;
            }
        }
    })
    .await
    .expect("playback resumes the fixture's track");
    assert_eq!(restored.track_id, second_track);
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
            "artists": ["Artist Name"], {audio}, "track": 1, "position_ms": 0}}, "playlists": [], "works": []}}"#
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

/// A fixture's silent audio is in the app directory, so a temporary app
/// directory's removal takes it too.
#[tokio::test]
async fn a_fixtures_silent_audio_is_inside_the_app_directory() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();

    let silence = manager.write_silence(1).await.unwrap();

    assert!(silence.path().starts_with(temp_dir.path()), "{}", silence.path().display());
    assert!(temp_dir.exists(silence.path()));
}
