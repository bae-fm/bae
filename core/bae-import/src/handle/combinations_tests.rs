//! Combining folders picked together into one release and separating them
//! again, and the files of a folder picked release: its own audio, and the
//! cover of the folder it sits in when the scan says so. The parts a
//! separation makes are queued for identification only while automatic
//! identification is on.

use super::*;
use crate::handle::tests::*;
use crate::identification::tests::*;
use crate::tables::tests::folder_below;
use crate::tests::import::TestImport;
use bae_util::test_files::TestFolder;
use std::path::Path;
use std::path::PathBuf;

/// The folder names of the pending rows the queue holds, in path order.
async fn pending(handle: &ImportServiceHandle) -> Vec<String> {
    let items = handle
        .load_list(crate::ImportListRequest::of(crate::ImportListView {
            order: crate::ImportListOrder::PathAscending,
            ..crate::ImportListView::default()
        }))
        .await
        .unwrap();
    items
        .iter()
        .filter_map(|item| match item {
            crate::ImportListItem::Candidate { row, .. } => Some(row.folder_name.clone()),
            _ => None,
        })
        .collect()
}

/// Folders picked together leave the queue as one release, and separating it
/// brings them back as they were, drafts and all.
#[tokio::test(flavor = "multi_thread")]
async fn separating_picked_folders_returns_them_as_they_were() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db.clone());
    let first_root = TestFolder::new();
    let second_root = TestFolder::new();
    let (first, first_key, _) = picked_candidate(&tables, &first_root, "Volume A").await;
    let (_, second_key, _) = picked_candidate(&tables, &second_root, "Volume B").await;
    let handle = parts.start().await.unwrap();
    let before = pane(&handle, &first_key).await.draft().unwrap().metadata_draft.clone();
    assert_eq!(pending(&handle).await.len(), 2);

    let key = handle.combine_candidates(vec![first_key.clone(), second_key.clone()]).await.unwrap();
    // The two roots are temporary folders, so which one sorts first — and so
    // plays first and names the release — is the order of their keys.
    let mut members = vec![(first_key.clone(), "Volume A"), (second_key.clone(), "Volume B")];
    members.sort();
    assert_eq!(pending(&handle).await, vec![members[0].1.to_string()]);
    let order: Vec<crate::CandidateKey> = members.into_iter().map(|(key, _)| key).collect();
    let counter = db.track_work_for_test().await.unwrap();
    let grouping = tables.load_grouping(&key).await.unwrap();
    assert_eq!(counter.take().app_read_statements, 1, "one statement reads a grouping");
    assert!(matches!(
        grouping,
        Some(crate::tables::GroupingFacts::Picked { members }) if members == order
    ));

    handle.separate_candidate(&key).await.unwrap();
    assert!(tables.load_grouping(&key).await.unwrap().is_none());
    assert!(handle.get_release_candidate(&key).await.unwrap().is_none());
    assert_eq!(pending(&handle).await.len(), 2);
    assert_eq!(pane(&handle, &first_key).await.draft().unwrap().metadata_draft, before);
    assert_eq!(handle.get_release_candidate(&first_key).await.unwrap().unwrap().files, first.files);
    shut_down(handle).await;
}

/// Picking every release below one folder reads that folder as one release,
/// the way the scan reads a folder of disc parts: the same action, and the
/// same reading the header's "Combine as one release" writes. The pane's
/// part count, which SQL counts, is 0 for each folder and 2 for the release
/// read from both. Separating it keeps the folder's releases apart.
#[tokio::test(flavor = "multi_thread")]
async fn combining_every_release_under_a_folder_reads_that_folder_as_one() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for live in ["Live A", "Live B"] {
        let folder = root.join("Artist").join(live);
        tmp.create_folder(&folder);
        tmp.copy_fixture(&fixture, folder.join("01.flac"));
    }
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    assert_eq!(pending(&handle).await, vec!["Live A".to_string(), "Live B".to_string()]);
    let keys: Vec<crate::CandidateKey> = ["Live A", "Live B"]
        .iter()
        .map(|live| crate::CandidateKey::folder(&root.join("Artist").join(live)))
        .collect();

    assert_eq!(pane(&handle, &keys[0]).await.part_count, 0);

    let key = handle.combine_candidates(keys.clone()).await.unwrap();
    assert_eq!(
        tables.load_grouping(&key).await.unwrap(),
        Some(crate::tables::GroupingFacts::Anchored {
            folder: crate::FolderReleaseDecisionKey {
                watched_folder_path: root.clone(),
                relative_folder: crate::RelativeFolder::test("Artist"),
            },
            decision: crate::FolderReleaseDecision::CombineAsOneRelease,
        })
    );
    assert_eq!(pending(&handle).await, vec!["Artist".to_string()]);
    let release = handle.get_release_candidate(&key).await.unwrap().unwrap();
    assert_eq!(release.files.parts.len(), 2);
    assert_eq!(pane(&handle, &key).await.part_count, 2);

    assert_eq!(handle.separate_candidate(&key).await.unwrap(), keys);
    assert_eq!(pending(&handle).await, vec!["Live A".to_string(), "Live B".to_string()]);
    assert!(matches!(
        tables.load_grouping(&key).await.unwrap(),
        Some(crate::tables::GroupingFacts::Anchored {
            decision: crate::FolderReleaseDecision::KeepAsSeparateReleases,
            ..
        })
    ));
    shut_down(handle).await;
}

/// Separating releases picked together from one folder answers with their
/// keys in the order the list runs them in by path: by their names, numbers
/// read as numbers.
#[tokio::test(flavor = "multi_thread")]
async fn separating_picked_releases_answers_with_their_keys_in_path_order() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for live in ["Live 2", "Live 3", "Live 10"] {
        let folder = root.join("Artist").join(live);
        tmp.create_folder(&folder);
        tmp.copy_fixture(&fixture, folder.join("01.flac"));
    }
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let key_of = |live: &str| crate::CandidateKey::folder(&root.join("Artist").join(live));

    // Live 3 stays out, so the pick is not every release under `Artist/`.
    let key = handle.combine_candidates(vec![key_of("Live 10"), key_of("Live 2")]).await.unwrap();
    assert!(matches!(
        tables.load_grouping(&key).await.unwrap(),
        Some(crate::tables::GroupingFacts::Picked { .. })
    ));

    assert_eq!(
        handle.separate_candidate(&key).await.unwrap(),
        vec![key_of("Live 2"), key_of("Live 10")]
    );
    shut_down(handle).await;
}

/// A release the person combined from folders, with a log beside them, is
/// built from what the scan stored: its run gets the log's Disc ID and opens
/// no file.
#[tokio::test(flavor = "multi_thread")]
async fn a_combined_release_with_a_log_beside_it_opens_no_file_for_its_run() {
    use bae_identify::signals::DiscIdSignal;
    use bae_import_base::test_reads::{count, FileRead};

    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let set = root.join("Artist").join("Set");
    let fixtures = bae_import_base::test_fixtures::fixtures_dir();
    for disc in ["One", "Two", "Three"] {
        let folder = set.join(disc);
        tmp.create_folder(&folder);
        tmp.copy_fixture(fixtures.join("flac/01 Test Track 1.flac"), folder.join("01.flac"));
    }
    tmp.copy_fixture(fixtures.join("logs/test_album.log"), set.join("rip.log"));
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    let set = root.join("Artist").join("Set");
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();

    let picked = ["One", "Two"].map(|disc| crate::CandidateKey::folder(&set.join(disc)));
    let key = handle.combine_candidates(picked.to_vec()).await.unwrap();
    let disc_id = run_signals(&handle, &key).await.disc_id.clone();

    assert!(
        matches!(&disc_id, DiscIdSignal::Computed { discs } if discs.len() == 1),
        "{disc_id:?}"
    );
    assert_eq!(count(FileRead::RipLog, &set.join("rip.log")), 1, "the scan alone read the log");
    for disc in ["One", "Two"] {
        assert_eq!(count(FileRead::SongOpen, &set.join(disc).join("01.flac")), 1, "{disc}");
    }
    shut_down(handle).await;
}

/// A log beside combined folders whose read fails in one scan is read by the
/// next one, and the combined release's run after it gets the Disc ID.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_log_beside_combined_folders_whose_read_fails_is_read_by_the_next_scan() {
    use bae_identify::signals::DiscIdSignal;
    use std::os::unix::fs::PermissionsExt;

    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let set = root.join("Artist").join("Set");
    let fixtures = bae_import_base::test_fixtures::fixtures_dir();
    for disc in ["One", "Two", "Three"] {
        let folder = set.join(disc);
        tmp.create_folder(&folder);
        tmp.copy_fixture(fixtures.join("flac/01 Test Track 1.flac"), folder.join("01.flac"));
    }
    let log = set.join("rip.log");
    tmp.copy_fixture(fixtures.join("logs/test_album.log"), &log);
    tmp.set_permissions(&log, std::fs::Permissions::from_mode(0o000));
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    let set = root.join("Artist").join("Set");
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let picked = ["One", "Two"].map(|disc| crate::CandidateKey::folder(&set.join(disc)));
    let key = handle.combine_candidates(picked.to_vec()).await.unwrap();

    let before = run_signals(&handle, &key).await.disc_id.clone();
    tmp.set_permissions(&log, std::fs::Permissions::from_mode(0o600));
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let after = run_signals(&handle, &key).await.disc_id.clone();

    assert_eq!(before, DiscIdSignal::Absent);
    assert!(matches!(&after, DiscIdSignal::Computed { discs } if discs.len() == 1), "{after:?}");
    shut_down(handle).await;
}

/// `Album` under a fresh watched root holding `discs`, each a folder of one
/// track, beside a cover — and a track of its own when `album_track` — read
/// whole, with the album folder's discs kept as releases of their own.
async fn album_of_discs(
    parts: &TestImport,
    tables: &crate::tables::ImportTables,
    tmp: &TestFolder,
    discs: &[&str],
    album_track: bool,
) -> (ImportServiceHandle, PathBuf) {
    let root = tmp.path().join("music");
    let album = root.join("Album");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for disc in discs {
        tmp.create_folder(album.join(disc));
        tmp.copy_fixture(&fixture, album.join(disc).join("01.flac"));
    }
    if album_track {
        tmp.copy_fixture(&fixture, album.join("00.flac"));
    }
    tmp.write(album.join("cover.jpg"), [0xFF, 0xD8, 0xFF, 0xE0]);
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let reading = crate::tables::tests::known_of_root(tables, &root)
        .await
        .1
        .get(&crate::RelativeFolder::test("Album"))
        .cloned()
        .expect("the scan read the album folder");
    if reading.decision == crate::FolderReleaseDecision::CombineAsOneRelease {
        handle.separate_candidate(&reading.grouping).await.unwrap();
    }
    (handle, root.join("Album"))
}

fn key_of(folder: &Path) -> crate::CandidateKey {
    crate::CandidateKey::folder(folder)
}

/// The relative paths of the files the release at `key` holds.
async fn files_of(handle: &ImportServiceHandle, key: &crate::CandidateKey) -> Vec<String> {
    handle
        .get_release_candidate(key)
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("{key} is a release to work on"))
        .files
        .files
        .iter()
        .map(|entry| entry.file.relative_path.clone())
        .collect()
}

/// Two discs picked out of three in the album folder make a release that
/// holds the album's cover, which the disc left out does not; separated, the
/// discs hold only their own files again.
#[tokio::test(flavor = "multi_thread")]
async fn two_discs_of_three_take_the_album_folders_cover() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let (handle, album) =
        album_of_discs(&parts, &tables, &tmp, &["Disc 1", "Disc 2", "Disc 3"], false).await;
    assert_eq!(files_of(&handle, &key_of(&album.join("Disc 3"))).await, ["01.flac"]);

    let key = handle
        .combine_candidates(vec![key_of(&album.join("Disc 1")), key_of(&album.join("Disc 2"))])
        .await
        .unwrap();
    assert!(matches!(
        tables.load_grouping(&key).await.unwrap(),
        Some(crate::tables::GroupingFacts::Picked { .. })
    ));
    assert_eq!(files_of(&handle, &key).await, ["cover.jpg", "Disc 1/01.flac", "Disc 2/01.flac"]);
    assert_eq!(files_of(&handle, &key_of(&album.join("Disc 3"))).await, ["01.flac"]);

    handle.separate_candidate(&key).await.unwrap();
    assert_eq!(files_of(&handle, &key_of(&album.join("Disc 1"))).await, ["01.flac"]);
    shut_down(handle).await;
}

/// An album folder with a track of its own is a release, and its cover is
/// that release's: discs picked below it do not take it, and the album picked
/// with one of its discs holds it once, as its own.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_that_is_a_release_keeps_its_cover() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let (handle, album) = album_of_discs(&parts, &tables, &tmp, &["Disc 1", "Disc 2"], true).await;
    assert_eq!(files_of(&handle, &key_of(&album)).await, ["00.flac", "cover.jpg"]);

    let discs = handle
        .combine_candidates(vec![key_of(&album.join("Disc 1")), key_of(&album.join("Disc 2"))])
        .await
        .unwrap();
    assert_eq!(files_of(&handle, &discs).await, ["Disc 1/01.flac", "Disc 2/01.flac"]);
    handle.separate_candidate(&discs).await.unwrap();

    let nested = handle
        .combine_candidates(vec![key_of(&album), key_of(&album.join("Disc 1"))])
        .await
        .unwrap();
    assert_eq!(files_of(&handle, &nested).await, ["00.flac", "cover.jpg", "Disc 1/01.flac"]);
    shut_down(handle).await;
}

/// Picking one folder, none, or one twice reaches `combine_releases`, whose
/// refusal comes back as it is.
#[tokio::test(flavor = "multi_thread")]
async fn fewer_than_two_picked_folders_come_back_as_the_refusal() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let (handle, album) = album_of_discs(&parts, &tables, &tmp, &["Disc 1", "Disc 2"], true).await;

    for keys in [vec![], vec![key_of(&album.join("Disc 1"))], vec![key_of(&album); 2]] {
        let error = handle.combine_candidates(keys.clone()).await.expect_err("too few folders");
        let too_few = matches!(
            error,
            crate::ImportError::Combine(crate::grouping::CombineRefusal::TooFewFolders)
        );
        assert!(too_few, "{keys:?}: {error:?}");
    }
    shut_down(handle).await;
}

/// Two releases under `folder`, each with a file of its own, scanned with the
/// setting off and read as one release by the person. Returns the parts and
/// the combined release's key.
async fn combined_parts(fixture: &Fixture, folder: &str) -> (Vec<PathBuf>, crate::CandidateKey) {
    let parts: Vec<PathBuf> = ["Side A", "Side B"]
        .iter()
        .map(|side| {
            let dir = fixture.disc_id_candidate(&format!("{folder}/{side}"));
            fixture.temp.write(dir.join("notes.txt"), side);
            dir
        })
        .collect();
    fixture.provider.route("/discid/", 200, "{}");
    fixture.set_identify_automatically(false).await;
    fixture.scan(2).await;
    let combined = fixture
        .import
        .combine_candidates(parts.iter().map(|dir| crate::CandidateKey::folder(dir)).collect())
        .await
        .unwrap();
    (parts, combined)
}

/// Separating a combined folder finds its parts again: with the setting on
/// each is identified on its own, and with it off none is. Each setting is a
/// test of its own, since each needs a folder nothing has scanned.
async fn separating_a_folder_queues_its_parts_as_the_setting_says(automatic: bool) {
    let fixture = Fixture::new(&format!("separate-folder-{automatic}")).await;
    let (parts, combined) = combined_parts(&fixture, "Box").await;
    fixture.set_identify_automatically(automatic).await;

    fixture.import.separate_candidate(&combined).await.unwrap();
    fixture.drain_automatic().await;

    for part in &parts {
        assert_eq!(
            fixture.identified_for(part).await.is_some(),
            automatic,
            "{} with the setting {}",
            part.display(),
            if automatic { "on" } else { "off" }
        );
    }
    // The parts share a disc ID, so one lookup can answer both.
    if !automatic {
        assert_eq!(
            fixture.provider.count_containing("/discid/"),
            0,
            "{:?}",
            fixture.provider.requests()
        );
    }
}

/// Separating releases picked together returns each to the queue as found.
/// Each setting is a test of its own, since each needs folders nothing has
/// scanned.
async fn separating_picked_releases_queues_them_as_the_setting_says(automatic: bool) {
    let fixture = Fixture::new(&format!("separate-picked-{automatic}")).await;
    // A third release beside them keeps the two from being every release
    // in one folder, so they are picked rather than a folder read as one.
    let other = fixture.disc_id_candidate("Other");
    fixture.temp.write(other.join("notes.txt"), "other");
    let picked: Vec<PathBuf> = ["Album A", "Album B"]
        .iter()
        .map(|name| {
            let dir = fixture.disc_id_candidate(name);
            fixture.temp.write(dir.join("notes.txt"), name);
            dir
        })
        .collect();
    fixture.provider.route("/discid/", 200, "{}");
    fixture.set_identify_automatically(false).await;
    fixture.scan(3).await;
    let combined = fixture
        .import
        .combine_candidates(picked.iter().map(|dir| crate::CandidateKey::folder(dir)).collect())
        .await
        .unwrap();
    assert!(combined.as_bytes().starts_with(b"grouping:"), "{combined} is a picked grouping");
    fixture.set_identify_automatically(automatic).await;

    fixture.import.separate_candidate(&combined).await.unwrap();
    fixture.drain_automatic().await;

    for dir in &picked {
        assert_eq!(fixture.identified_for(dir).await.is_some(), automatic);
    }
    assert!(fixture.identified_for(&other).await.is_none());
    // The parts share a disc ID, so one lookup can answer both.
    if !automatic {
        assert_eq!(
            fixture.provider.count_containing("/discid/"),
            0,
            "{:?}",
            fixture.provider.requests()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn separating_a_folder_queues_its_parts_while_the_setting_is_on() {
    separating_a_folder_queues_its_parts_as_the_setting_says(true).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn separating_a_folder_queues_none_of_its_parts_while_the_setting_is_off() {
    separating_a_folder_queues_its_parts_as_the_setting_says(false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn separating_picked_releases_queues_them_while_the_setting_is_on() {
    separating_picked_releases_queues_them_as_the_setting_says(true).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn separating_picked_releases_queues_none_while_the_setting_is_off() {
    separating_picked_releases_queues_them_as_the_setting_says(false).await;
}

/// Reading a folder one way or the other from what the scan stored gives what
/// a scan of the disk gives: the folders' loose files go where that scan puts
/// them, so a refresh after each reading changes nothing. `Artist` holds one
/// release while `Box` is combined, so its own text goes with that release.
#[tokio::test(flavor = "multi_thread")]
async fn a_folder_read_from_the_store_is_as_a_scan_reads_it() {
    let (parts, db, _library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let fixtures = bae_import_base::test_fixtures::fixtures_dir();
    for live in ["Live 2", "Live 10"] {
        let folder = root.join("Artist/Box").join(live);
        tmp.create_folder(&folder);
        tmp.copy_fixture(fixtures.join("flac/01 Test Track 1.flac"), folder.join("01.flac"));
    }
    tmp.create_folder(root.join("Artist/Box/Scans"));
    for text in ["Artist/about.txt", "Artist/Box/notes.txt", "Artist/Box/Scans/page.txt"] {
        tmp.write(root.join(text), "words");
    }
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let keys: Vec<crate::CandidateKey> = ["Live 2", "Live 10"]
        .iter()
        .map(|live| crate::CandidateKey::folder(&folder_below(&root, "Artist/Box").join(live)))
        .collect();
    let mut apart = Vec::new();
    for key in &keys {
        apart.push(handle.get_release_candidate(key).await.unwrap().unwrap());
    }

    let key = handle.combine_candidates(keys.clone()).await.unwrap();
    let combined = handle.get_release_candidate(&key).await.unwrap().unwrap();
    assert_eq!(combined.files.files.len(), 5, "both tracks and the three texts");
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    assert_eq!(handle.get_release_candidate(&key).await.unwrap().unwrap(), combined);

    assert_eq!(handle.separate_candidate(&key).await.unwrap(), keys);
    for refreshed in [false, true] {
        if refreshed {
            handle.refresh_watched_folder(root.clone()).await.unwrap();
        }
        for (key, apart) in keys.iter().zip(&apart) {
            assert_eq!(&handle.get_release_candidate(key).await.unwrap().unwrap(), apart);
        }
        assert_eq!(pending(&handle).await.len(), 2);
    }
    shut_down(handle).await;
}

/// `root` watched and scanned, with an album of one track in each of `albums`,
/// and in each of `downloading` one whose second track is still arriving.
async fn scanned_albums(
    tmp: &TestFolder,
    albums: &[&str],
    downloading: &[&str],
) -> (ImportServiceHandle, PathBuf, TestFolder) {
    let (parts, db, library) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let root = tmp.path().join("music");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    for album in albums.iter().chain(downloading) {
        tmp.create_folder(root.join(album));
        tmp.copy_fixture(&fixture, root.join(album).join("01.flac"));
    }
    for album in downloading {
        tmp.write(root.join(album).join("02.flac.part"), "part of a track");
    }
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    (handle, root, library)
}

/// A folder with a disc still downloading isn't read as one release, which
/// would lack that disc: combining the discs beside it is refused with the
/// reason, and changes nothing. Once the download ends, all three combine.
#[tokio::test(flavor = "multi_thread")]
async fn combining_discs_beside_one_still_downloading_is_refused() {
    let tmp = TestFolder::new();
    let (handle, root, _library) =
        scanned_albums(&tmp, &["Box/Live A", "Box/Live B"], &["Box/Live C"]).await;
    let key_of = |live: &str| crate::CandidateKey::folder(&root.join("Box").join(live));

    let refused =
        handle.combine_candidates(vec![key_of("Live A"), key_of("Live B")]).await.unwrap_err();
    assert!(
        matches!(
            &refused,
            crate::ImportError::GroupingBlocked {
                reason: crate::grouping::GroupingBlock::FolderFilesDownloading { folder }
            } if folder == "Live C"
        ),
        "{refused:?}"
    );
    assert_eq!(pending(&handle).await, ["Live A", "Live B"]);

    tmp.remove(root.join("Box/Live C/02.flac.part"));
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    let keys = ["Live A", "Live B", "Live C"].map(key_of).to_vec();
    let key = handle.combine_candidates(keys).await.unwrap();
    let release = handle.get_release_candidate(&key).await.unwrap().unwrap();
    assert_eq!(release.files.parts.len(), 3);
    shut_down(handle).await;
}

/// The tracks still downloading into a folder are its own release's, so
/// releases picked in that folder combine without waiting for them.
#[tokio::test(flavor = "multi_thread")]
async fn picked_albums_combine_beside_their_folders_own_downloading_tracks() {
    let tmp = TestFolder::new();
    let (handle, root, _library) =
        scanned_albums(&tmp, &["Artist/A", "Artist/B", "Artist/C"], &["Artist"]).await;
    let keys =
        ["A", "B"].map(|album| crate::CandidateKey::folder(&root.join("Artist").join(album)));

    let key = handle.combine_candidates(keys.to_vec()).await.unwrap();
    let combined = handle.get_release_candidate(&key).await.unwrap().unwrap();
    assert_eq!(combined.files.files.len(), 2);
    shut_down(handle).await;
}

/// An album still downloading beside the combined folder counts as a release
/// there, as it does to a scan: the files of the folder that holds both stay
/// that folder's, and don't go with the combined release.
#[tokio::test(flavor = "multi_thread")]
async fn a_combined_folder_beside_a_download_takes_no_files_of_the_folder_above() {
    let tmp = TestFolder::new();
    tmp.write(tmp.path().join("music/Artist/notes.txt"), "words");
    let (handle, root, _library) =
        scanned_albums(&tmp, &["Artist/Box/Live A", "Artist/Box/Live B"], &["Artist/New"]).await;
    let keys = ["Live A", "Live B"]
        .map(|live| crate::CandidateKey::folder(&folder_below(&root, "Artist/Box").join(live)));

    let key = handle.combine_candidates(keys.to_vec()).await.unwrap();
    let combined = handle.get_release_candidate(&key).await.unwrap().unwrap();
    assert_eq!(combined.files.files.len(), 2, "the two tracks, without the notes");
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    assert_eq!(handle.get_release_candidate(&key).await.unwrap().unwrap(), combined);
    shut_down(handle).await;
}

/// What combining the two albums in `Artist/Box` and separating them again cost
/// the store, with the albums `around` it in the watched folder, each with a
/// CUE sheet the person left out: the steps of each one's reads and writes.
async fn combining_work(around: Vec<String>) -> [usize; 4] {
    let (parts, db, _library) = setup_test_import().await;
    // No identification of the albums runs beside the combine, adding its work.
    parts.edit_preferences(|prefs| prefs.identification.automatic = false).await;
    let tables = crate::tables::ImportTables::new(db.clone());
    let tmp = TestFolder::new();
    let root = tmp.path().join("music");
    let fixture = bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
    let boxed = ["Artist/Box/Live A", "Artist/Box/Live B"];
    for album in boxed.iter().copied().chain(around.iter().map(String::as_str)) {
        tmp.create_folder(root.join(album));
        tmp.copy_fixture(&fixture, root.join(album).join("01.flac"));
    }
    for album in &around {
        tmp.write(
            root.join(album).join("Disc.cue"),
            "FILE \"01.flac\" WAVE\n  TRACK 01 AUDIO\n    INDEX 01 00:00:00\n",
        );
    }
    let root = crate::watched_path::canonical_absolute_root(&root).unwrap();
    tables.add_watched_import_folder(&root).await.unwrap();
    let handle = parts.start().await.unwrap();
    handle.refresh_watched_folder(root.clone()).await.unwrap();
    for album in &around {
        handle
            .set_sheet_place(
                crate::CandidateKey::folder(&folder_below(&root, album)),
                "Disc.cue".to_string(),
                crate::folder_scanner::SheetPlace::Ignored,
            )
            .await
            .unwrap();
    }
    let keys = boxed
        .iter()
        .map(|album| crate::CandidateKey::folder(&folder_below(&root, album)))
        .collect();
    let counter = db.track_work_for_test().await.unwrap();
    let key = handle.combine_candidates(keys).await.unwrap();
    let combined = counter.take();
    handle.separate_candidate(&key).await.unwrap();
    let separated = counter.take();
    shut_down(handle).await;
    [
        combined.app_read_steps,
        combined.app_write_steps,
        separated.app_read_steps,
        separated.app_write_steps,
    ]
}

/// Combining the albums of a folder, and separating them, takes the same work
/// with `many` albums that `named` places around it as with a few.
async fn costs_the_same_among(named: fn(usize) -> String) {
    let (few, many) = tokio::join!(
        combining_work((0..5).map(named).collect()),
        combining_work((0..45).map(named).collect()),
    );
    for (few, many) in few.into_iter().zip(many) {
        // A search of a deeper index takes a few more steps.
        assert!(many <= few + few / 20, "40 more albums took {many} steps where 5 took {few}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn combining_a_folder_costs_the_same_however_many_albums_are_beside_it() {
    costs_the_same_among(|number| format!("Artist/Album {number}")).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn combining_a_folder_costs_the_same_however_many_albums_are_in_other_folders() {
    costs_the_same_among(|number| format!("Other {number}/Album")).await;
}
