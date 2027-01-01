//! Where the files of an import go in a library that a computer keeps, and what
//! a device says of a track whose original that computer can't read (§4.2).

use super::*;
use crate::test_import_service::{generate_tagged_album_files, TaggedTrack};
use bae_preferences::ImportDestination;
use bae_transfers::OutputKind;

/// Import the album `title` on `device`, as the person does from the import
/// list, from a folder of its own in `music`, and return what the import
/// reported.
async fn import(
    device: &KeptDevice,
    music: &TestFolder,
    title: &str,
) -> bae_import::ImportProgress {
    let album = music.create_folder(title);
    generate_tagged_album_files(
        music,
        &album,
        title,
        "Artist",
        None,
        &[TaggedTrack { filename: "01 Track.flac", title: "Track", track_number: 1 }],
    );
    let handle = device.library.start_discogs_import().await;
    let mut scans = handle.every_scan_event_for_test();
    handle.add_watched_folder(album.clone()).await.unwrap();
    bae_util::test_channels::next_matching(&mut scans, HANG_GUARD, |event| match event {
        bae_import::ScanEvent::FolderCandidate { candidate, .. } if candidate.path == album => {
            Some(())
        }
        _ => None,
    })
    .await
    .expect("the scan finds the album");
    let key = bae_import::CandidateKey::folder(&album);
    handle.select_candidate_file_tags(key.clone()).await.unwrap();
    let import = handle.start_import(&key).await.unwrap().expect_queued();
    let mut progress = handle.subscribe_import(import);
    bae_import::test_imports::wait_for_import_end(&mut progress).await
}

/// The one track of `release`.
async fn track_of(device: &KeptDevice, release: &str) -> String {
    device.library.records().get_tracks_for_release(release).await.unwrap()[0].id.clone()
}

/// The bytes that Settings → Storage shows for the library itself.
async fn library_bytes(device: &KeptDevice) -> u64 {
    let mut shown = device.library.manager().subscribe_device_storage();
    let storage = shown.next_inline().await.unwrap().unwrap();
    let library =
        |part: &&bae_app_base::StoragePart| part.kind == bae_app_base::StorageKind::Library;
    storage.parts.iter().find(library).expect("the library always shows").bytes
}

/// Have `device` send and read what there is now.
async fn pass(device: &KeptDevice) {
    let pass = device.library.store().retry_now().await.unwrap().await;
    assert!(matches!(pass, coven::RetryOutcome::Synced { .. }), "{pass:?}");
}

/// The library had an album, and the person had chosen This Mac for imports,
/// before the computer came to keep it. Its laptop plays that album and ones
/// imported since, whichever destination the library stores. Each import is
/// complete as it ends, and nothing is uploaded.
#[test]
fn each_import_on_the_keeping_computer_plays_on_its_devices() {
    on_app_runtime(async {
        let household = Household::importing_to(ImportDestination::ThisDevice).await;
        let computer = &household.computer.device;
        let collection = TestFolder::new();
        let mut tracks = vec![household.first_track.clone()];
        for (title, destination) in
            [("Album One", ImportDestination::ThisDevice), ("Album Two", ImportDestination::Cloud)]
        {
            computer.library.preferences().set_import_destination(destination).await.unwrap();
            let bae_import::ImportProgress::Complete { id, .. } =
                import(computer, &collection, title).await
            else {
                panic!("the import of {title} completes where its files are");
            };
            let transfers = computer.library.transfers();
            assert_eq!(transfers.count_pending_uploads_for_release(&id).await.unwrap(), 0);
            tracks.push(track_of(computer, &id).await);
        }

        let laptop = household.other_device().await;
        for track in &tracks {
            plays(&laptop, track).await;
        }
        laptop.close().await;
        household.computer.close().await;
    });
}

/// Another computer imports an album and sends it to the keeping one, which
/// then plays it, exports it and counts its bytes with the library's own. It
/// refuses to pin what it has.
#[test]
fn an_import_on_another_computer_goes_to_the_keeping_computer() {
    on_app_runtime(async {
        let household = Household::new().await;
        let computer = &household.computer.device;
        let laptop = household.other_device().await;
        let before = library_bytes(computer).await;
        let collection = TestFolder::new();
        laptop
            .library
            .preferences()
            .set_import_destination(ImportDestination::Cloud)
            .await
            .unwrap();
        let bae_import::ImportProgress::RemoteUploadQueued { id, .. } =
            import(&laptop, &collection, "Album One").await
        else {
            panic!("the import's files go to the keeping computer");
        };
        let mut uploads = laptop.library.records().subscribe_has_pending_uploads_for_release(&id);
        query_matching(&mut uploads, |pending| !pending).await;
        pass(&laptop).await;
        pass(computer).await;

        plays(computer, &track_of(computer, &id).await).await;
        let original = collection.read("Album One/01 Track.flac");
        let after = library_bytes(computer).await;
        assert!(after >= before + original.len() as u64, "{before} bytes became {after}");
        let transfers = computer.library.transfers();
        let error = transfers.enqueue_pins(vec![id.clone()]).await.expect_err("it has the files");
        assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::KeptByAComputer);
        let exported = TestFolder::new();
        transfers.export_release(&id, exported.path(), OutputKind::Export).await.unwrap();
        let folder = exported.entries("").pop().expect("the export makes the release's folder");
        assert_eq!(exported.read(format!("{folder}/01 Track.flac")), original);
        laptop.close().await;
        household.computer.close().await;
    });
}

/// What `device` says as `track` can't play.
async fn why_it_stops(device: &KeptDevice, track: &str) -> bae_playback::PlaybackErrorReason {
    let (playback, _capture) = start_capture_playback(&device.library).await;
    let mut progress = playback.subscribe_progress();
    device.library.play_track(&playback, track).await;
    let reason =
        bae_util::test_channels::next_matching(&mut progress, HANG_GUARD, |event| match event {
            bae_playback::PlaybackProgress::PlaybackError { reason }
            | bae_playback::PlaybackProgress::StaysPaused { reason } => Some(reason),
            _ => None,
        })
        .await
        .expect("the person reads why the track stops");
    playback.shutdown().await;
    reason
}

/// The person moves an album's file away on the keeping computer, and later
/// puts another file in its place. The laptop names the track, the computer and
/// what is wrong, and plays the track once the file is back as it was.
#[test]
fn a_play_names_the_computer_that_lost_the_original() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let track = &household.first_track;
        let stopped = |problem, computer| bae_playback::PlaybackErrorReason::OriginalUnavailable {
            track: "Track One".to_string(),
            computer,
            problem,
        };
        let name = computer_name(&household.computer).await;

        household.music.rename(TRACKS[0], "elsewhere.flac");
        assert_eq!(
            why_it_stops(&laptop, track).await,
            stopped(coven::OriginalProblem::Missing, name.clone())
        );
        household.music.write(TRACKS[0], "another file");
        household.computer.device.library.store().check_originals().await.unwrap();
        assert_eq!(
            why_it_stops(&laptop, track).await,
            stopped(coven::OriginalProblem::Changed, name)
        );
        household.music.remove(TRACKS[0]);
        household.music.rename("elsewhere.flac", TRACKS[0]);
        plays(&laptop, track).await;
        laptop.close().await;
        household.computer.close().await;
    });
}
