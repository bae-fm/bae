//! A cover's stored file: it reaches another device with its file, its version
//! moves when the file lands, a bound reference refuses an image over its
//! limit, and a replacement planned against a superseded cover is refused.

use super::*;
use crate::manager::tests::*;
use bae_records::test_fixtures::library_rows;

/// A cover reaches another device together with its stored file. The cover's
/// reference is bound, so the write naming it waits for its upload, and the
/// upload isn't held by the pause that holds the release's audio: another
/// device never sees the cover's row naming a file it can't read.
#[test]
fn a_cover_reaches_another_device_with_its_stored_file() {
    crate::test_libraries::run_two_device_test(async |devices| {
        let manager = devices.a().manager();
        let album = create_test_album();
        let release = create_test_release(&album.id);
        manager.records.insert_album(&album).await.unwrap();
        insert_release(manager, &release).await;
        devices.converge_rows(library_rows::every_release).await;

        manager.store.set_uploads_paused(true).await.unwrap();
        store_test_cover(manager, &release.id, b"the cover").await;
        let cover = cover_file(manager, &release.id).await;
        devices.converge_rows(library_rows::cover_browse_copies).await;

        let other = devices.b().manager();
        let arrived = cover_file(other, &release.id).await;
        assert_eq!(arrived.id(), cover.id());
        assert!(
            matches!(arrived.place(), coven::FilePlace::Cloud { .. }),
            "the cover's row arrives with its file stored: {:?}",
            arrived.place()
        );
        assert_eq!(
            other
                .records
                .read_cover_image_bytes(&release.id, &other.files)
                .await
                .unwrap()
                .expect("the cover's bytes"),
            b"the cover"
        );
    });
}

/// A cover asked for as the library opens, before storage has connected,
/// waits for the connection and then returns its bytes. Starting sync at
/// startup returns once storage is connecting, so no read that needs storage
/// meets a library with none: before it, the same read fails at once.
#[test]
fn a_cover_asked_for_at_launch_waits_for_storage_and_then_reads() {
    crate::test_libraries::run_two_device_test(async |devices| {
        let manager = devices.a().manager();
        let album = create_test_album();
        let release = create_test_release(&album.id);
        manager.records.insert_album(&album).await.unwrap();
        insert_release(manager, &release).await;
        devices.converge_rows(library_rows::every_release).await;
        store_test_cover(manager, &release.id, b"the cover").await;
        devices.converge_rows(library_rows::cover_browse_files).await;

        // The second device opens again as at launch: its sync is not started
        // and its storage is out of reach, with the cover not on this device.
        let b = devices.b();
        b.stop_sync().await;
        b.storage().set_online(false);
        assert!(
            b.manager()
                .records
                .read_cover_image_bytes(&release.id, &b.manager().files)
                .await
                .is_err(),
            "with sync not started, storage is released and the read fails at once"
        );

        b.manager().start_sync_at_startup().await.unwrap();
        let mut waiting_reads = b.manager().store.reads_awaiting_connection();
        let read = bae_util::test_spawn::task({
            let manager = b.manager().clone();
            let release_id = release.id.clone();
            async move { manager.records.read_cover_image_bytes(&release_id, &manager.files).await }
        });
        tokio::time::timeout(
            bae_util::test_channels::HANG_GUARD,
            waiting_reads.wait_for(|reads| *reads == 1),
        )
        .await
        .expect("the read waits while storage connects")
        .unwrap();
        b.storage().set_online(true);
        drop(b.manager().retry_now().await.unwrap());
        let bytes = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, read)
            .await
            .expect("the read ends once storage connects")
            .unwrap()
            .unwrap()
            .expect("the cover's bytes");
        assert_eq!(bytes, b"the cover");
    });
}

/// When a schema raise falls between a cover's write and the end of its
/// upload, the write and the raise's marker go out in one slot, then the
/// raise, then the write completing the upload. A device still on the old
/// app stops at that slot. Once its app updates it loads the raise, whose
/// cover row names a file on its uploader only, which it can't read; the
/// cover's version names that device. When the completion arrives the
/// version becomes the file's alone, so an app that failed to read the cover
/// asks for it again, and the cover reads.
///
/// The test takes about 3 s, which it spends on the order it checks: the
/// first device reopens on the raised schema (0.5 s), the second device
/// reopens on it after waiting to be blocked by the update (0.8 s), and the
/// two devices then sync the cover's row and its file one after the other,
/// each a wait for a real sync pass. No step can run before the one it
/// follows, and the two reopens cannot be skipped, since the raise is what
/// makes the row arrive before its file.
#[test]
fn a_cover_whose_row_arrives_before_its_file_moves_its_version_when_the_file_lands() {
    crate::test_libraries::run_two_device_test(async |devices| {
        let manager = devices.a().manager();
        let album = create_test_album();
        let release = create_test_release(&album.id);
        manager.records.insert_album(&album).await.unwrap();
        insert_release(manager, &release).await;
        devices.converge_rows(library_rows::every_release).await;

        // While the first device's storage is out of reach the cover's
        // upload can't finish, so its write is held, and the update below
        // puts its raise's marker after it.
        devices.a().storage().set_online(false);
        store_test_cover(devices.a().manager(), &release.id, b"the cover").await;
        let cover = cover_file(devices.a().manager(), &release.id).await.id();
        let uploader = devices.a().manager().store.device_id();
        let raised = crate::SCHEMA.raised_by(bae_records::WORKS_BY_TITLE);
        devices.a_mut().reopen_with(raised).await;
        devices.a().storage().set_online(true);
        // The cover's upload backs off from its failed attempts; retrying
        // ends that wait, as the person's retry does.
        drop(devices.a().manager().retry_now().await.unwrap());

        let b = devices.b();
        b.wait_until("the second device stopping for the update", || async {
            matches!(
                b.manager().sync_status().await.unwrap().shown_pass(),
                Some(coven::LastPass::Blocked {
                    reason: coven::PendingReason::UpdateRequired(
                        coven::RequiredUpdate::AppSchema { version: 2 }
                    ),
                    ..
                })
            )
        })
        .await;
        assert_eq!(
            b.records().cover_version(&release.id).await.unwrap(),
            None,
            "the old app shows no cover row past the slot it stops at"
        );

        // The first device's pass that sent the slot publishes the raise
        // after it, and the completion waits for a later pass. Stopping its
        // sync lets the pass running end and starts no later one, which
        // keeps the completion from going out before the second device has
        // loaded the raise.
        let a = devices.a();
        a.stop_sync().await;
        assert!(
            a.store()
                .queued_write_rows_for_test()
                .await
                .unwrap()
                .iter()
                .any(|write| write.iter().any(|table| table == "coven_files")),
            "the write completing the cover's upload is still queued"
        );

        devices.b_mut().reopen_with(raised).await;
        let b = devices.b();
        b.wait_until("the cover's row on the second device", || async {
            b.records().cover_version(&release.id).await.unwrap().is_some()
        })
        .await;
        let early = cover_file(b.manager(), &release.id).await;
        assert_eq!(early.id(), cover);
        assert_eq!(
            early.place(),
            coven::FilePlace::DeviceOnly { device: uploader },
            "the row arrives naming a file on its uploader only"
        );
        assert_eq!(
            b.records().cover_version(&release.id).await.unwrap(),
            Some(format!("{}@{}", cover.0, hex::encode(uploader.0.to_be_bytes())))
        );
        assert!(
            b.manager()
                .records
                .read_cover_image_bytes(&release.id, &b.manager().files)
                .await
                .is_err(),
            "the cover can't be read while its file is on its uploader only"
        );

        devices.a().store().start_sync().await.unwrap();
        let b = devices.b();
        b.wait_until("the cover's file on the second device", || async {
            matches!(
                cover_file(b.manager(), &release.id).await.place(),
                coven::FilePlace::Cloud { .. }
            )
        })
        .await;
        assert_eq!(
            b.records().cover_version(&release.id).await.unwrap(),
            Some(cover.0.to_string()),
            "the version moves to the file's alone as the file lands"
        );
        assert_eq!(
            b.manager()
                .records
                .read_cover_image_bytes(&release.id, &b.manager().files)
                .await
                .unwrap()
                .expect("the cover's bytes"),
            b"the cover"
        );
    });
}

/// An image larger than a bound reference's limit is refused when its write
/// commits: the row keeps the image it had, and coven's error names the
/// table, the column, the file's size and the limit.
#[tokio::test]
async fn an_image_over_the_bound_limit_is_refused() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    store_test_cover(manager, &release.id, b"the first cover").await;
    let first = cover_file(manager, &release.id).await;

    let limit = 4 * 1024 * 1024usize;
    let oversized = vec![0u8; limit + 1];
    let error = manager
        .records
        .write_cover(bae_records::test_fixtures::test_cover(&release.id, &oversized))
        .await
        .map_err(LibraryError::from)
        .expect_err("an image over the limit makes no cover");
    let LibraryError::Database(bae_store::DbError::Coven(coven_error)) = &error else {
        panic!("expected BoundFileTooLarge, got {error:?}");
    };
    match coven_error.as_ref() {
        coven::CovenError::Database(coven::DbError::BoundFileTooLarge {
            table,
            column,
            size,
            limit,
        }) => {
            assert_eq!((table.as_str(), column.as_str()), ("covers", "browse_file"));
            assert_eq!(*size, 4 * 1024 * 1024 + 1);
            assert_eq!(*limit, 4 * 1024 * 1024);
        }
        other => panic!("expected BoundFileTooLarge, got {other:?}"),
    }
    assert_eq!(cover_file(manager, &release.id).await.id(), first.id());
}

/// Every image bae stores fits a bound reference: noise at the largest size
/// bae stores, 600 pixels square, is what JPEG compresses least, and its JPEG
/// stays under the limit.
#[test]
fn the_largest_image_bae_stores_fits_a_bound_reference() {
    let edge = bae_util::stored_image::STORED_MAX_EDGE;
    let mut state: u32 = 0x9e37_79b9;
    let noise = ::image::RgbImage::from_fn(edge, edge, |_, _| {
        let mut channel = || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state.to_le_bytes()[0]
        };
        ::image::Rgb([channel(), channel(), channel()])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    ::image::DynamicImage::ImageRgb8(noise).write_to(&mut png, ::image::ImageFormat::Png).unwrap();
    let stored = bae_util::stored_image::stored_jpeg(png.get_ref()).unwrap();
    let size = u64::try_from(stored.len()).unwrap();
    assert!(
        size <= coven::BOUND_FILE_LIMIT,
        "a stored image of {size} bytes is over the bound limit of {}",
        coven::BOUND_FILE_LIMIT
    );
}

/// A cover replacement is planned against the cover it replaces. One that
/// lands in between wins, and the planned replacement is refused rather than
/// overwriting a cover its planner never saw.
#[tokio::test]
async fn replacing_a_cover_refuses_a_replacement_that_landed_first() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    store_test_cover(manager.library.manager(), &release.id, b"first cover").await;
    let concurrent = manager.library.manager().clone();
    let concurrent_release = release.id.clone();
    let late = bae_records::test_fixtures::test_cover(&release.id, b"late cover");

    let error = manager
        .library
        .manager()
        .records
        .write_cover_after_planning_for_test(late, move || async move {
            store_test_cover(&concurrent, &concurrent_release, b"between cover").await;
        })
        .await
        .expect_err("a replacement planned against a superseded cover is refused");

    assert!(
        matches!(&error, bae_store::WriteError::Refused(bae_records::ImageWriteRefusal::Superseded { subject_id, .. }) if *subject_id == release.id),
        "{error:?}"
    );
    assert_eq!(
        LibraryError::from(error).category(),
        bae_diagnostics::UiErrorCategory::ChangedMeanwhile
    );
    assert_eq!(
        manager
            .library
            .manager()
            .records
            .read_cover_image_bytes(&release.id, &manager.library.manager().files)
            .await
            .unwrap(),
        Some(b"between cover".to_vec()),
        "the replacement that landed first stands"
    );
}
