//! The storage list's facts: the actions each release offers, where its files
//! are, and the queued counts each release's storage row keeps.

use super::*;
use crate::manager::listed_releases_tests::{listed_release, listed_releases};
use crate::manager::tests::*;
use bae_views::fragments::StoragePlace;

// The queued count and first queued place `release_storage` keeps per
// release, and the queued count `release_listing` copies, against those
// probed from coven's `coven_uploads` file by file, through random library
// writes and uploads: moving releases to the cloud, completing and cancelling
// uploads, retiring one by deleting its file's row, a file moving between
// releases, covers queued beside them, and deletes.

/// Each release whose storage row's queued count or first place differs
/// from the ones probed from its files in coven's queue, or that has no
/// storage row, and each whose listing row is missing or holds a queued
/// count other than its storage row's: none when the triggers kept up.
async fn queue_storage_disagreements(manager: &LibraryManager) -> Vec<String> {
    manager
        .store
        .read_rows(crate::manager::storage::QueueDisagreementsParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.disagreement)
        .collect()
}

/// The releases with files in coven's queue, in the order their first files
/// wait, probed file by file.
async fn probed_uploading_releases(manager: &LibraryManager) -> Vec<String> {
    manager
        .store
        .read_rows(crate::manager::storage::ProbedUploadingReleasesParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.release_id)
        .collect()
}

/// Random writes against the probe: after each, every release's queued
/// count and first place in its storage row, and the queued count its
/// listing row copies, are the probed ones, and so are the releases
/// uploading, in the order read from them.
#[tokio::test]
async fn the_listed_queue_counts_follow_every_upload_and_file_write() {
    use rand::{Rng, SeedableRng};
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let mut rng = rand::rngs::StdRng::seed_from_u64(0x9e7e);
    let mut releases: Vec<HarnessRelease> = Vec::new();
    let mut ran: std::collections::BTreeMap<&'static str, usize> =
        std::collections::BTreeMap::new();
    let mut most_uploading = 0usize;
    for step in 0..40 {
        let pick = |rng: &mut rand::rngs::StdRng, releases: &[HarnessRelease], stage| {
            let matching: Vec<usize> =
                (0..releases.len()).filter(|&index| releases[index].stage == stage).collect();
            (!matching.is_empty()).then(|| matching[rng.random_range(0..matching.len())])
        };
        let op = match rng.random_range(0..8) {
            0 | 1 if releases.len() < 6 => {
                let files: Vec<(String, Vec<u8>)> = (0..rng.random_range(1..=3))
                    .map(|index| (format!("{index}.flac"), format!("{step}-{index}").into_bytes()))
                    .collect();
                let files: Vec<(&str, &[u8])> =
                    files.iter().map(|(name, bytes)| (name.as_str(), bytes.as_slice())).collect();
                let release = insert_local_release_with_files(
                    &manager.records,
                    &temp_dir,
                    format!("release-{step}"),
                    &format!("Album Title {step}"),
                    &files,
                )
                .await;
                releases.push(HarnessRelease { id: release.id, stage: HarnessStage::Local });
                "add release"
            }
            2 | 3 => {
                let Some(index) = pick(&mut rng, &releases, HarnessStage::Local) else {
                    continue;
                };
                transfers.upload_release(&releases[index].id).await.unwrap();
                releases[index].stage = HarnessStage::Attached;
                "attach"
            }
            4 => {
                if !releases.iter().any(|release| release.stage == HarnessStage::Attached) {
                    continue;
                }
                transfers.drain_uploads_expecting_work().await.unwrap();
                for release in &mut releases {
                    if release.stage == HarnessStage::Attached {
                        release.stage = HarnessStage::Remote;
                    }
                }
                "complete uploads"
            }
            5 => {
                let Some(index) = pick(&mut rng, &releases, HarnessStage::Attached) else {
                    continue;
                };
                transfers.cancel_release_upload(&releases[index].id).await.unwrap();
                releases[index].stage = HarnessStage::Local;
                "cancel upload"
            }
            6 => {
                if releases.is_empty() {
                    continue;
                }
                let index = rng.random_range(0..releases.len());
                store_test_cover(manager, &releases[index].id, format!("cover {step}").as_bytes())
                    .await;
                "queue cover"
            }
            7 if !releases.is_empty() => {
                let index = rng.random_range(0..releases.len());
                let release = releases.remove(index);
                manager.delete_release(&release.id).await.unwrap();
                "delete release"
            }
            _ => continue,
        };
        *ran.entry(op).or_default() += 1;

        assert_eq!(
            queue_storage_disagreements(manager).await,
            Vec::<String>::new(),
            "after step {step}, {op}"
        );
        let probed = probed_uploading_releases(manager).await;
        most_uploading = most_uploading.max(probed.len());
        assert_eq!(
            manager.records.uploading_releases().await.unwrap(),
            probed,
            "the releases uploading after step {step}, {op}"
        );
    }
    for op in [
        "add release",
        "attach",
        "complete uploads",
        "cancel upload",
        "queue cover",
        "delete release",
    ] {
        assert!(ran.contains_key(op), "the walk never ran {op}: {ran:?}");
    }
    assert!(most_uploading > 1, "never more than one release uploading");
}

/// Each release lists the storage actions its state offers — pinned offers
/// unpin and moving to this device, cloud-only offers pin and moving to this
/// device, local offers upload. With storage set up every remote/local
/// transition is open.
#[tokio::test]
async fn listed_releases_offer_state_appropriate_actions() {
    use bae_types::release_storage::ReleaseStorageAction::{MoveToThisDevice, Pin, Unpin, Upload};

    let (test, temp_dir) = setup_test_manager().await;

    let manager = test.library.manager();
    connect_test_cloud_uploading(&test).await;

    // Pinned: made Remote with pin, so its file lands in coven's offline cache.
    let pinned = upload_release_unpaused(manager, &temp_dir, "pinned", "Pinned Album", true).await;
    // Cloud-only: made Remote without pin, so its file is evictable, not pinned.
    let cloud_only =
        upload_release_unpaused(manager, &temp_dir, "cloud", "Cloud Album", false).await;

    // Local: not remote, files at a local path.
    let mut local_album = create_test_album();
    local_album.title = "Local Album".to_string();
    let local = create_test_release(&local_album.id);
    manager.records.insert_album(&local_album).await.unwrap();
    insert_release(manager, &local).await;

    let actions: std::collections::HashMap<_, _> = listed_releases(manager)
        .await
        .into_iter()
        .map(|release| (release.id, release.actions.offered.list()))
        .collect();

    assert_eq!(actions[&pinned], vec![Unpin, MoveToThisDevice]);
    assert_eq!(actions[&cloud_only], vec![Pin, MoveToThisDevice]);
    assert_eq!(actions[&local.id], vec![Upload]);
}

/// With no storage, no remote storage exists, so the releases offer no
/// transitions.
#[tokio::test]
async fn listed_releases_offer_no_actions_without_storage() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;

    let listed = listed_releases(manager).await;
    assert_eq!(listed.len(), 1);
    assert!(listed[0].actions.offered.list().is_empty());
}

/// A release is in storage once it is uploaded, and stays only on this device
/// until then.
#[tokio::test]
async fn a_release_is_listed_as_stored_once_it_is_uploaded() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let remote_id = uploaded_release(manager, &temp_dir, "remote", "Remote Album", false).await;
    let local_release = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        "local",
        "Local Album",
        &[("track.flac", b"local")],
    )
    .await;

    let local = listed_release(manager, &local_release.id).await;
    assert!(!local.stored);
    assert_eq!(local.place, StoragePlace::OnOneDevice);
    let remote = listed_release(manager, &remote_id).await;
    assert!(remote.stored);
    assert_ne!(remote.place, StoragePlace::OnOneDevice);
}

/// Each release's place is where it sorts by storage: uploading first (a
/// failed download before them), then those waiting or downloading to be
/// pinned, then the local, the pinned and the cloud-only ones, whatever
/// their titles.
#[tokio::test]
async fn each_release_is_listed_at_the_place_its_files_are() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let dir = |name: &str| temp_dir.path().join(name);

    let cloud = uploaded_release(manager, &temp_dir, &dir("cloud"), "Album Title A", false).await;
    let pinned = uploaded_release(manager, &temp_dir, &dir("pinned"), "Album Title B", true).await;
    let local = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        &dir("local"),
        "Album Title C",
        &[("track.flac", b"local")],
    )
    .await
    .id;
    let pinning =
        uploaded_release(manager, &temp_dir, &dir("pinning"), "Album Title D", false).await;
    transfers.set_downloads_paused(true).await.unwrap();
    transfers.enqueue_pins(vec![pinning.clone()]).await.unwrap();
    let uploading = insert_release_with_queued_uploads(
        &test.library,
        &temp_dir,
        &dir("uploading"),
        "Album Title E",
        &[("track.flac", b"uploading")],
    )
    .await
    .id;

    let places: Vec<_> = listed_releases(manager)
        .await
        .into_iter()
        .map(|release| (release.id, release.place))
        .collect();
    assert_eq!(
        places,
        vec![
            (cloud, StoragePlace::InStorage),
            (pinned, StoragePlace::Pinned),
            (local, StoragePlace::OnOneDevice),
            (pinning, StoragePlace::Pinning),
            (uploading, StoragePlace::Uploading),
        ]
    );
}
