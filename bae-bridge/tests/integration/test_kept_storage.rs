//! What the apps show and offer of each release in a library that a computer
//! keeps: on that computer, and on a device that reaches it over this machine's
//! loopback (§4.2, §4.3).

use bae_app_base::test_libraries::kept_computer::{KeepingComputer, KeptDevice, NewDevice};
use bae_app_base::test_libraries::on_app_runtime;
use bae_bridge_shared::{
    BridgeAwaitedOriginal, BridgeOriginalProblem, BridgeOtherDevice, BridgeReleaseStorageAction,
    BridgeSortDirection, BridgeStorageRowStatus, BridgeUnavailableOriginals,
};
use bae_bridge_transfers::{
    BridgeDownloadState, BridgeStorageFilter, BridgeStorageRow, BridgeStorageSort,
    BridgeStorageSortField, TransfersServices,
};
use bae_diagnostics::UiErrorCategory;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// The app's services over the library on `device`.
async fn services(device: &KeptDevice) -> TransfersServices {
    bae_bridge::test_services::start_transfers_services(&device.library).await.unwrap()
}

/// Add a release whose one file is `name` in `music`.
async fn add(device: &KeptDevice, music: &TestFolder, name: &str) -> String {
    let files: [(&str, &[u8]); 1] = [(name, name.as_bytes())];
    crate::create_local_release(device.library.manager(), music, music.path(), &files).await.0
}

/// The Storage Manager's rows by the Storage column, ascending, once `wanted`
/// accepts them.
async fn rows(
    services: &TransfersServices,
    wanted: impl Fn(&[BridgeStorageRow]) -> bool,
) -> Vec<BridgeStorageRow> {
    rows_under(BridgeStorageFilter::All, services, wanted).await
}

/// `rows` under `filter`.
async fn rows_under(
    filter: BridgeStorageFilter,
    services: &TransfersServices,
    wanted: impl Fn(&[BridgeStorageRow]) -> bool,
) -> Vec<BridgeStorageRow> {
    let sort = BridgeStorageSort {
        field: BridgeStorageSortField::Storage,
        direction: BridgeSortDirection::Ascending,
    };
    let list = crate::storage_list::storage_top(services, &sort, filter, 50);
    let reached = async {
        loop {
            let value = list.next().await.expect("the rows read");
            let rows = crate::storage_list::storage_rows(&value);
            if wanted(rows) {
                return rows.to_vec();
            }
        }
    };
    tokio::time::timeout(HANG_GUARD, reached).await.expect("the list shows what the test waits for")
}

/// What the row of `release` shows, once it is one that `wanted` accepts.
async fn status(
    services: &TransfersServices,
    release: &str,
    wanted: impl Fn(&BridgeStorageRowStatus) -> bool,
) -> BridgeStorageRowStatus {
    let shown = |rows: &[BridgeStorageRow]| {
        rows.iter().find(|row| row.release.id == release).map(|row| row.status.clone())
    };
    let rows = rows(services, |rows| shown(rows).is_some_and(|status| wanted(&status))).await;
    shown(&rows).unwrap()
}

/// The state of each entry of the download queue, in order.
async fn downloads(services: &TransfersServices) -> Vec<(String, BridgeDownloadState)> {
    let window = services.subscribe_download_window(bae_store::ListWindow::top(50));
    let value = window.next().await.expect("the queue reads");
    let bae_bridge_transfers::lists::ListRows::Downloads { rows } = value.rows else {
        panic!("the download queue's window holds its entries")
    };
    rows.into_iter().map(|entry| (entry.release_id, entry.state)).collect()
}

fn here(problem: BridgeOriginalProblem, file_name: &str) -> BridgeStorageRowStatus {
    BridgeStorageRowStatus::OnThisComputer {
        unavailable: Some(BridgeUnavailableOriginals {
            problem,
            file_name: file_name.to_string(),
            files: 1,
        }),
    }
}

const HERE: BridgeStorageRowStatus = BridgeStorageRowStatus::OnThisComputer { unavailable: None };

/// The person moves one original away and edits another while the app is
/// closed. Their releases come first in the list, each with its reason. Once
/// the files are back as they were and the app comes to the front, each release
/// is on this computer again.
#[test]
fn a_release_with_a_missing_or_changed_original_shows_it_first() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let music = TestFolder::new();
        let whole = add(&computer.device, &music, "whole.flac").await;
        let missing = add(&computer.device, &music, "missing.flac").await;
        let changed = add(&computer.device, &music, "changed.flac").await;
        let services_before = services(&computer.device).await;
        rows(&services_before, |rows| rows.len() == 3 && rows.iter().all(|row| row.status == HERE))
            .await;
        drop(services_before);

        let closed = computer.closed().await;
        music.rename("missing.flac", "moved.flac");
        music.rename("changed.flac", "before.flac");
        music.write("changed.flac", "edited since");
        let computer = closed.opened().await;
        let app = services(&computer.device).await;
        let listed =
            rows(&app, |rows| rows.iter().filter(|row| row.status != HERE).count() == 2).await;
        let last = listed.last().unwrap();
        assert_eq!((&last.release.id, &last.status), (&whole, &HERE));
        let shown = |release: &str| {
            listed.iter().find(|row| row.release.id == release).unwrap().status.clone()
        };
        assert_eq!(shown(&missing), here(BridgeOriginalProblem::Missing, "missing.flac"));
        assert_eq!(shown(&changed), here(BridgeOriginalProblem::Changed, "changed.flac"));

        music.rename("moved.flac", "missing.flac");
        music.remove("changed.flac");
        music.rename("before.flac", "changed.flac");
        computer.device.comes_to_front();
        rows(&app, |rows| rows.iter().all(|row| row.status == HERE)).await;
        computer.close().await;
    });
}

/// The keeping computer has one state for each release, and another computer's
/// name for the one that it has not sent yet. Neither offers an action, and each
/// call that would change where a release's files are fails with the named error
/// and queues nothing.
#[test]
fn the_keeping_computer_refuses_each_storage_action() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let music = TestFolder::new();
        let own = add(&computer.device, &music, "own.flac").await;
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        let unsent = add(&laptop, &music, "unsent.flac").await;
        laptop.until_synced().await;
        computer.device.library.store().sync_now();

        let app = services(&computer.device).await;
        let name = laptop.library.membership().this_device_name().await.unwrap();
        let elsewhere =
            BridgeStorageRowStatus::OnOtherDevice { device: BridgeOtherDevice::Active { name } };
        assert_eq!(status(&app, &unsent, |_| true).await, elsewhere);
        for row in rows(&app, |rows| rows.len() == 2).await {
            assert_eq!(row.release.storage_actions, [], "{:?}", row.status);
        }

        let transfers = computer.device.library.transfers();
        let folder = TestFolder::new();
        for release in [&own, &unsent] {
            let releases = vec![release.clone()];
            let refusals = [
                transfers.upload_releases(&releases).await.map(drop),
                transfers.enqueue_pins(releases.clone()).await,
                transfers.unpin_releases(&releases).await.map(drop),
                transfers.move_releases_to_this_device(releases, folder.path()).await.map(drop),
            ];
            for refused in refusals {
                let error = refused.expect_err("the keeping computer refuses the action");
                assert_eq!(error.category(), UiErrorCategory::KeptByAComputer, "{error}");
            }
            assert_eq!(transfers.count_pending_uploads_for_release(release).await.unwrap(), 0);
        }
        assert_eq!(downloads(&app).await, []);
        laptop.close().await;
        computer.close().await;
    });
}

/// The Local filter keeps a release that another device alone has, which no
/// storage has, and the other filter keeps the rest.
#[test]
fn the_local_filter_keeps_a_release_that_another_device_alone_has() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let music = TestFolder::new();
        let own = add(&computer.device, &music, "own.flac").await;
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        let unsent = add(&laptop, &music, "unsent.flac").await;
        laptop.until_synced().await;
        computer.device.library.store().sync_now();

        let app = services(&computer.device).await;
        let local = rows_under(BridgeStorageFilter::Local, &app, |rows| !rows.is_empty()).await;
        let name = laptop.library.membership().this_device_name().await.unwrap();
        let elsewhere =
            BridgeStorageRowStatus::OnOtherDevice { device: BridgeOtherDevice::Active { name } };
        let shown = |rows: &[BridgeStorageRow]| {
            rows.iter().map(|row| (row.release.id.clone(), row.status.clone())).collect::<Vec<_>>()
        };
        assert_eq!(shown(&local), [(unsent, elsewhere)]);
        let rest = rows_under(BridgeStorageFilter::Remote, &app, |rows| !rows.is_empty()).await;
        assert_eq!(shown(&rest), [(own, HERE)]);
        laptop.close().await;
        computer.close().await;
    });
}

/// Another computer sends a release to the keeping one, which then has it. That
/// computer may pin it, and neither may move it to itself.
#[test]
fn a_release_that_a_computer_sent_stays_with_the_keeping_computer() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let music = TestFolder::new();
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        let sent = add(&laptop, &music, "sent.flac").await;
        laptop.library.transfers().upload_release(&sent).await.unwrap();

        let app = services(&laptop).await;
        status(&app, &sent, |status| *status == BridgeStorageRowStatus::InStorage).await;
        let keeper = services(&computer.device).await;
        computer.device.library.store().sync_now();
        status(&keeper, &sent, |status| *status == HERE).await;

        let listed = rows(&app, |rows| rows.len() == 1).await;
        assert_eq!(listed[0].release.storage_actions, [BridgeReleaseStorageAction::Pin]);
        let folder = TestFolder::new();
        let moved = laptop.library.transfers();
        let error = moved
            .move_releases_to_this_device(vec![sent.clone()], folder.path())
            .await
            .expect_err("no device moves a release out of the computer");
        assert_eq!(error.category(), UiErrorCategory::KeptByAComputer, "{error}");
        assert_eq!(downloads(&app).await, []);
        laptop.close().await;
        computer.close().await;
    });
}

/// The keeping computer can't find the original of the first of two pins. That
/// pin waits with its reason while the second one downloads, and still waits
/// when the library opens again. Once sync reaches the computer bae tries the
/// pin again, and finds another file in the original's place. The pin downloads
/// once the original is back and the app comes to the front.
#[test]
fn a_pin_waits_for_a_missing_original_and_lets_the_next_one_go_on() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        let music = TestFolder::new();
        let missing = add(&computer.device, &music, "missing.flac").await;
        let next = add(&computer.device, &music, "next.flac").await;
        computer.device.until_synced().await;
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        music.rename("missing.flac", "moved.flac");

        let pins = vec![missing.clone(), next.clone()];
        laptop.library.transfers().enqueue_pins(pins).await.unwrap();
        let app = services(&laptop).await;
        status(&app, &next, |status| *status == BridgeStorageRowStatus::Pinned).await;
        let name = computer.device.library.membership().this_device_name().await.unwrap();
        let unread = |problem| BridgeAwaitedOriginal {
            file_name: "missing.flac".to_string(),
            problem,
            computer: name.clone(),
        };
        let original = unread(BridgeOriginalProblem::Missing);
        let waiting = BridgeStorageRowStatus::WaitingToPin { original: original.clone() };
        status(&app, &missing, |status| *status == waiting).await;
        assert_eq!(
            downloads(&app).await,
            [(missing.clone(), BridgeDownloadState::Waiting { original })]
        );
        // What the computer's own row says, once the laptop has asked for the file.
        let keeper = services(&computer.device).await;
        let shown = here(BridgeOriginalProblem::Missing, "missing.flac");
        status(&keeper, &missing, |status| *status == shown).await;
        drop(app);

        let laptop = laptop.reopened().await;
        let app = services(&laptop).await;
        status(&app, &missing, |status| *status == waiting).await;
        music.write("missing.flac", "another file in its place");
        laptop.sync().await;
        let original = unread(BridgeOriginalProblem::Changed);
        let waiting = BridgeStorageRowStatus::WaitingToPin { original };
        status(&app, &missing, |status| *status == waiting).await;

        music.remove("missing.flac");
        music.rename("moved.flac", "missing.flac");
        laptop.comes_to_front();
        status(&app, &missing, |status| *status == BridgeStorageRowStatus::Pinned).await;
        assert_eq!(downloads(&app).await, []);
        laptop.close().await;
        computer.close().await;
    });
}
