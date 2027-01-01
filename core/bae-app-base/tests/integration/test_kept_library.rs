//! A library that one computer keeps, and its other devices, over real
//! connections on this machine's loopback (§6.5).

use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::kept_computer::{KeepingComputer, KeptDevice, NewDevice};
use bae_app_base::test_libraries::{loaded, on_app_runtime, start_capture_playback};
use bae_app_base::BootstrapStatus;
use bae_catalogs::providers::Providers;
use bae_diagnostics::Diagnostics;
use bae_own_computer::test_fixtures::{served_at, Finds};
use bae_own_computer::LocalNetwork;
use bae_store::test_devices::SYNC_OFTEN;
use bae_transfers::QueueWait;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use bae_util::test_ports::ReservedPort;
use coven::Clock;
use std::sync::Arc;

mod album_files;

const TRACKS: [&str; 2] = ["01 Test Track 1.flac", "02 Test Track 2.flac"];
/// The title that each file's own tags give it, in the order of [`TRACKS`].
const TAGGED_TITLES: [&str; 2] = ["Tagged One", "Tagged Two"];

/// The library on the computer that keeps it, with an album that was imported
/// before the computer came to keep the library.
pub(super) struct Household {
    pub(super) computer: KeepingComputer,
    release: String,
    pub(super) first_track: String,
    /// The person's own folder, which the computer serves the audio from.
    music: TestFolder,
}

impl Household {
    async fn new() -> Self {
        Self::on(KeepingComputer::before_setup).await
    }

    /// [`Self::new`] on the computer that `before_setup` makes, whose library asks
    /// the catalogs it is given.
    pub(super) async fn on(before_setup: impl AsyncFnOnce(Providers) -> KeepingComputer) -> Self {
        Self::set_up(bae_preferences::ImportDestination::default(), before_setup).await
    }

    /// The library of a person who had chosen `destination` for imports before
    /// the computer came to keep the library.
    async fn importing_to(destination: bae_preferences::ImportDestination) -> Self {
        Self::set_up(destination, KeepingComputer::before_setup).await
    }

    async fn set_up(
        destination: bae_preferences::ImportDestination,
        before_setup: impl AsyncFnOnce(Providers) -> KeepingComputer,
    ) -> Self {
        let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
        let listed =
            fakes.seed_discogs_test_release(bae_catalogs::test_releases::discogs_test_release(
                "kept-library",
                "Harbor Lights",
                &[("Track One", "0:10"), ("Track Two", "0:10")],
            ));
        let computer = before_setup(fakes.providers()).await;
        let music = TestFolder::new();
        for (name, title) in TRACKS.into_iter().zip(TAGGED_TITLES) {
            music.write(name, bae_import::test_fixtures::tagged_flac_bytes(title));
        }
        let library = &computer.device.library;
        library.preferences().set_import_destination(destination).await.unwrap();
        let release = library.import_folder(music.path(), listed).await;
        let tracks = library.records().get_tracks_for_release(&release).await.unwrap();
        let first_track = tracks[0].id.clone();
        computer.keep().await;
        Self { computer, release, first_track, music }
    }

    /// Another of the person's devices, restored from the library's code.
    async fn other_device(&self) -> KeptDevice {
        NewDevice::new().restored(&self.computer.restore_code().await).await
    }
}

/// Play `track` on `device` until its audio plays.
pub(super) async fn plays(device: &KeptDevice, track: &str) {
    let (playback, _capture) = start_capture_playback(&device.library).await;
    let mut progress = playback.subscribe_progress();
    device.library.play_track(&playback, track).await;
    bae_playback::test_capture::wait_until_playing(&mut progress, track).await;
    playback.shutdown().await;
}

/// What holds `device`'s download queue, once it is `wanted`.
async fn download_wait(device: &KeptDevice, wanted: Option<&QueueWait>) {
    let mut wait = bae_transfers::queue_counts::subscribe_download_wait(device.library.store());
    query_matching(&mut wait, |now| now.as_ref() == wanted).await;
}

/// Wait until `device`'s download queue holds no entry, and check that the
/// release is pinned.
async fn pinned(device: &KeptDevice, release: &str) {
    let mut queue = device.library.transfers().subscribe_download_snapshot();
    query_matching(&mut queue, |queue| queue.rows.is_empty()).await;
    assert!(bae_app_base::test_libraries::all_files_kept(device.library.manager(), release).await);
}

/// What the files of `release` say about its tracks, as the release editor on
/// `device` reads them.
async fn file_tags(
    device: &KeptDevice,
    import: &bae_import::ImportServiceHandle,
    release: &str,
) -> Result<bae_import::LibraryDraft, bae_import::ImportError> {
    let form = device.library.release_editor().open_release_edit(release).await.unwrap();
    import.release_file_tag_values(&form).await
}

/// `error` says that the original of the release file `name` is not there.
fn assert_original_missing(error: &bae_import::ImportError, name: &str) {
    let problem = coven::OriginalProblem::Missing;
    assert!(
        matches!(
            error,
            bae_import::ImportError::FileRead { name: failed, error }
                if failed == name && matches!(
                    **error,
                    coven::FileReadError::OriginalUnavailable { problem: found, .. }
                        if found == problem
                )
        ),
        "{error:?}"
    );
    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::Original(problem))
    );
}

async fn computer_name(computer: &KeepingComputer) -> String {
    computer.device.library.membership().this_device_name().await.unwrap()
}

/// `laptop` with the library of `computer`, which pairs with the code that the
/// computer shows.
pub(super) async fn paired(computer: &KeptDevice, laptop: NewDevice) -> KeptDevice {
    let adding = computer.library.membership().add_device().await.unwrap();
    let control = bae_app_base::JoinControl::checking_often();
    let diagnostics = Diagnostics::noop();
    let pairing = bae_app_base::join_with_pairing(
        laptop.builder(),
        &adding.qr_text,
        None,
        "Laptop",
        laptop.clock(),
        |_| {},
        &control,
        &diagnostics,
    );
    let approving = async {
        let mut status = computer.library.membership().follow_add_device(adding.id);
        let status = query_matching(&mut status, |status| {
            matches!(status, Some(coven::AddDeviceStatus::Waiting { request: Some(_) }))
        })
        .await;
        let Some(coven::AddDeviceStatus::Waiting { request: Some(request) }) = status else {
            unreachable!("the status matched a waiting request")
        };
        computer.library.membership().approve_add_device(&request).await.unwrap();
    };
    let (paired, ()) = tokio::join!(Box::pin(pairing), approving);
    let handle = paired.unwrap().expect("the approved request lets the laptop in");
    laptop.opened(handle).await
}

/// Ana's laptop pairs with the code her computer shows, and plays an album
/// that the computer serves from her own music folder.
#[test]
fn a_paired_device_plays_an_album_from_the_keeping_computer() {
    on_app_runtime(async {
        let household = Household::new().await;
        let computer = &household.computer.device;
        let _often = computer.library.store().sync_often(SYNC_OFTEN);
        let laptop = paired(computer, NewDevice::new()).await;

        plays(&laptop, &household.first_track).await;

        laptop.close().await;
        household.computer.close().await;
        assert!(household.music.exists(TRACKS[0]), "the person's own file stays");
    });
}

/// The keeping computer closes the library while another device has a pin in
/// its queue. The pin waits in its place, with the computer's name as why, and
/// goes on by itself once the library is open again.
#[test]
fn a_pin_waits_while_the_computer_is_away_and_goes_on_when_it_is_back() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let name = computer_name(&household.computer).await;
        let closed = household.computer.closed().await;

        let pins = laptop.library.transfers();
        pins.enqueue_pins(vec![household.release.clone()]).await.unwrap();
        download_wait(&laptop, Some(&QueueWait::Computer(name))).await;
        let mut queue = pins.subscribe_download_snapshot();
        query_matching(&mut queue, |queue| {
            matches!(
                queue.rows.as_slice(),
                [row] if matches!(row.op.state, bae_transfers::DownloadPhase::Queued)
            )
        })
        .await;

        let computer = closed.opened().await;
        // The app comes to the front on the laptop.
        laptop.library.store().computer_needed();
        pinned(&laptop, &household.release).await;
        download_wait(&laptop, None).await;

        laptop.close().await;
        computer.close().await;
    });
}

/// The computer stops serving while it sends a pin's files to another device.
/// The pin goes back to its place in the queue, where it waits for the
/// computer, and goes on once the library is open again.
#[test]
fn a_pin_that_loses_the_computer_while_it_downloads_goes_on_when_it_is_back() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let name = computer_name(&household.computer).await;
        // The computer can open none of the files that the laptop asks for.
        let files = household.computer.device.library.files().clone();
        let places = files.lease(files.size()).await.unwrap();
        let asked = files.watch().lease_waits_from_now(1);

        let pins = laptop.library.transfers();
        pins.enqueue_pins(vec![household.release.clone()]).await.unwrap();
        let mut queue = pins.subscribe_download_snapshot();
        query_matching(&mut queue, |queue| {
            matches!(
                queue.rows.as_slice(),
                [row] if matches!(row.op.state, bae_transfers::DownloadPhase::Active { .. })
            )
        })
        .await;
        asked.await;
        household.computer.keeping.shutdown().await;
        drop(places);
        let closed = household.computer.closed().await;

        download_wait(&laptop, Some(&QueueWait::Computer(name))).await;
        query_matching(&mut queue, |queue| {
            matches!(
                queue.rows.as_slice(),
                [row] if matches!(row.op.state, bae_transfers::DownloadPhase::Queued)
            )
        })
        .await;

        let computer = closed.opened().await;
        laptop.library.store().computer_needed();
        pinned(&laptop, &household.release).await;
        laptop.close().await;
        computer.close().await;
    });
}

/// Ana plays a track that only the computer has while it is away. After a
/// minute without audio the track stays paused, and the reason names the
/// computer.
#[test]
fn a_play_that_gets_no_answer_names_the_computer() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let name = computer_name(&household.computer).await;
        let computer = household.computer.closed().await;
        laptop.library.store().sync_now();
        laptop
            .until_state(|state| matches!(state, coven::SyncState::ComputerNotReached { .. }))
            .await;

        let clock = Arc::new(coven::FixedClock::new(coven::SystemClock.now()));
        let (output, _capture, _audio_clock) = bae_playback::test_capture::manual_capture_device();
        let playback = laptop
            .library
            .start_playback_trying_on(
                Arc::new(coven::SystemClock),
                output,
                Arc::new(bae_playback::WallPlaybackClock::new(clock.clone())),
                1024 * 1024,
            )
            .await;
        let mut progress = playback.subscribe_progress();
        laptop.library.play_track(&playback, &household.first_track).await;
        // Playback counts a minute once the track waits on storage.
        let minute = std::time::Duration::from_secs(60);
        let counted = async {
            let mut seen = 0;
            loop {
                let (begun, ends) = clock.sleep_begun_after(seen).await;
                if ends == clock.elapsed() + minute {
                    return;
                }
                seen = begun;
            }
        };
        tokio::time::timeout(HANG_GUARD, counted).await.expect("the track waits on storage");
        clock.advance(minute);
        let reason =
            bae_util::test_channels::next_matching(
                &mut progress,
                HANG_GUARD,
                |event| match event {
                    bae_playback::PlaybackProgress::StaysPaused { reason } => Some(reason),
                    _ => None,
                },
            )
            .await
            .expect("the person reads why the track paused");
        assert_eq!(
            reason,
            bae_playback::PlaybackErrorReason::ComputerNotReached { computer: name }
        );

        playback.shutdown().await;
        laptop.close().await;
        drop(computer);
    });
}

/// The person sets up the library again on the computer that keeps it: the
/// device is a new one, and the library is served where it was.
#[test]
fn a_reset_on_the_keeping_computer_keeps_how_it_serves() {
    on_app_runtime(async {
        let household = Household::new().await;
        household.computer.keeping.set_external("music.example.com").await.unwrap();
        let laptop = household.other_device().await;
        let closed = household.computer.closed().await;
        let before = closed.serving_preferences();

        let closed = closed.reset().await;
        assert_eq!(closed.serving_preferences(), before);

        let computer = closed.opened().await;
        laptop.library.store().computer_needed();
        laptop.until_synced().await;
        plays(&laptop, &household.first_track).await;
        laptop.close().await;
        computer.close().await;
    });
}

/// After a reset the computer has no recorded path for the files from before,
/// and the release editor reads their tags from them all the same. A file that
/// left the person's folder fails with why.
#[test]
fn the_files_tags_read_after_a_reset_on_the_keeping_computer() {
    on_app_runtime(async {
        let Household { computer, release, music, .. } = Household::new().await;
        let import = computer.device.library.start_discogs_import().await;
        let before = file_tags(&computer.device, &import, &release).await.unwrap();
        let titles: Vec<_> = before.tracks.iter().map(|track| track.edit.title.as_str()).collect();
        assert_eq!(titles, TAGGED_TITLES);
        drop(import);

        let computer = computer.closed().await.reset().await.opened().await;
        let library = &computer.device.library;
        let originals = library.records().release_audio_and_sheet_originals(&release).await;
        let originals: Vec<_> = originals.unwrap().into_iter().map(|(_, at)| at).collect();
        assert_eq!(
            originals,
            [bae_records::ReleaseOriginal::Kept, bae_records::ReleaseOriginal::Kept]
        );
        let import = library.start_discogs_import().await;
        assert_eq!(file_tags(&computer.device, &import, &release).await.unwrap(), before);

        music.remove(TRACKS[0]);
        let error =
            file_tags(&computer.device, &import, &release).await.expect_err("the original is gone");
        assert_original_missing(&error, TRACKS[0]);

        drop(import);
        computer.close().await;
    });
}

/// A CUE sheet is read from the person's folder after a reset as the audio is,
/// and one that left the folder fails with why.
#[test]
fn a_cue_sheet_that_left_the_folder_after_a_reset_fails_with_why() {
    on_app_runtime(async {
        let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
        let listed =
            fakes.seed_discogs_test_release(bae_catalogs::test_releases::discogs_test_release(
                "kept-cue-image",
                "Harbor Nights",
                &[("Track One", "0:10"), ("Track Two", "0:10"), ("Track Three", "0:10")],
            ));
        let computer = KeepingComputer::before_setup(fakes.providers()).await;
        let music = TestFolder::new();
        for name in ["Test Album.flac", "Test Album.cue"] {
            music.copy_fixture(bae_audio::test_fixtures::cue_flac_dir().join(name), name);
        }
        let release = computer.device.library.import_folder(music.path(), listed).await;
        computer.keep().await;

        let computer = computer.closed().await.reset().await.opened().await;
        let import = computer.device.library.start_discogs_import().await;
        file_tags(&computer.device, &import, &release).await.expect("the sheet and image read");

        music.remove("Test Album.cue");
        let error =
            file_tags(&computer.device, &import, &release).await.expect_err("the sheet is gone");
        assert_original_missing(&error, "Test Album.cue");

        drop(import);
        computer.close().await;
    });
}

/// A device that does not keep the library has the files in neither way.
#[test]
fn another_device_reads_no_tags_of_a_file_it_lacks() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let import = laptop.library.start_discogs_import().await;

        let error = file_tags(&laptop, &import, &household.release)
            .await
            .expect_err("the laptop has no file");

        assert!(
            matches!(
                &error,
                bae_import::ImportError::FileNotOnThisDevice { name } if name == TRACKS[0]
            ),
            "{error:?}"
        );
        drop(import);
        laptop.close().await;
        household.computer.close().await;
    });
}

/// The code was made before the computer moved to another port. The device
/// finds the computer on the local network and restores the library from it.
#[test]
fn a_restore_with_a_dead_address_reaches_the_computer_it_finds() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let code = computer.restore_code().await;
        let port = ReservedPort::reserve();
        computer.keeping.set_port(port.number()).await.unwrap();
        let address = served_at(&computer.keeping, port.number()).await;

        let phone = NewDevice::new();
        let error = phone.restore(&code, None).await.map(drop).expect_err("no address answers");
        assert_eq!(
            error.category(),
            bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::ComputerNotReached)
        );
        let found = Finds(address);
        let handle = phone.restore(&code, Some(Arc::new(found))).await.unwrap();
        phone.opened(handle).await.close().await;
        computer.close().await;
    });
}

/// Rowan's request waits for its answer while the computer closes the library
/// and opens it again. The phone says that the computer does not answer. It
/// tries again as the app comes to the front, and the approval lets Rowan in.
#[test]
fn a_join_goes_on_when_the_computer_comes_back() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let code = computer.invite(coven::MemberRole::Member).await;
        let phone = NewDevice::new();
        let (told, mut tells) =
            tokio::sync::watch::channel(BootstrapStatus::Coven(coven::BootstrapStatus::Connecting));
        let local_network = LocalNetwork::empty(Diagnostics::noop());
        let joining = phone.join(&code, local_network.clone(), |status| {
            told.send_replace(status);
        });
        let approving = async {
            tells
                .wait_for(|status| {
                    matches!(
                        status,
                        BootstrapStatus::Coven(coven::BootstrapStatus::WaitingForApproval { .. })
                    )
                })
                .await
                .unwrap();
            let closed = computer.closed().await;
            tells
                .wait_for(|status| {
                    matches!(
                        status,
                        BootstrapStatus::Unanswered(
                            coven::BootstrapStatus::WaitingForApproval { .. }
                        )
                    )
                })
                .await
                .unwrap();
            let computer = closed.opened().await;
            local_network.came_to_front();
            computer.approve().await;
            computer
        };
        let both = async { tokio::join!(Box::pin(joining), approving) };
        let (joined, computer) =
            tokio::time::timeout(2 * HANG_GUARD, both).await.expect("the join goes on");
        let phone = phone.opened(loaded(joined.unwrap().unwrap())).await;
        phone.close().await;
        computer.close().await;
    });
}

/// A phone in the edition with no provider sign-ins reads each kind of code
/// that the keeping computer makes.
#[test]
fn a_phone_reads_each_code_of_a_library_that_a_computer_keeps() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let _often = computer.device.library.store().sync_often(SYNC_OFTEN);
        let restore = computer.restore_code().await;
        let adding = computer.device.library.membership().add_device().await.unwrap();
        let invite = computer.invite(coven::MemberRole::Member).await;

        let usable = [coven::CloudProvider::S3, coven::CloudProvider::OwnComputer];
        let read = |code: &str| bae_app_base::sync::decode_code_info(code, &usable).unwrap();
        for (kind, info) in [
            ("restore", read(&restore)),
            ("pairing", read(&adding.qr_text)),
            ("invite", read(&invite)),
        ] {
            let read_as = match info {
                coven::CodeInfo::Restore(_) => "restore",
                coven::CodeInfo::Pairing(_) => "pairing",
                coven::CodeInfo::Invite(_) => "invite",
            };
            assert_eq!(read_as, kind);
            let metadata = info.metadata();
            assert_eq!(metadata.cloud_provider, coven::CloudProvider::OwnComputer);
        }
        computer.close().await;
    });
}

/// The person removes the library from a device while the computer that keeps
/// it is off. The device leaves without telling it, and stays in the device
/// list until someone removes it there.
#[test]
fn a_removal_leaves_without_the_computer() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let closed = household.computer.closed().await;
        laptop.library.store().sync_now();
        laptop
            .until_state(|state| matches!(state, coven::SyncState::ComputerNotReached { .. }))
            .await;

        let removing = laptop.library.manager().remove_library(laptop.installation(), &|_| ());
        tokio::time::timeout(2 * HANG_GUARD, removing)
            .await
            .expect("the removal waits for no computer")
            .unwrap();
        assert!(laptop.installation().stores().await.unwrap().is_empty());

        let computer = closed.opened().await;
        let devices = computer.device.library.membership().registered_devices().await.unwrap();
        assert_eq!(devices.len(), 2, "{devices:?}");
        computer.close().await;
    });
}

/// Before a removal from a closed library the person hears that the computer
/// does not answer, and beside it whether the device has unsent changes.
#[test]
fn a_closed_library_says_that_its_computer_does_not_answer() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let laptop = laptop.closed().await;
        let before = laptop.before_removal().await;
        assert!(before.unsent.is_empty(), "{before:?}");
        assert_eq!(before.computer_away, None);

        let name = computer_name(&household.computer).await;
        let _closed = household.computer.closed().await;
        let laptop = laptop.opened().await;
        laptop.library.manager().attach_and_start_sync().await.unwrap();
        laptop
            .until_state(|state| matches!(state, coven::SyncState::ComputerNotReached { .. }))
            .await;
        let laptop = laptop.closed().await;
        let before = laptop.before_removal().await;
        assert!(before.unsent.is_empty(), "{before:?}");
        assert_eq!(before.computer_away.as_ref(), Some(&name));

        let laptop = laptop.opened().await;
        let album = bae_app_base::test_libraries::test_album();
        laptop.library.records().insert_album(&album).await.unwrap();
        let before = laptop.closed().await.before_removal().await;
        assert!(!before.unsent.is_empty(), "{before:?}");
        assert_eq!(before.computer_away, Some(name));
    });
}

/// Sync on the device last heard that the computer does not answer, and the
/// computer is back by the time the person removes the library. The device tells
/// it, and is gone from the library's device list.
#[test]
fn a_removal_tells_a_computer_that_is_back() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let closed = household.computer.closed().await;
        laptop.library.store().sync_now();
        laptop
            .until_state(|state| matches!(state, coven::SyncState::ComputerNotReached { .. }))
            .await;
        let computer = closed.opened().await;

        let removing = laptop.library.manager().remove_library(laptop.installation(), &|_| ());
        tokio::time::timeout(2 * HANG_GUARD, removing).await.expect("the removal ends").unwrap();
        assert!(laptop.installation().stores().await.unwrap().is_empty());

        let pass = computer.device.library.store().retry_now().await.unwrap().await;
        assert!(matches!(pass, coven::RetryOutcome::Synced { .. }), "{pass:?}");
        let devices = computer.device.library.membership().registered_devices().await.unwrap();
        assert!(matches!(devices.as_slice(), [device] if device.is_self), "{devices:?}");
        computer.close().await;
    });
}

/// The libraries whose saved restore codes `installation`'s keychain has.
async fn saved_codes(installation: &coven::Coven) -> Vec<coven::StoreId> {
    let saved = installation.saved_restore_codes().await.unwrap();
    saved.iter().map(coven::SavedRestoreEntry::store_id).collect()
}

/// The code restores nothing once the shared copy is gone, so deleting the
/// library on the computer that keeps it deletes the saved code. A keychain
/// that refuses leaves the removal to finish later, when the code goes.
/// Removing the library from another device keeps that device's saved code.
#[test]
fn deleting_on_the_keeping_computer_deletes_the_saved_code() {
    on_app_runtime(async {
        let household = Household::new().await;
        let laptop = household.other_device().await;
        let computer = household.computer;
        let id = computer.device.library.store().store_id();
        assert_eq!(saved_codes(computer.device.installation()).await, [id]);

        let removed = laptop.library.manager().remove_library(laptop.installation(), &|_| ()).await;
        removed.unwrap();
        assert_eq!(saved_codes(laptop.installation()).await, [id]);

        computer.keeping.shutdown().await;
        let installation = computer.device.installation();
        installation.refuse_person_entry_operations(true);
        let error = computer
            .device
            .library
            .manager()
            .remove_library(installation, &|_| ())
            .await
            .expect_err("the keychain refuses to delete the code");
        installation.refuse_person_entry_operations(false);
        assert!(
            matches!(
                error,
                bae_app_base::LibraryRemovalError::Unfinished(
                    bae_app_base::LibraryError::SavedRestoreCode(_)
                )
            ),
            "{error:?}"
        );
        let app_dir = computer.device.app_dir();
        assert!(app_dir.has_removal_record(id));
        assert!(installation.stores().await.unwrap().is_empty());
        assert_eq!(saved_codes(installation).await, [id]);

        bae_app_base::finish_removals(&app_dir, installation, &Diagnostics::noop(), &|_, _| ())
            .await
            .unwrap();
        assert!(!app_dir.has_removal_record(id));
        assert!(saved_codes(installation).await.is_empty());
    });
}

/// Deleting the library on the computer that keeps it stops as the shared copy
/// goes. The library is listed as one whose deletion did not finish, and
/// finishing it takes the rest of the shared copy and leaves the person's own
/// files.
#[cfg(unix)]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the test makes the shared copy refuse its deletion, and looks for what the deletion left"
)]
fn a_delete_on_the_keeping_computer_finishes_after_it_stopped() {
    use std::os::unix::fs::PermissionsExt;
    on_app_runtime(async {
        let Household { computer, music, .. } = Household::new().await;
        let id = computer.device.library.store().store_id();
        let app_dir = computer.device.app_dir();
        let copy = app_dir.coven_app_dir().join("stores").join(id.to_string()).join("storage");
        let allow = |mode| {
            std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        computer.keeping.shutdown().await;
        let installation = computer.device.installation();
        allow(0o555);
        let error = computer
            .device
            .library
            .manager()
            .remove_library(installation, &|_| ())
            .await
            .expect_err("the shared copy can't be deleted");
        assert!(
            matches!(
                &error,
                bae_app_base::LibraryRemovalError::Deleting(store)
                    if matches!(**store, coven::StoreDeletionError::File(_))
            ),
            "{error:?}"
        );
        assert!(app_dir.has_removal_record(id));

        let deleting = app_dir
            .coven_app_dir()
            .join("stores")
            .join(format!(".coven-delete-{id}"))
            .join("storage");
        std::fs::set_permissions(&deleting, std::fs::Permissions::from_mode(0o755)).unwrap();
        bae_app_base::finish_removals(&app_dir, installation, &Diagnostics::noop(), &|_, _| ())
            .await
            .unwrap();
        assert!(!app_dir.has_removal_record(id));
        let listed = app_dir
            .discover_libraries(installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap();
        assert!(listed.libraries.is_empty(), "{:?}", listed.libraries);
        assert!(!deleting.exists());
        assert!(!copy.exists());
        assert!(!app_dir.serving_preferences(&id.to_string()).exists());
        assert!(music.exists(TRACKS[0]), "the person's own file stays");
    });
}
