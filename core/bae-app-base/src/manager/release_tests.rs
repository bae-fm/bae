//! A release and its reads: its detail, cover and gallery, deleting it, and the
//! album's primary release on two devices.

use super::*;
use crate::manager::tests::*;
use bae_records::test_fixtures::library_rows;
use bae_records::{DbRelease, NewReleaseFile};
use bae_util::content_type::ContentType;
use time::UtcDateTime;

#[tokio::test]
async fn test_delete_release_with_single_release_empties_album() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;

    manager.library.manager().delete_release(&release.id).await.unwrap();

    assert!(find_album(manager.library.manager(), &album.id).await.is_none());
    let releases = album_releases(manager.library.manager(), &album.id).await;
    assert!(releases.is_empty());
}

/// A release the library doesn't hold is refused, as an album it doesn't hold
/// is: the request names nothing to delete. Its line says what it acted on
/// changed meanwhile.
#[tokio::test]
async fn delete_release_refuses_a_release_the_library_does_not_hold() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    manager.library.manager().delete_release(&release.id).await.unwrap();

    for release_id in [release.id.as_str(), "not-a-release"] {
        let error = manager.library.manager().delete_release(release_id).await.unwrap_err();
        assert!(matches!(error, LibraryError::ReleaseMissing { .. }), "{release_id}: {error}");
        assert_eq!(
            error.category(),
            bae_diagnostics::UiErrorCategory::ChangedMeanwhile,
            "{release_id}"
        );
    }
}

#[tokio::test]
async fn test_delete_release_with_multiple_releases_preserves_album() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release1 = create_test_release(&album.id);
    let release2 = create_test_release(&album.id);

    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release1).await;
    insert_release(manager, &release2).await;

    manager.delete_release(&release1.id).await.unwrap();

    let album_result = find_album(manager, &album.id).await;
    assert!(album_result.is_some());
    let releases = album_releases(manager, &album.id).await;
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].id, release2.id);
}

/// Deleted rows disappear immediately, offline too; the uploads their files
/// were queued for go with them, and the person's originals stay. Deleting
/// the release and deleting its album are tests of their own, since each
/// needs a release whose uploads are still queued.
async fn deletion_retires_queued_file_uploads_and_keeps_the_originals(delete_album: bool) {
    let (test, temp) = setup_test_manager().await;
    let manager = test.library.manager();
    let storage = connect_test_cloud(&test).await;
    let source = temp.path().join("source");
    let release = insert_release_with_queued_uploads(
        &test.library,
        &temp,
        &source,
        "Album",
        &[("track.flac", b"audio")],
    )
    .await;
    store_test_cover(manager, &release.id, b"cover").await;
    finish_bound_uploads(manager).await;
    storage.set_online(false);
    if delete_album {
        manager.delete_album(&release.album_id).await.unwrap();
    } else {
        manager.delete_release(&release.id).await.unwrap();
    }
    assert!(find_release(manager, &release.id).await.is_none());
    assert_eq!(temp.read(source.join("track.flac")), b"audio");
    assert_eq!(manager.store.queued_upload_count_for_test().await.unwrap(), 0);
}

#[tokio::test]
async fn deleting_a_release_retires_its_queued_file_uploads_and_keeps_the_originals() {
    deletion_retires_queued_file_uploads_and_keeps_the_originals(false).await;
}

#[tokio::test]
async fn deleting_an_album_retires_its_queued_file_uploads_and_keeps_the_originals() {
    deletion_retires_queued_file_uploads_and_keeps_the_originals(true).await;
}

/// A closed store refuses deletion; reopening it proves no rows were changed.
/// Deleting the release and deleting its album are tests of their own, since
/// each needs a library that nothing has deleted from.
async fn deletion_refuses_an_unavailable_database_without_losing_rows(delete_album: bool) {
    let (manager, _temp, album, release) = manager_with_release().await;
    store_test_cover(manager.library.manager(), &release.id, b"cover").await;
    let before = library_rows::deletable_rows(&manager.library.manager().store).await;
    let id = manager.library.manager().store.store_id();
    manager.library.manager().store.close().await.unwrap();
    let error = if delete_album {
        manager.library.manager().delete_album(&album.id).await.unwrap_err()
    } else {
        manager.library.manager().delete_release(&release.id).await.unwrap_err()
    };
    assert!(matches!(error, LibraryError::Database(_)), "{error}");
    let handle = bae_store::configure_store(
        bae_store::test_devices::test_builder(&manager.installation),
        crate::SCHEMA,
    )
    .open(id, |_| ())
    .await
    .unwrap();
    let reopened =
        bae_store::test_devices::store_under(handle, manager.library.manager().clock.clone());
    assert_eq!(library_rows::deletable_rows(&reopened).await, before);
    reopened.close().await.unwrap();
}

#[tokio::test]
async fn deleting_a_release_refuses_an_unavailable_database_without_losing_rows() {
    deletion_refuses_an_unavailable_database_without_losing_rows(false).await;
}

#[tokio::test]
async fn deleting_an_album_refuses_an_unavailable_database_without_losing_rows() {
    deletion_refuses_an_unavailable_database_without_losing_rows(true).await;
}

/// Deleting a release cascade-deletes its `covers` row (the FK on `covers.id`
/// to `releases`), including a cover whose file really did reach the cloud —
/// the delete plan reads the published cover's file reference before the row
/// goes, so a lookup failure there would take the delete down with it.
#[tokio::test]
async fn delete_release_removes_its_cover_image() {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud_uploading(&test).await;

    // A genuinely Remote release, so storing its cover publishes the file and
    // the delete runs against a cover that names a real cloud object.
    let release1 = ReleaseRef::of(
        manager,
        upload_release_unpaused(manager, &temp_dir, "r1", "Album One", false).await,
    )
    .await;
    // A sibling release so the album survives the single-release delete.
    let release2 = create_test_release(&release1.album_id);
    insert_release(manager, &release2).await;

    // Give release1 a cover: a `covers` row plus its file in one coven batch.
    store_test_cover(manager, &release1.id, b"image").await;

    wait_for_published_cover(manager, &release1.id).await;

    manager.delete_release(&release1.id).await.unwrap();

    // Row removed (the `covers` FK to `releases` cascade-deletes it).
    assert!(manager.records.cover_source_for_test(&release1.id).await.unwrap().is_none());
}

/// A delete is planned against the release's rows and files before its write
/// opens. A cover replaced in between is a change the plan never saw, so the
/// write checks the plan against the rows it deletes and refuses a stale one.
#[tokio::test]
async fn delete_release_refuses_a_plan_whose_cover_changed() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    store_test_cover(manager.library.manager(), &release.id, b"cover").await;
    let plan = manager
        .library
        .manager()
        .records
        .plan_release_deletion(&release.id)
        .await
        .unwrap()
        .unwrap();
    store_test_cover(manager.library.manager(), &release.id, b"replacement cover").await;

    let error = manager
        .library
        .manager()
        .records
        .delete_release_with_cleanup(plan)
        .await
        .expect_err("a stale delete plan is refused");

    assert!(
        matches!(&error, bae_store::WriteError::Refused(bae_records::DeletionRefusal::PlanChanged(bae_records::Deleted::Release(id))) if *id == release.id),
        "{error:?}"
    );
    assert_eq!(
        LibraryError::from(error).category(),
        bae_diagnostics::UiErrorCategory::ChangedMeanwhile
    );
    assert!(find_release(manager.library.manager(), &release.id).await.is_some());
}

/// Two devices that each make a different release primary while apart agree
/// on one primary once they have pulled each other's writes: both releases
/// are ordered below the album's lowest, and the tie goes to the lower id.
#[test]
fn devices_setting_different_primaries_converge_on_one() {
    crate::test_libraries::run_two_device_test(check_converging_primaries);
}

async fn primary_of(records: &bae_records::Records, album_id: &str) -> String {
    records.get_releases_for_album(album_id).await.unwrap()[0].id.clone()
}

async fn check_converging_primaries(devices: &mut crate::test_libraries::TwoDevices) {
    let manager = devices.a().manager();
    let album = create_test_album();
    manager.records.insert_album(&album).await.unwrap();
    let releases: Vec<DbRelease> = (0..3).map(|_| create_test_release(&album.id)).collect();
    for release in &releases {
        insert_release(manager, release).await;
    }
    let orders = || library_rows::album_release_orders(&album.id);
    devices.converge_rows(orders).await;
    assert_eq!(primary_of(devices.b().records(), &album.id).await, releases[0].id);

    devices.pause().await;
    devices.a().records().set_album_primary_release(&album.id, &releases[1].id).await.unwrap();
    devices.b().records().set_album_primary_release(&album.id, &releases[2].id).await.unwrap();
    devices.resume().await;
    devices.converge_rows(orders).await;

    let lower = std::cmp::min(&releases[1].id, &releases[2].id).clone();
    assert_eq!(primary_of(devices.a().records(), &album.id).await, lower);
    assert_eq!(primary_of(devices.b().records(), &album.id).await, lower);
}

#[tokio::test]
async fn release_source_audio_summary_uses_every_file_without_track_formats() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;

    let source = |content_type, container, layout, codec: &str, bitrate_kbps: Option<i64>| {
        bae_records::source_audio::SourceAudioFile {
            layout: Some(layout),
            content_type,
            container,
            duration_ms: 90_000,
            format: bae_types::audio_format::AudioFormat {
                codec: codec.to_string(),
                sample_rate_hz: 44_100,
                bits_per_sample: bitrate_kbps.is_none().then_some(16),
                bitrate_kbps,
                channels: 2,
            },
        }
    };
    let flac = source(
        ContentType::Flac,
        bae_util::audio_container::AudioContainer::Flac,
        bae_records::source_audio::SourceAudioLayout::Cue,
        "FLAC",
        None,
    );
    let mp3 = source(
        ContentType::Mp3,
        bae_util::audio_container::AudioContainer::Mp3,
        bae_records::source_audio::SourceAudioLayout::File,
        "MP3",
        Some(320),
    );
    for (name, facts) in [("01-disc.flac", flac.clone()), ("02-bonus.mp3", mp3.clone())] {
        let mut file = NewReleaseFile::new(
            &release.id,
            name,
            facts.content_type.clone(),
            bae_records::ReleaseFileRole::Audio,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            UtcDateTime::now(),
        );
        file.source_audio = Some(facts);
        manager.library.manager().add_file(&file, 1000).await.unwrap();
    }

    let detail = manager
        .library
        .records()
        .find_editor_release(&release.id)
        .await
        .unwrap()
        .expect("the release")
        .detail;
    assert_eq!(
        detail.files.source_audio,
        Some(bae_records::source_audio::SourceAudioSummary::Mixed {
            differences: vec![
                bae_records::source_audio::SourceAudioDifference::Layout {
                    layouts: vec![
                        bae_records::source_audio::SourceAudioLayout::Cue,
                        bae_records::source_audio::SourceAudioLayout::File,
                    ],
                },
                bae_records::source_audio::SourceAudioDifference::Codec {
                    codecs: vec!["FLAC".to_string(), "MP3".to_string()],
                },
            ],
        })
    );
}

#[tokio::test]
async fn files_lists_the_images_the_gallery_does_not_show() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    let mut showable = Vec::new();
    for (name, content_type, shown) in [
        ("front.jpg", ContentType::Jpeg, true),
        ("back.png", ContentType::Png, true),
        ("scan.gif", ContentType::Gif, true),
        ("scan.webp", ContentType::Webp, true),
        ("booklet.bmp", ContentType::Bmp, false),
        ("drawing.svg", ContentType::Svg, false),
    ] {
        let file = NewReleaseFile::new(
            &release.id,
            name,
            content_type,
            bae_records::ReleaseFileRole::Artwork,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            UtcDateTime::now(),
        );
        manager.library.manager().add_file(&file, 100).await.unwrap();
        if shown {
            showable.push(file.id);
        }
    }
    let rows =
        manager.library.records().find_editor_release(&release.id).await.unwrap().unwrap().detail;
    let mut image_ids: Vec<_> = rows.files.images.iter().map(|file| file.id.clone()).collect();
    showable.sort();
    image_ids.sort();
    assert_eq!(image_ids, showable);
    let mut other_names: Vec<_> =
        rows.files.others.iter().map(|file| file.original_filename.clone()).collect();
    other_names.sort();
    assert_eq!(
        other_names,
        ["booklet.bmp", "drawing.svg"],
        "Files lists the images the gallery does not show"
    );
}

// ── Storage page tests ───────────────────────────────────────────

/// A gallery read names a file of the release it reads from; a file of
/// another release is refused, found by the release and file together.
#[tokio::test]
async fn a_gallery_read_refuses_another_releases_file() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    let other = create_test_release(&album.id);
    insert_release(manager.library.manager(), &other).await;
    let file = NewReleaseFile::new(
        &other.id,
        "cover.jpg",
        bae_util::content_type::ContentType::Jpeg,
        bae_records::ReleaseFileRole::Artwork,
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        UtcDateTime::now(),
    );
    manager.library.manager().add_file(&file, 5).await.unwrap();

    let error = manager
        .library
        .manager()
        .read_gallery_bytes(
            &release.id,
            &bae_records::GallerySource::ReleaseFile { file_id: file.id.clone() },
            bae_types::picture_slot::PictureSlot {
                pixels: 1800,
                fit: bae_types::picture_slot::PictureFit::Contain,
            },
        )
        .await
        .expect_err("the file is another release's");
    assert!(matches!(error, LibraryError::FileMissing { .. }), "{error}");
    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::ChangedMeanwhile);
}

/// Deleting a release deletes the coven file of each of its files: its upload
/// leaves the queue, since no row references the file any more.
#[tokio::test]
async fn deleting_a_release_retires_its_queued_uploads() {
    let (manager, temp, release, _) = queued_upload_fixture("queued").await;
    manager.library.manager().delete_release(&release.id).await.unwrap();
    assert_eq!(manager.library.manager().store.queued_upload_count_for_test().await.unwrap(), 0);
    assert!(manager.library.store().pending().await.unwrap().is_empty());
    assert_eq!(temp.read("queued/a.flac").len(), 1000);
}
