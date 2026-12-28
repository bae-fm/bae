//! Changing a release's cover: the picked image stored as a JPEG thumbnail, an
//! undecodable pick refused, and a replaced cover's file going with its last
//! reference.

use super::*;
use crate::manager::tests::*;
use bae_records::NewReleaseFile;
use bae_types::picture_slot::{PictureFit, PictureSlot};
use bae_util::content_type::ContentType;
use bae_util::test_files::TestFolder;
use time::UtcDateTime;

/// A slot `pixels` wide that shows the whole picture.
fn whole(pixels: u32) -> PictureSlot {
    PictureSlot { pixels, fit: PictureFit::Contain }
}

/// `change_cover` makes a browse copy of whatever the user picks, a JPEG that
/// fits 768 pixels: a 900×300 PNG release image lands as a 768×256 JPEG file
/// (downscaled to fit, aspect kept), and the `covers` row records JPEG.
#[tokio::test]
async fn change_cover_stores_a_resized_jpeg_thumbnail() {
    let image = ::image::RgbImage::from_pixel(900, 300, ::image::Rgb([20, 160, 90]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    ::image::DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, ::image::ImageFormat::Png)
        .unwrap();
    let (test, _temp_dir, _album, release) = manager_with_release().await;
    let manager = test.library.manager();
    assert_changed_cover(
        manager,
        &release,
        "art.png",
        &bytes.into_inner(),
        ContentType::Png,
        (768, 256),
    )
    .await;
}

#[tokio::test]
async fn change_cover_stores_gif_and_webp_as_jpeg_without_replacing_source() {
    // One release for every format: each pick replaces the cover before it.
    let (test, _temp_dir, _album, release) = manager_with_release().await;
    let manager = test.library.manager();
    for (name, bytes, content_type, dimensions) in [
        ("solid.gif", bae_util::test_cover_art::SOLID_GIF, ContentType::Gif, (16, 8)),
        ("solid.webp", bae_util::test_cover_art::SOLID_WEBP, ContentType::Webp, (16, 8)),
        ("animated.gif", bae_util::test_cover_art::ANIMATED_GIF, ContentType::Gif, (768, 384)),
        ("animated.webp", bae_util::test_cover_art::ANIMATED_WEBP, ContentType::Webp, (768, 384)),
    ] {
        assert_changed_cover(manager, &release, name, bytes, content_type, dimensions).await;
    }
}

/// Picking a catalog's image keeps the catalog and the address it came from
/// beside the image's bytes.
#[tokio::test]
async fn change_cover_to_a_catalog_image_stores_its_catalog_and_address() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    let url = "https://images.example/front.jpg";
    let image = ::image::RgbImage::from_pixel(40, 30, ::image::Rgb([20, 160, 90]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    ::image::DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, ::image::ImageFormat::Jpeg)
        .unwrap();
    test.library.remote_images().put_for_test(url, &bytes.into_inner()).await;

    manager
        .change_cover(
            &release.id,
            CoverSelection::RemoteCover {
                url: url.to_string(),
                catalog: bae_catalogs::catalog::Catalog::Discogs,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        manager.records.cover_catalog_image_for_test(&release.id).await.unwrap(),
        Some(("discogs".to_string(), url.to_string()))
    );
}

/// The error of picking, as the cover of `release_id`, a release file named
/// `filename` whose bytes are no image.
async fn refused_release_file_pick(
    manager: &LibraryManager,
    release_id: &str,
    filename: &str,
    content_type: ContentType,
) -> LibraryError {
    let source_dir = TestFolder::new();
    let source_path = source_dir.path().join(filename);
    source_dir.write(&source_path, b"not an image");
    let file = NewReleaseFile::new(
        release_id,
        filename,
        content_type,
        bae_records::ReleaseFileRole::Artwork,
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        UtcDateTime::now(),
    );
    manager.add_external_file_for_test(&file, &source_path).await.unwrap();

    manager
        .change_cover(release_id, CoverSelection::ReleaseImage { file_id: file.id })
        .await
        .expect_err("bytes that are no image make no cover")
}

/// `error` refuses a picture as unreadable, with a detail that opens with
/// `opening`.
fn assert_unreadable_picture(error: &LibraryError, opening: &str) {
    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::UnreadablePicture, "{error}");
    assert!(
        matches!(error, LibraryError::PictureImage { detail } if detail.starts_with(opening)),
        "{error}"
    );
}

/// A picked release image that doesn't decode is an unreadable picture, named
/// by its file, and stores nothing.
#[tokio::test]
async fn an_undecodable_cover_pick_is_refused_as_unreadable_artwork() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;

    let error =
        refused_release_file_pick(manager, &release.id, "broken.png", ContentType::Png).await;

    assert_unreadable_picture(&error, "broken.png");
    assert!(manager.records.cover_source_for_test(&release.id).await.unwrap().is_none());
}

#[tokio::test]
async fn a_release_file_of_a_type_that_makes_no_cover_is_refused_as_unreadable() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;

    let error = refused_release_file_pick(manager, &release.id, "scan.bmp", ContentType::Bmp).await;

    assert_unreadable_picture(&error, "scan.bmp");
    assert!(manager.records.cover_source_for_test(&release.id).await.unwrap().is_none());
}

#[tokio::test]
async fn an_undecodable_embedded_picture_is_refused_as_unreadable() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let original = b"not an image";
    embedded_picture(manager, &release.id, original, bae_records::NewEmbeddedPreview::Original)
        .await;

    let error = manager
        .change_cover(
            &release.id,
            CoverSelection::Embedded { hash: bae_util::fs::hash_bytes(original) },
        )
        .await
        .expect_err("bytes that are no image make no cover");

    assert_unreadable_picture(&error, "a picture embedded in the release's audio files");
    assert!(manager.records.cover_source_for_test(&release.id).await.unwrap().is_none());
}

#[tokio::test]
async fn an_embedded_picture_the_release_no_longer_has_changed_meanwhile() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;

    let error = manager
        .change_cover(
            &release.id,
            CoverSelection::Embedded { hash: bae_util::fs::hash_bytes(b"gone") },
        )
        .await
        .expect_err("a picture the release lacks makes no cover");

    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::ChangedMeanwhile, "{error}");
    assert!(manager.records.cover_source_for_test(&release.id).await.unwrap().is_none());
}

/// The person has no file to fix when a catalog's picture doesn't decode: the
/// failure is that of the service that serves it, and names the service.
#[tokio::test]
async fn an_undecodable_catalog_picture_is_the_catalogs_failure() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let url = "https://images.example/front.jpg";
    test.library.remote_images().put_for_test(url, b"not an image").await;

    let error = manager
        .change_cover(
            &release.id,
            CoverSelection::RemoteCover {
                url: url.to_string(),
                catalog: bae_catalogs::catalog::Catalog::Discogs,
            },
        )
        .await
        .expect_err("bytes that are no image make no cover");

    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::CatalogAnswerUnreadable {
            catalog: "images.example".to_string()
        },
        "{error}"
    );
    assert!(manager.records.cover_source_for_test(&release.id).await.unwrap().is_none());
}

async fn assert_changed_cover(
    manager: &LibraryManager,
    release: &bae_records::DbRelease,
    filename: &str,
    cover_bytes: &[u8],
    content_type: ContentType,
    dimensions: (u32, u32),
) {
    let source_dir = TestFolder::new();
    let source_path = source_dir.path().join(filename);
    source_dir.write(&source_path, cover_bytes);
    let file = NewReleaseFile::new(
        &release.id,
        filename,
        content_type,
        bae_records::ReleaseFileRole::Artwork,
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        UtcDateTime::now(),
    );
    manager.add_external_file_for_test(&file, &source_path).await.unwrap();

    manager
        .change_cover(&release.id, CoverSelection::ReleaseImage { file_id: file.id.clone() })
        .await
        .unwrap();

    // The cover's copies are normalized JPEGs; the release file retains its
    // original bytes.
    let stored = manager
        .records
        .read_cover_copy(&release.id, bae_records::CoverCopy::Browse, &manager.files)
        .await
        .unwrap()
        .expect("cover file stored");
    assert_eq!(::image::guess_format(&stored).unwrap(), ::image::ImageFormat::Jpeg);
    let decoded = ::image::load_from_memory(&stored).unwrap();
    assert_eq!((decoded.width(), decoded.height()), dimensions);
    assert_eq!(source_dir.read(&source_path), cover_bytes);

    // The row describes the stored thumbnail, a JPEG, and its coven file
    // holds the thumbnail's bytes.
    let content_type = manager.records.cover_content_type(&release.id).await.unwrap();
    assert_eq!(content_type, Some(ContentType::Jpeg));
    assert_eq!(cover_file(manager, &release.id).await.size(), stored.len() as u64);

    // The cover is made from the release file it was picked from, which it
    // names, and keeps no original of its own. Its large copy fits 1536 pixels
    // and is never larger than the picture.
    let source = manager.records.cover_source_for_test(&release.id).await.unwrap();
    assert_eq!(source, Some(bae_records::CoverSource::ReleaseFile { file_id: file.id }));
    assert!(manager.records.cover_original_file_for_test(&release.id).await.unwrap().is_none());
    let large = manager
        .records
        .read_cover_copy(&release.id, bae_records::CoverCopy::Large, &manager.files)
        .await
        .unwrap()
        .expect("large copy stored");
    assert_eq!(::image::guess_format(&large).unwrap(), ::image::ImageFormat::Jpeg);
    let large = ::image::load_from_memory(&large).unwrap();
    assert!(large.width().max(large.height()) <= 1536);
    assert!(large.width() >= decoded.width() && large.height() >= decoded.height());
}

/// A cover can be changed again and again. A coven file never changes its
/// bytes: each change stages a new file the same `covers` row references,
/// which moves the cover's version. The replaced file goes with its last
/// reference: still on this device only, a reference taken to it before
/// reads nothing.
#[tokio::test]
async fn change_cover_twice_replaces_the_cover_file() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;

    // Two visibly different release images, so the two stored thumbnails differ.
    let source_dir = TestFolder::new();
    let png = |rgb: [u8; 3]| {
        let img = ::image::RgbImage::from_pixel(400, 400, ::image::Rgb(rgb));
        let mut buf = std::io::Cursor::new(Vec::new());
        ::image::DynamicImage::ImageRgb8(img)
            .write_to(&mut buf, ::image::ImageFormat::Png)
            .unwrap();
        buf.into_inner()
    };
    let add_source = |name: &str, bytes: &[u8]| {
        source_dir.write(name, bytes);
        NewReleaseFile::new(
            &release.id,
            name,
            ContentType::Png,
            bae_records::ReleaseFileRole::Artwork,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            UtcDateTime::now(),
        )
    };
    let green = add_source("green.png", &png([20, 160, 90]));
    let red = add_source("red.png", &png([200, 40, 40]));
    manager.add_external_file_for_test(&green, &source_dir.path().join("green.png")).await.unwrap();
    manager.add_external_file_for_test(&red, &source_dir.path().join("red.png")).await.unwrap();

    let change_to = async |file: &NewReleaseFile| {
        manager
            .change_cover(&release.id, CoverSelection::ReleaseImage { file_id: file.id.clone() })
            .await
    };
    let cover_row = async || {
        manager.records.cover_source_for_test(&release.id).await.unwrap().expect("cover row stored")
    };

    let cover_version =
        async || manager.cover_ref(&release.id).await.unwrap().expect("cover stored").version;

    change_to(&green).await.unwrap();
    cover_row().await;
    let first_version = cover_version().await;
    let first_ref = cover_file(manager, &release.id).await;

    // The second change points the row that already has a cover at a new
    // file.
    change_to(&red).await.unwrap();
    cover_row().await;

    // The row names a new file, which holds the second image's bytes.
    let second_ref = cover_file(manager, &release.id).await;
    assert_ne!(
        second_ref.id(),
        first_ref.id(),
        "a replaced cover is a new file, not new bytes under the old one"
    );
    assert_ne!(cover_version().await, first_version, "the cover's version moves");
    let stored = manager
        .records
        .read_cover_image_bytes(&release.id, &manager.files)
        .await
        .unwrap()
        .expect("cover file stored");
    assert_eq!(second_ref.size(), stored.len() as u64);

    // The bytes really are the second image's, not the first's.
    assert_ne!(
        stored.len() as u64,
        first_ref.size(),
        "the two source images must produce different thumbnails for this test to mean anything"
    );

    assert!(matches!(
        manager.store.read_file(&first_ref, &bae_util::test_files::lease()).await,
        Err(coven::FileReadError::Database(coven::DbError::FileAbsent { .. }))
    ));
}

/// Replacing an uploaded cover deletes its coven file's record with its last
/// reference, and the row's new file reads the new bytes.
#[tokio::test]
async fn replacing_an_uploaded_cover_deletes_its_file_record() {
    let (test, _temp) = setup_test_manager().await;
    let manager = test.library.manager();
    connect_test_cloud(&test).await;
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    store_test_cover(manager, &release.id, b"first cover").await;
    finish_bound_uploads(manager).await;
    let first = cover_file(manager, &release.id).await;
    assert!(matches!(first.place(), coven::FilePlace::Cloud { .. }), "{:?}", first.place());
    store_test_cover(manager, &release.id, b"second cover").await;
    finish_bound_uploads(manager).await;
    let second = cover_file(manager, &release.id).await;
    assert!(matches!(second.place(), coven::FilePlace::Cloud { .. }), "{:?}", second.place());
    assert_ne!(first.id(), second.id());
    assert!(matches!(
        manager.store.file_ref(first.id()).await,
        Err(bae_store::DbError::Coven(error))
            if matches!(*error, coven::CovenError::Database(coven::DbError::FileAbsent { .. }))
    ));
    assert_eq!(
        manager.store.read_file(&second, &bae_util::test_files::lease()).await.unwrap(),
        b"second cover"
    );
}

/// Every image file is written with its preview, so one with none is a defect
/// that a slot's read reports rather than draws from the original.
#[tokio::test]
async fn an_image_file_with_no_preview_fails_a_small_read_and_still_opens_whole() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    let source_dir = TestFolder::new();
    let source_path = source_dir.path().join("scan.png");
    source_dir.write(&source_path, b"scan bytes");
    let file = NewReleaseFile::new(
        &release.id,
        "scan.png",
        ContentType::Png,
        bae_records::ReleaseFileRole::Artwork,
        coven::IdSource::new_id(&coven::UuidIds).to_string(),
        UtcDateTime::now(),
    );
    manager.add_external_file_for_test(&file, &source_path).await.unwrap();
    let slot = bae_records::GallerySource::ReleaseFile { file_id: file.id.clone() };

    let sized = manager.read_gallery_bytes(&release.id, &slot, whole(360)).await;
    let viewer = manager.read_gallery_bytes(&release.id, &slot, whole(1800)).await.unwrap();

    assert!(
        matches!(&sized, Err(LibraryError::Storage(detail)) if detail.contains("has no preview")),
        "{sized:?}"
    );
    assert_eq!(viewer, b"scan bytes", "a size above the preview's reads the file");
}

/// Write the embedded picture of `release_id` whose original is `original`,
/// with the preview `preview` says.
async fn embedded_picture(
    manager: &LibraryManager,
    release_id: &str,
    original: &[u8],
    preview: bae_records::NewEmbeddedPreview,
) -> String {
    let id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    manager
        .records
        .write_embedded_picture_for_test(bae_records::NewEmbeddedPicture {
            id: id.clone(),
            release_id: release_id.to_string(),
            hash: bae_util::fs::hash_bytes(original),
            position: 0,
            picture_type: bae_catalogs::remote_image::CoverImageType::Front,
            original: original.to_vec(),
            original_content_type: ContentType::Jpeg,
            preview,
            release_file_ids: Vec::new(),
        })
        .await
        .unwrap();
    id
}

async fn release_of(manager: &LibraryManager) -> DbRelease {
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    release
}

/// The viewer opens the original of the embedded picture a cover is made
/// from, not a copy.
#[tokio::test]
async fn a_slot_past_a_covers_copies_reads_the_embedded_picture_it_is_made_from() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let id = embedded_picture(
        manager,
        &release.id,
        b"original picture",
        bae_records::NewEmbeddedPreview::Original,
    )
    .await;
    manager
        .records
        .write_cover(bae_records::NewCover {
            picture: bae_records::NewCoverPicture::Embedded { picture_id: id },
            ..bae_records::test_fixtures::test_cover(&release.id, b"copy")
        })
        .await
        .unwrap();

    let image = manager.cover_ref(&release.id).await.unwrap().unwrap();
    let source = bae_records::GallerySource::Cover(image);
    let picture = manager.read_gallery_bytes(&release.id, &source, whole(1800)).await.unwrap();

    assert_eq!(picture, b"original picture");
}

/// A slot sized to the preview reads the preview, and a larger one the
/// original.
#[tokio::test]
async fn read_gallery_bytes_of_an_embedded_picture_reads_the_preview_then_the_original() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let id = embedded_picture(
        manager,
        &release.id,
        b"original picture",
        bae_records::NewEmbeddedPreview::Made {
            bytes: b"made preview".to_vec(),
            content_type: ContentType::Jpeg,
        },
    )
    .await;
    let slot = bae_records::GallerySource::EmbeddedPicture { picture_id: id };

    let small = manager.read_gallery_bytes(&release.id, &slot, whole(384)).await.unwrap();
    let large = manager.read_gallery_bytes(&release.id, &slot, whole(385)).await.unwrap();

    assert_eq!(small, b"made preview");
    assert_eq!(large, b"original picture");
}

/// An original that fits the preview's size is its own preview.
#[tokio::test]
async fn an_embedded_original_that_fits_is_its_own_preview() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let id = embedded_picture(
        manager,
        &release.id,
        b"small original",
        bae_records::NewEmbeddedPreview::Original,
    )
    .await;
    let slot = bae_records::GallerySource::EmbeddedPicture { picture_id: id.clone() };

    let small = manager.read_gallery_bytes(&release.id, &slot, whole(384)).await.unwrap();

    assert_eq!(small, b"small original");
    let files = manager.records.embedded_picture_files(&id).await.unwrap().unwrap();
    assert_eq!(files.preview.id(), files.original.id(), "no second file is stored");
}

/// `change_cover` of an embedded picture reads its stored original and names
/// the picture.
#[tokio::test]
async fn change_cover_of_an_embedded_picture_names_it() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let image = ::image::RgbImage::from_pixel(40, 30, ::image::Rgb([20, 160, 90]));
    let mut original = std::io::Cursor::new(Vec::new());
    ::image::DynamicImage::ImageRgb8(image)
        .write_to(&mut original, ::image::ImageFormat::Jpeg)
        .unwrap();
    let original = original.into_inner();
    let id = embedded_picture(
        manager,
        &release.id,
        &original,
        bae_records::NewEmbeddedPreview::Original,
    )
    .await;

    manager
        .change_cover(
            &release.id,
            CoverSelection::Embedded { hash: bae_util::fs::hash_bytes(&original) },
        )
        .await
        .unwrap();

    assert_eq!(
        manager.records.cover_source_for_test(&release.id).await.unwrap(),
        Some(bae_records::CoverSource::Embedded { picture_id: id })
    );
}

#[tokio::test]
async fn a_cropping_slot_of_an_embedded_picture_reads_its_preview() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let release = release_of(manager).await;
    let mut preview = std::io::Cursor::new(Vec::new());
    ::image::RgbImage::new(384, 192).write_to(&mut preview, ::image::ImageFormat::Png).unwrap();
    let preview = preview.into_inner();
    let id = embedded_picture(
        manager,
        &release.id,
        b"original picture",
        bae_records::NewEmbeddedPreview::Made {
            bytes: preview.clone(),
            content_type: ContentType::Png,
        },
    )
    .await;
    let source = bae_records::GallerySource::EmbeddedPicture { picture_id: id };
    let slot = PictureSlot { pixels: 256, fit: PictureFit::Cover };

    let read = manager.read_gallery_bytes(&release.id, &source, slot).await.unwrap();

    assert_eq!(read, preview);
}

/// The bytes of each stored picture that the share tests read.
const SHARED_SIZE: usize = 3 * 1024 * 1024;

/// Which stored picture of a release a share test's slot reads.
enum SharedRead {
    /// An image file of the release.
    ImageFile,
    /// The saved cover's copy.
    CoverCopy,
    /// The picture the cover is made from.
    CoverPicture,
}

/// Read the picture of `shared` from cloud storage, and check that the read
/// shares how far it has got and that the share goes as the read ends.
async fn a_read_from_storage_shares_how_far_it_has_got(shared: SharedRead) {
    let (test, temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let transfers = test.library.transfers();
    let storage = connect_test_cloud(&test).await;
    let scan = vec![7u8; SHARED_SIZE];
    let release = insert_local_release_with_files(
        &manager.records,
        &temp_dir,
        "scanned",
        "Scanned",
        &[("scan.jpg", scan.as_slice())],
    )
    .await;
    store_test_cover(manager, &release.id, &vec![9u8; SHARED_SIZE]).await;
    finish_bound_uploads(manager).await;
    transfers.upload_release(&release.id).await.unwrap();
    transfers.drain_uploads_expecting_work().await.unwrap();
    let file = release_files(manager, &release.id).await.remove(0);
    let picture = manager.records.cover_picture(&release.id).await.unwrap().unwrap();
    let copy = cover_file(manager, &release.id).await;
    let large = manager
        .records
        .cover_copy(&release.id, bae_records::CoverCopy::Large)
        .await
        .unwrap()
        .unwrap();
    for stored in [file.file, picture.file.id(), copy.id(), large.file.id()] {
        manager.evict_file_for_test(stored).await.unwrap();
    }
    let (source, slot) = match shared {
        SharedRead::ImageFile => {
            (bae_records::GallerySource::ReleaseFile { file_id: file.id.clone() }, whole(1800))
        }
        SharedRead::CoverCopy => (cover_source(manager, &release.id).await, whole(1000)),
        SharedRead::CoverPicture => (cover_source(manager, &release.id).await, whole(1800)),
    };

    // Each read of storage takes one permit, so the picture's read stops
    // after its first request until the test has seen its share.
    let gate = std::sync::Arc::new(tokio::sync::Semaphore::new(0));
    storage.gate_reads(gate.clone()).await;
    let mut share = manager.watch_gallery_read(&release.id, &source, slot).await.unwrap();
    assert_eq!(share.share(), None);
    let following = async {
        gate.add_permits(1);
        while share.share().is_none() {
            share.changed().await.unwrap();
        }
        let first = share.share().unwrap();
        assert!(first < 1.0, "{first}");
        gate.add_permits(100);
        share
    };

    let (read, mut share) =
        tokio::join!(manager.read_gallery_bytes(&release.id, &source, slot), following);

    assert_eq!(read.unwrap().len(), SHARED_SIZE);
    assert_eq!(share.share(), None, "the share goes as the read ends");
}

/// The gallery's source of the release's cover.
async fn cover_source(manager: &LibraryManager, release_id: &str) -> bae_records::GallerySource {
    bae_records::GallerySource::Cover(manager.cover_ref(release_id).await.unwrap().unwrap())
}

#[tokio::test]
async fn a_read_of_an_image_file_from_storage_shares_how_far_it_has_got() {
    a_read_from_storage_shares_how_far_it_has_got(SharedRead::ImageFile).await;
}

#[tokio::test]
async fn a_read_of_a_covers_copy_from_storage_shares_how_far_it_has_got() {
    a_read_from_storage_shares_how_far_it_has_got(SharedRead::CoverCopy).await;
}

#[tokio::test]
async fn a_read_of_a_covers_picture_from_storage_shares_how_far_it_has_got() {
    a_read_from_storage_shares_how_far_it_has_got(SharedRead::CoverPicture).await;
}
