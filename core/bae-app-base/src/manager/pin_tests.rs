//! Pinning a release: what a pin keeps, how its failures read, and the
//! pinned count each release's storage row keeps.

use super::*;
use crate::manager::tests::*;
/// Each release whose storage row's pinned or file count differs from the
/// one probed from its files, or that has no storage row, and each whose
/// listing row is missing or holds a pinned or file count other than its
/// storage row's: none when the triggers kept up.
async fn storage_disagreements(manager: &LibraryManager) -> Vec<String> {
    manager
        .store
        .read_rows(crate::manager::PinDisagreementsParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.disagreement)
        .collect()
}

/// The releases whose every file `coven_pins` lists, probed file by
/// file.
async fn probed_pinned_releases(manager: &LibraryManager) -> std::collections::BTreeSet<String> {
    manager
        .store
        .read_rows(crate::manager::ProbedPinnedReleasesParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.release_id)
        .collect()
}

/// The releases the library lists as stored in the cloud with every file
/// pinned on this device.
async fn listed_pinned_releases(manager: &LibraryManager) -> std::collections::BTreeSet<String> {
    super::listed_releases_tests::listed_releases(manager)
        .await
        .into_iter()
        .filter(|release| release.stored && release.pinned)
        .map(|release| release.id)
        .collect()
}

/// Random writes against the probe: after each, every release's pinned and
/// file counts, in its storage row and as its listing row copies them, are
/// the probed ones, and so are the list's pinned markers read from them.
#[tokio::test]
async fn the_listed_pinned_count_follows_every_pin_and_file_write() {
    use rand::{Rng, SeedableRng};
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let mut rng = rand::rngs::StdRng::seed_from_u64(0x5eed);
    let mut releases: Vec<HarnessRelease> = Vec::new();
    let mut ran: std::collections::BTreeMap<&'static str, usize> =
        std::collections::BTreeMap::new();
    let mut most_pinned = 0usize;
    for step in 0..100 {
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
            2 => {
                let Some(index) = pick(&mut rng, &releases, HarnessStage::Local) else {
                    continue;
                };
                transfers.upload_release(&releases[index].id).await.unwrap();
                releases[index].stage = HarnessStage::Attached;
                "attach"
            }
            3 => {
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
            4 | 5 => {
                let Some(index) = pick(&mut rng, &releases, HarnessStage::Remote) else {
                    continue;
                };
                let refs = release_file_refs(manager, &releases[index].id).await;
                let count = rng.random_range(1..=refs.len());
                manager.store.pin(&refs[..count]).await.unwrap();
                "pin"
            }
            6 => {
                let Some(index) = pick(&mut rng, &releases, HarnessStage::Remote) else {
                    continue;
                };
                let refs = release_file_refs(manager, &releases[index].id).await;
                let one = rng.random_range(0..refs.len());
                if rng.random_bool(0.5) {
                    manager.store.unpin(&[refs[one].id()]).await.unwrap();
                    "unpin"
                } else {
                    manager.evict_file_for_test(refs[one].id()).await.unwrap();
                    "evict"
                }
            }
            7 if !releases.is_empty() => {
                let index = rng.random_range(0..releases.len());
                if releases[index].stage == HarnessStage::Attached {
                    continue;
                }
                let release = releases.remove(index);
                manager.delete_release(&release.id).await.unwrap();
                "delete release"
            }
            _ => continue,
        };
        *ran.entry(op).or_default() += 1;

        assert_eq!(
            storage_disagreements(manager).await,
            Vec::<String>::new(),
            "after step {step}, {op}"
        );
        let probed_pinned = probed_pinned_releases(manager).await;
        most_pinned = most_pinned.max(probed_pinned.len());
        assert_eq!(
            listed_pinned_releases(manager).await,
            probed_pinned,
            "pinned markers after step {step}, {op}"
        );
    }
    for op in
        ["add release", "attach", "complete uploads", "pin", "unpin", "evict", "delete release"]
    {
        assert!(ran.contains_key(op), "the walk never ran {op}: {ran:?}");
    }
    assert!(most_pinned > 0, "no release was ever wholly pinned");
}

/// `release`'s storage row on `store`: its file count, total size, whether
/// it is stored, its pinned and queued counts, and its first queued place
/// against the first place coven's queue holds for its files.
async fn storage_row(store: &bae_store::Store, release: &str) -> Vec<String> {
    store
        .read_rows(crate::manager::StorageRowTextParams { release: release.into() })
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.row)
        .collect()
}

/// A release another device imported and moved to the cloud arrives with its
/// storage row; pinning its file here counts the pin in that row, and this
/// device's own move of a release to the cloud counts the files it queues.
#[test]
fn a_release_s_storage_counts_its_pins_and_queued_files_on_each_device() {
    crate::test_libraries::run_two_device_test(async |devices| {
        let originals = bae_util::test_files::TestFolder::new();
        let theirs = insert_local_release_with_files(
            devices.b().records(),
            &originals,
            "theirs",
            "Album Title B",
            &[("track.flac", b"track-bytes")],
        )
        .await;
        devices.b().transfers().upload_release(&theirs.id).await.unwrap();
        let in_the_cloud =
            vec!["1 files, 11 bytes, stored 1, 0 pinned, 0 queued, first place as queued"
                .to_string()];
        devices
            .settle("the other device's release in the cloud", async |_, database| {
                storage_row(database, &theirs.id).await == in_the_cloud
            })
            .await;

        let manager = devices.a().manager();
        let transfers = devices.a().transfers();
        pin_directly(manager, &theirs.id).await;
        assert_eq!(
            storage_row(&manager.store, &theirs.id).await,
            vec!["1 files, 11 bytes, stored 1, 1 pinned, 0 queued, first place as queued"]
        );

        manager.store.set_uploads_paused(true).await.unwrap();
        let ours = insert_local_release_with_files(
            &manager.records,
            &originals,
            "ours",
            "Album Title A",
            &[("one.flac", b"first audio"), ("two.flac", b"second audio")],
        )
        .await;
        transfers.upload_release(&ours.id).await.unwrap();
        assert_eq!(
            storage_row(&manager.store, &ours.id).await,
            vec!["2 files, 23 bytes, stored 0, 0 pinned, 2 queued, first place as queued"]
        );
    });
}

// Which of a pinning release's files coven is downloading now, and how far
// each has got, as the release's read and the pin file watch tell them.

/// While a pin downloads a file, the release reads it as downloading, by the
/// file coven fetches, and the pin file watch names that file; once kept, it
/// reads as kept and downloads no more.
#[tokio::test]
async fn a_file_a_pin_downloads_reads_as_downloading() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let home = connect_test_cloud(&test).await;
    let release_id = uploaded_release(manager, &temp_dir, "pin-files", "Pin Files", false).await;
    let file = release_files(manager, &release_id).await.remove(0);
    manager.evict_file_for_test(file.file).await.unwrap();
    let mut files = test.library.transfers().watch_pin_file_transfers();
    assert_eq!(
        files.next().await.unwrap(),
        vec![bae_transfers::FileTransferChange::Reset(Default::default())],
        "nothing downloads before the pin"
    );

    // The memory provider holds the read of the stored file until the test
    // has seen it downloading.
    let (observed, reading) = tokio::sync::oneshot::channel();
    let (resume, resumed) = tokio::sync::oneshot::channel();
    home.hold_next_read(stored_path(manager, &file.id).await, observed, resumed).await;
    let transfers = test.library.transfers();
    transfers.enqueue_pins(vec![release_id.clone()]).await.unwrap();
    let fetched = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            for change in files.next().await.unwrap() {
                if let bae_transfers::FileTransferChange::Updated { file, .. } = change {
                    return file;
                }
            }
        }
    })
    .await
    .expect("the pin file watch names the file the pin downloads");
    let mut downloads =
        bae_transfers::file_downloads::subscribe_file_downloads(&manager.store, &release_id);
    let shown = read_until(&mut downloads, |_| true).await;
    assert_eq!(
        (shown.get(&file.id), fetched),
        (
            Some(&(
                coven::DownloadKind::Pin,
                bae_transfers::file_downloads::FileDownloadStage::Downloading
            )),
            file.file
        ),
        "the file reads as downloading, and coven fetches it"
    );
    reading.await.unwrap();
    resume.send(()).unwrap();

    crate::test_libraries::downloads_ended(transfers, std::slice::from_ref(&release_id))
        .await
        .unwrap();
    assert!(all_files_kept(manager, &release_id).await, "a kept file downloads no more");
}

/// Each release of an album carries its own pin state, read from that
/// release's own listing row.
#[tokio::test]
async fn album_detail_releases_carry_their_own_pin_state() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud_uploading(&test).await;

    let mut album = create_test_album();
    album.title = "Two Pressings".to_string();
    manager.records.insert_album(&album).await.unwrap();

    let mut pressings = Vec::new();
    for (index, pin) in [false, true].into_iter().enumerate() {
        let release = insert_local_release_in_album(
            &manager.records,
            &album.id,
            &temp_dir,
            format!("pressing-{index}"),
            &[("track.flac", b"track-bytes")],
        )
        .await;
        transfers.upload_release(&release.id).await.unwrap();
        wait_for_landed_upload(manager, &release.id).await;
        if pin {
            pin_directly(manager, &release.id).await;
        }
        pressings.push((release.id, pin));
    }

    let mut pinned = std::collections::HashMap::new();
    for (release_id, _) in &pressings {
        let state = storage_state_of(manager, release_id).await;
        pinned.insert(
            release_id.clone(),
            state == bae_records::ReleaseStorageState::InStorage { pinned: true },
        );
    }

    assert_eq!(pinned.len(), pressings.len());
    for (release_id, pin) in pressings {
        assert_eq!(
            pinned[&release_id], pin,
            "the pin answer for {release_id} belongs to that release",
        );
    }
}

/// A pin that the provider refuses with `failure` fails with what the person
/// fixes in the cloud's setup.
async fn a_refused_pin_is_a_storage_setup_failure(failure: coven::StorageFailure) {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release_id = insert_pinnable_release(&test).await;
    // The pin's read of the stored file is refused, not whatever request
    // comes next: sync runs, and its passes make requests of their own.
    let file = release_files(manager, &release_id).await.remove(0);
    let stored = stored_path(manager, &file.id).await;
    test.storage
        .set_faults(coven::Faults {
            read_failures: [(stored, failure)].into(),
            ..coven::Faults::none()
        })
        .await;

    let error = crate::test_libraries::pin_and_wait(test.library.transfers(), &release_id)
        .await
        .expect_err("the provider refuses the read");

    let bae_diagnostics::UiError::Diagnostic { category, detail, .. } = *error;
    assert_eq!(category, bae_diagnostics::UiErrorCategory::Storage(failure), "{detail}");
}

#[tokio::test]
async fn a_pin_with_bad_credentials_is_a_storage_setup_failure() {
    a_refused_pin_is_a_storage_setup_failure(coven::StorageFailure::Authentication).await;
}

#[tokio::test]
async fn a_pin_from_a_missing_bucket_is_a_storage_setup_failure() {
    a_refused_pin_is_a_storage_setup_failure(coven::StorageFailure::ContainerNotFound).await;
}

/// A pin keeps the release's files and leaves its cover evictable: the cover is
/// bae's own picture, and counts in no pin.
#[tokio::test]
async fn a_pin_keeps_the_audio_and_leaves_the_cover_evictable() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    connect_test_cloud(&test).await;
    let release = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        "unpinned-with-cover",
        "Unpinned With Cover",
        &[("track.flac", b"track-bytes")],
    )
    .await;
    store_test_cover(manager, &release.id, b"cover-bytes-are-longer").await;
    transfers.upload_release(&release.id).await.unwrap();
    transfers.drain_uploads_expecting_work().await.unwrap();

    pin_directly(manager, &release.id).await;

    let file_id = release_files(manager, &release.id).await[0].id.clone();
    assert!(file_pinned(manager, bae_records::synced::RELEASE_FILES_NAMESPACE, &file_id).await);
    assert!(!file_pinned(manager, bae_records::synced::COVER_BROWSE_NAMESPACE, &release.id).await);
}

/// The coven file each of a release's files carries.
async fn release_file_refs(manager: &LibraryManager, release_id: &str) -> Vec<coven::FileRef> {
    let mut refs = Vec::new();
    for file in release_files(manager, release_id).await {
        refs.push(manager.release_file_ref(&file.id).await.unwrap());
    }
    refs
}
