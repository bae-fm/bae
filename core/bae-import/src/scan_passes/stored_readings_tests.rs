//! What a scan stores of the files it reads: each song is opened once, a run
//! of a stored release opens no file, and a pass that keeps too many
//! pictures ends however its writes end.

use super::reads_tests::PictureTagReader;
use super::*;
use crate::folder_scanner::{FolderCandidate, ScanItem};
use crate::handle::tests::documents_in;
use crate::scan_passes::tests::*;
use crate::service::tests::*;
use bae_identify::signals::{DiscIdSignal, Signals, TextSignal};
use bae_import_base::test_reads::{count, FileRead};
use bae_util::test_channels::HANG_GUARD;
use std::path::{Path, PathBuf};

/// How many bytes each song's picture has, which is more than
/// [`KEPT_BYTES`].
const PICTURE: usize = 16;

/// How many bytes of pictures a scan of these tests keeps before its walk
/// waits, so that one song's picture passes it.
const KEPT_BYTES: usize = 8;

/// How many times the song at `path` was opened.
fn opens(path: &Path) -> u64 {
    count(FileRead::SongOpen, path)
}

/// The canonical form of `root`, watched.
async fn watched(test: &TestService, root: &Path) -> PathBuf {
    let root = crate::watched_path::canonical_absolute_root(root).unwrap();
    test.tables().add_watched_import_folder(&root).await.unwrap();
    root
}

/// A scan of the service's watched folders, in which each song embeds a
/// picture, and which keeps fewer bytes of pictures than one has.
fn scan_with_pictures(test: &TestService) -> (TestScan, crate::ImportEvents) {
    let (mut scan, events) = test.scan_with(
        Arc::new(PictureTagReader { bytes: PICTURE }),
        Arc::new(crate::folder_scanner::OsDirectoryReader),
    );
    scan.services.held_cover_bytes = KEPT_BYTES;
    (scan, events)
}

/// The one stored release at `folder`.
async fn stored_release(test: &TestService, folder: &Path) -> FolderCandidate {
    let item = test
        .tables()
        .load_folder_scan_item(&crate::CandidateKey::folder(folder))
        .await
        .unwrap()
        .expect("the folder is stored");
    let ScanItem::Valid(candidate) = item else { panic!("the release is valid: {item:?}") };
    candidate
}

/// The settled signals of a run over `candidate` as it is stored.
async fn run_signals(test: &TestService, candidate: FolderCandidate) -> Signals {
    let candidates = crate::CandidateRuntime::for_test_over(test.db.clone());
    let events = crate::ImportEventBus::new(candidates.clone());
    let mut heard = events.every_event();
    let extraction = crate::extraction::ExtractionService::new(
        crate::release_reads::test_tasks(),
        events,
        candidates,
        test.db.clone(),
        test.tables().clone(),
        bae_records::test_fixtures::test_records(&test.db),
        test.db.test_sources().files().clone(),
        crate::scan_counts::ScansRunningWatch::of_no_scans(),
        bae_diagnostics::Diagnostics::noop(),
    );
    let _run = extraction.start(
        crate::IdentifyRunId::for_test(1),
        candidate.key(),
        crate::extraction::ExtractionSource::Candidate { candidate },
        crate::extraction::Pictures::read_for_test(),
    );
    loop {
        let event = tokio::time::timeout(HANG_GUARD, heard.recv())
            .await
            .expect("the run settles")
            .expect("the events stay open");
        if let crate::ImportEvent::SignalsUpdated { signals, .. } = event {
            if matches!(signals.text, TextSignal::Settled { .. }) {
                return signals;
            }
        }
    }
}

/// A scan opens each song once and reads each log, report and text file once.
/// A run of the release opens none of them, and neither does a rescan of the
/// unchanged folder.
#[tokio::test(flavor = "multi_thread")]
async fn a_scan_reads_each_file_once_and_neither_a_run_nor_a_rescan_reads_one() {
    let test = setup_import_service().await;
    let album = test.temp.path().join("watched").join("Album");
    write_disc(&test.temp, &album, 2);
    let root = watched(&test, &test.temp.path().join("watched")).await;
    let album = root.join("Album");
    let documents = documents_in(&test.temp, &album);
    let songs = [album.join("01.flac"), album.join("02.flac")];
    let read_once = || {
        for song in &songs {
            assert_eq!(opens(song), 1, "{}", song.display());
        }
        for (read, path) in &documents {
            assert_eq!(count(*read, path), 1, "{}", path.display());
        }
    };
    let (scan, _events) = test.scan();

    scan.rescan(&root).await.unwrap();
    read_once();

    let signals = run_signals(&test, stored_release(&test, &album).await).await;
    assert!(
        matches!(&signals.disc_id, DiscIdSignal::Computed { discs } if discs.len() == 1),
        "{:?}",
        signals.disc_id
    );
    read_once();

    scan.rescan(&root).await.unwrap();
    read_once();
}

/// Two releases under one folder of a watched folder, each with more
/// pictures than a pass keeps, and their songs.
async fn two_pictured_releases(test: &TestService) -> (PathBuf, [PathBuf; 2]) {
    let releases = test.temp.path().join("watched").join("Releases");
    write_disc(&test.temp, &releases.join("First"), 1);
    write_disc(&test.temp, &releases.join("Second"), 1);
    let root = watched(test, &test.temp.path().join("watched")).await;
    let songs = ["First", "Second"].map(|name| root.join("Releases").join(name).join("01.flac"));
    (root, songs)
}

/// Set the modification time of each of `songs` to a minute from now.
fn change(test: &TestService, songs: &[PathBuf]) {
    for song in songs {
        test.temp
            .open_with(song, std::fs::OpenOptions::new().write(true))
            .set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(60))
            .unwrap();
    }
}

/// A scan of a watched folder whose releases each have more pictures than it
/// keeps reads each to the end, and opens each song once.
#[tokio::test(flavor = "multi_thread")]
async fn a_scan_past_the_pictures_it_keeps_opens_each_song_once() {
    let test = setup_import_service().await;
    let (root, songs) = two_pictured_releases(&test).await;
    let (scan, _events) = scan_with_pictures(&test);

    tokio::time::timeout(HANG_GUARD, scan.rescan(&root)).await.expect("the scan ends").unwrap();

    for song in &songs {
        assert_eq!(opens(song), 1, "{}", song.display());
    }
}

/// A read of a changed folder keeps its pictures until its one write, however
/// many they are, and opens each changed song once.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_of_a_changed_folder_past_the_pictures_it_keeps_opens_each_song_once() {
    let test = setup_import_service().await;
    let (root, songs) = two_pictured_releases(&test).await;
    let (scan, _events) = scan_with_pictures(&test);
    scan.rescan(&root).await.unwrap();
    change(&test, &songs);
    let folders = [std::ffi::OsString::from("Releases")].into_iter().collect();

    let unstored = tokio::time::timeout(
        HANG_GUARD,
        read_changed_folders(&root, &folders, &scan.services, &scan.cancellation),
    )
    .await
    .expect("the read of the folder ends");

    assert!(unstored.is_none());
    for song in &songs {
        assert_eq!(opens(song), 2, "{}", song.display());
    }
}

/// A write the store refuses while the walk waits for room ends the pass as a
/// failed scan, and the walk reads no further release.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_write_ends_a_walk_that_waits_for_room() {
    let test = setup_import_service().await;
    let (root, [_, second]) = two_pictured_releases(&test).await;
    crate::tables::ImportTables::fail_scan_item_writes_for_test(test.temp.path()).await;
    let (scan, _events) = scan_with_pictures(&test);

    let ended = tokio::time::timeout(HANG_GUARD, scan.rescan(&root)).await.expect("the scan ends");

    assert_eq!(ended, Err(ScanEnded::Failed));
    failed_scan_category(&test).await;
    assert_eq!(opens(&second), 0);
}

/// Write `Album/CD1` and `Album/CD2` under `folder`, one song each.
fn two_discs(test: &TestService, folder: &Path) -> [PathBuf; 2] {
    ["CD1", "CD2"].map(|disc| {
        let disc = folder.join("Album").join(disc);
        write_disc(&test.temp, &disc, 1);
        disc.join("01.flac")
    })
}

/// A folder that the scan reads as one release holds each disc's songs, which
/// are opened once.
#[tokio::test(flavor = "multi_thread")]
async fn discs_read_as_one_release_open_each_song_once() {
    let test = setup_import_service().await;
    let music = test.temp.path().join("watched");
    two_discs(&test, &music);
    let root = watched(&test, &music).await;
    let (scan, _events) = scan_with_pictures(&test);

    scan.rescan(&root).await.unwrap();

    for disc in ["CD1", "CD2"] {
        assert_eq!(opens(&root.join("Album").join(disc).join("01.flac")), 1, "{disc}");
    }
}

/// A wrapper folder with a file of its own takes the release below it, so the
/// scan reads the same songs again as part of that release, and opens each
/// once.
#[tokio::test(flavor = "multi_thread")]
async fn discs_under_a_wrapper_with_its_own_file_open_each_song_once() {
    let test = setup_import_service().await;
    let music = test.temp.path().join("watched");
    two_discs(&test, &music.join("Wrapper"));
    test.temp.write(music.join("Wrapper").join("notes.txt"), "notes");
    let root = watched(&test, &music).await;
    let (scan, _events) = scan_with_pictures(&test);

    scan.rescan(&root).await.unwrap();

    let items = test.tables().load_folder_scan_items(&root).await.unwrap();
    let [ScanItem::Valid(release)] = items.as_slice() else {
        panic!("the wrapper holds one release: {items:?}")
    };
    assert_eq!(release.file_root, root.join("Wrapper"));
    for disc in ["CD1", "CD2"] {
        let song = root.join("Wrapper").join("Album").join(disc).join("01.flac");
        assert_eq!(opens(&song), 1, "{disc}");
    }
}

/// Changing how a stored folder reads takes its songs' tags from the store.
#[tokio::test(flavor = "multi_thread")]
async fn changing_how_a_stored_folder_reads_opens_no_song() {
    let fixture = DecisionFixture::new(["CD1", "CD2"], 2).await;
    let album = fixture.root.join("Artist").join("Album");
    let songs: Vec<PathBuf> = ["CD1", "CD2"]
        .iter()
        .flat_map(|disc| ["01.flac", "02.flac"].map(|track| album.join(disc).join(track)))
        .collect();

    fixture
        .decide_watching_the_list(
            crate::FolderReleaseDecision::KeepAsSeparateReleases,
            &["CD1", "CD2"],
        )
        .await;

    for song in &songs {
        assert_eq!(opens(song), 1, "{}", song.display());
    }
}

/// Read `root` again from what the store knows of it, and store each release
/// the walk hands over in a write of its own.
async fn read_storing_each_release_alone(scan: &TestScan, root: &Path) {
    let services = &scan.services.services;
    let generation =
        services.tables.begin_folder_scan(root, crate::VolumeKind::Local).await.unwrap();
    let (edits, decisions, stored) = services.tables.load_known_of_root(root).await.unwrap();
    let inputs = crate::left_out::unreported_inputs();
    let (_, reads) = file_reads(stored, inputs, services).await.unwrap();
    let reads = Arc::new(reads);
    let (walk_reads, walk_root) = (reads.clone(), root.to_path_buf());
    let releases = bae_util::test_spawn::on_blocking_pool(move || {
        let ids = coven::SequentialIds::new();
        let new_key = || crate::folder_scanner::new_grouping_key(&ids);
        let mut releases = Vec::new();
        crate::folder_scanner::scan_for_candidates_with_reader_cancellable_and_directories(
            &crate::folder_scanner::OsDirectoryReader,
            walk_root,
            &crate::folder_scanner::ScanReadings {
                stored: &edits,
                decisions: &decisions,
                new_grouping_key: &new_key,
            },
            &walk_reads,
            &crate::folder_scanner::ScanCancellation::new(),
            |_| {},
            |item| {
                if let crate::folder_scanner::WalkItem::Entry(FolderEntry::Release(item)) = item {
                    releases.push(item);
                }
            },
            |_| {},
        )
        .unwrap();
        releases
    })
    .await;
    for release in releases {
        store_scan_items(
            root,
            generation,
            vec![FolderEntry::Release(release)],
            &reads,
            services,
            &mut Vec::new(),
            &mut Vec::new(),
        )
        .await
        .unwrap();
    }
}

/// Scan `music`, change the song at `changed` below it, and read it again,
/// storing each release in a write of its own: the song is opened once more.
async fn a_changed_song_is_opened_once(test: &TestService, music: &Path, changed: &str) {
    let root = watched(test, music).await;
    let (scan, _events) = scan_with_pictures(test);
    scan.rescan(&root).await.unwrap();
    let changed = root.join(changed);
    assert_eq!(opens(&changed), 1);
    change(test, std::slice::from_ref(&changed));

    read_storing_each_release_alone(&scan, &root).await;

    assert_eq!(opens(&changed), 2);
}

/// A stored release whose one song changed, its tentative and settled reading
/// stored in separate writes, opens that song once: the later write takes its
/// tags and picture from what the earlier one stored.
#[tokio::test(flavor = "multi_thread")]
async fn a_changed_song_of_a_stored_release_is_opened_once() {
    let test = setup_import_service().await;
    let music = test.temp.path().join("watched");
    write_disc(&test.temp, &music.join("Album"), 2);
    a_changed_song_is_opened_once(&test, &music, "Album/01.flac").await;
}

/// [`a_changed_song_of_a_stored_release_is_opened_once`] for a release read
/// from two disc folders, which is stored under another key than its
/// tentative reading.
#[tokio::test(flavor = "multi_thread")]
async fn a_changed_song_of_a_stored_combined_release_is_opened_once() {
    let test = setup_import_service().await;
    let music = test.temp.path().join("watched");
    two_discs(&test, &music);
    a_changed_song_is_opened_once(&test, &music, "Album/CD1/01.flac").await;
}

/// A rip log whose read fails in one scan is read by the next one, and the run
/// after it gets the Disc ID.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_log_whose_read_fails_is_read_by_the_next_scan() {
    use std::os::unix::fs::PermissionsExt;

    let test = setup_import_service().await;
    let music = test.temp.path().join("watched");
    write_disc(&test.temp, &music.join("Album"), 2);
    let root = watched(&test, &music).await;
    let album = root.join("Album");
    let [(_, log), ..] = documents_in(&test.temp, &album);
    test.temp.set_permissions(&log, std::fs::Permissions::from_mode(0o000));
    let (scan, _events) = test.scan();

    scan.rescan(&root).await.unwrap();
    let before = run_signals(&test, stored_release(&test, &album).await).await;
    test.temp.set_permissions(&log, std::fs::Permissions::from_mode(0o600));
    scan.rescan(&root).await.unwrap();
    let after = run_signals(&test, stored_release(&test, &album).await).await;

    assert_eq!(before.disc_id, DiscIdSignal::Absent);
    assert!(
        matches!(&after.disc_id, DiscIdSignal::Computed { discs } if discs.len() == 1),
        "{:?}",
        after.disc_id
    );
    assert_eq!(opens(&album.join("01.flac")), 1);
}
