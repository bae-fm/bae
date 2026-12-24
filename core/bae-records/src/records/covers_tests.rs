//! A release's cover names the picture it is made from and keeps two copies
//! of it, each a coven file in a namespace of its own.

use super::*;
use crate::test_fixtures::storage_listing::insert_file;
use crate::test_fixtures::{ALBUM_A, RELEASE_A};
use bae_catalogs::catalog::Catalog;
use bae_types::picture_slot::{PictureFit, PictureSlot};
use bae_util::content_type::ContentType;

const IMAGE_FILE: &str = "5b0e2f47-83a1-4d63-9f4e-0c7d6a1b2e93";
const AUDIO_FILE: &str = "9c41d2aa-0f6e-4b1d-8e2a-37f5c0b8d614";
const PICTURE: &str = "2f7d4e10-6b3a-4c58-a9d1-5e8b0c3f7a46";

async fn library() -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (db, folder) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_releases(&records, ALBUM_A, "Album", &[RELEASE_A]).await;
    insert_file(&db, &folder, (IMAGE_FILE, RELEASE_A, "scans/front.jpg", 10)).await;
    insert_file(&db, &folder, (AUDIO_FILE, RELEASE_A, "01.flac", 20)).await;
    (db, folder)
}

fn embedded_picture(id: &str, hash: &str, position: u32) -> NewEmbeddedPicture {
    NewEmbeddedPicture {
        id: id.to_string(),
        release_id: RELEASE_A.to_string(),
        hash: hash.to_string(),
        position,
        picture_type: bae_catalogs::remote_image::CoverImageType::Front,
        original: b"original picture".to_vec(),
        original_content_type: ContentType::Jpeg,
        preview: NewEmbeddedPreview::Original,
        release_file_ids: vec![AUDIO_FILE.to_string()],
    }
}

fn cover(picture: NewCoverPicture, browse: &str, large: &str) -> NewCover {
    NewCover {
        release_id: RELEASE_A.to_string(),
        picture,
        copies: CoverCopies {
            browse: browse.as_bytes().to_vec(),
            large: large.as_bytes().to_vec(),
            content_type: ContentType::Jpeg,
        },
    }
}

fn catalog_image(bytes: &[u8], catalog: Catalog, url: &str) -> NewCoverPicture {
    NewCoverPicture::Original { bytes: bytes.to_vec(), catalog, url: url.to_string() }
}

async fn read(db: &bae_store::Store, file: Option<coven::FileRef>) -> Option<Vec<u8>> {
    let file = file?;
    let lease = bae_store::lease_one(db.test_sources().files()).await;
    Some(db.read_file(&file, &lease).await.unwrap())
}

#[tokio::test]
async fn a_cover_made_from_a_release_file_names_it_and_keeps_no_original() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);

    records
        .write_cover(cover(
            NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();

    let row = records.cover_source_for_test(RELEASE_A).await.unwrap().expect("the cover row");
    assert_eq!(row, CoverSource::ReleaseFile { file_id: IMAGE_FILE.to_string() });
    let browse =
        records.cover_copy(RELEASE_A, CoverCopy::Browse).await.unwrap().map(|copy| copy.file);
    let large =
        records.cover_copy(RELEASE_A, CoverCopy::Large).await.unwrap().map(|copy| copy.file);
    assert_eq!(read(&db, browse).await.unwrap(), b"browse");
    assert_eq!(read(&db, large).await.unwrap(), b"large");
    assert!(records.cover_original_file_for_test(RELEASE_A).await.unwrap().is_none());
}

#[tokio::test]
async fn a_cover_made_from_an_embedded_picture_names_it_and_keeps_no_original() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records.write_embedded_picture_for_test(embedded_picture(PICTURE, "hash-a", 0)).await.unwrap();

    records
        .write_cover(cover(
            NewCoverPicture::Embedded { picture_id: PICTURE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();

    let row = records.cover_source_for_test(RELEASE_A).await.unwrap().expect("the cover row");
    assert_eq!(row, CoverSource::Embedded { picture_id: PICTURE.to_string() });
    assert!(records.cover_original_file_for_test(RELEASE_A).await.unwrap().is_none());
    let browse =
        records.cover_copy(RELEASE_A, CoverCopy::Browse).await.unwrap().map(|copy| copy.file);
    assert_eq!(read(&db, browse).await.unwrap(), b"browse");
    let picture = records.cover_picture(RELEASE_A).await.unwrap().expect("the cover's picture");
    assert_eq!(read(&db, Some(picture.file)).await.unwrap(), b"original picture");
}

#[tokio::test]
async fn deleting_the_release_deletes_its_embedded_pictures_and_their_files() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records.write_embedded_picture_for_test(embedded_picture(PICTURE, "hash-a", 0)).await.unwrap();
    records
        .write_cover(cover(
            NewCoverPicture::Embedded { picture_id: PICTURE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();
    assert!(records.embedded_picture_files(PICTURE).await.unwrap().is_some());

    crate::test_fixtures::delete_release(&records, RELEASE_A).await;

    assert!(records.embedded_picture_files(PICTURE).await.unwrap().is_none());
    assert!(records.cover_source_for_test(RELEASE_A).await.unwrap().is_none());
}

#[tokio::test]
async fn a_release_holds_one_embedded_picture_for_each_set_of_bytes() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records.write_embedded_picture_for_test(embedded_picture(PICTURE, "hash-a", 0)).await.unwrap();

    let again = records
        .write_embedded_picture_for_test(embedded_picture(
            "7a1c9e52-3d84-4f06-b2a7-91c5d0e8f3b4",
            "hash-a",
            1,
        ))
        .await;

    assert!(again.is_err());
    assert_eq!(
        records.embedded_picture_id(RELEASE_A, "hash-a").await.unwrap().as_deref(),
        Some(PICTURE)
    );
}

#[tokio::test]
async fn a_cover_with_a_picture_of_its_own_keeps_it_as_its_original() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);

    records
        .write_cover(cover(
            catalog_image(b"original", Catalog::Discogs, "https://images.example/front.jpg"),
            "browse",
            "large",
        ))
        .await
        .unwrap();

    let row = records.cover_source_for_test(RELEASE_A).await.unwrap().expect("the cover row");
    assert_eq!(row, CoverSource::Original);
    let original = records.cover_original_file_for_test(RELEASE_A).await.unwrap();
    assert_eq!(read(&db, original).await.unwrap(), b"original");
    assert_eq!(
        records.cover_catalog_image_for_test(RELEASE_A).await.unwrap(),
        Some(("discogs".to_string(), "https://images.example/front.jpg".to_string()))
    );
}

#[tokio::test]
async fn a_cover_made_from_a_release_picture_names_no_catalog_image() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);

    records
        .write_cover(cover(
            NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();

    assert_eq!(records.cover_catalog_image_for_test(RELEASE_A).await.unwrap(), None);
}

#[tokio::test]
async fn a_new_cover_replaces_the_source_and_both_copies() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records
        .write_cover(cover(
            catalog_image(b"old original", Catalog::MusicBrainz, "https://archive.example/old"),
            "old browse",
            "old large",
        ))
        .await
        .unwrap();
    let version_before = records.cover_version(RELEASE_A).await.unwrap();

    records
        .write_cover(cover(
            NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            "new browse",
            "new large",
        ))
        .await
        .unwrap();

    let row = records.cover_source_for_test(RELEASE_A).await.unwrap().expect("the cover row");
    assert_eq!(row, CoverSource::ReleaseFile { file_id: IMAGE_FILE.to_string() });
    assert!(records.cover_original_file_for_test(RELEASE_A).await.unwrap().is_none());
    let browse =
        records.cover_copy(RELEASE_A, CoverCopy::Browse).await.unwrap().map(|copy| copy.file);
    assert_eq!(read(&db, browse).await.unwrap(), b"new browse");
    assert_ne!(records.cover_version(RELEASE_A).await.unwrap(), version_before);
}

#[tokio::test]
async fn a_release_with_no_cover_has_no_row_and_no_files() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);

    assert!(records.cover_source_for_test(RELEASE_A).await.unwrap().is_none());
    assert!(records.cover_copy(RELEASE_A, CoverCopy::Large).await.unwrap().is_none());
    assert!(records.cover_original_file_for_test(RELEASE_A).await.unwrap().is_none());
}

/// A cover's copy, an artist's image and a cover's version are each read as
/// one statement.
#[tokio::test]
async fn each_picture_is_one_statement() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records
        .write_cover(cover(
            NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();

    let counter = db.track_work_for_test().await.unwrap();
    assert!(records.cover_copy(RELEASE_A, CoverCopy::Large).await.unwrap().is_some());
    assert_eq!(counter.take().app_read_statements, 1);
    assert!(records.person_picture("missing-artist").await.unwrap().is_none());
    assert_eq!(counter.take().app_read_statements, 1);
    assert!(records.cover_version(RELEASE_A).await.unwrap().is_some());
    assert_eq!(counter.take().app_read_statements, 1);
}

/// A cover states the format of its copies.
#[tokio::test]
async fn a_cover_states_the_format_of_its_copies() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    records
        .write_cover(cover(
            NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            "browse",
            "large",
        ))
        .await
        .unwrap();

    let statement = files::OneCoverVersionParams { release: RELEASE_A.to_string() };
    let row = db.read_row(statement).await.unwrap();

    assert_eq!(row.cover.content_type, ContentType::Jpeg.as_str());
}

fn png_of(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(width, height).write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[tokio::test]
async fn a_cropping_slot_reads_the_large_copy_when_the_browse_copy_is_too_short() {
    let (db, _folder) = library().await;
    let records = crate::test_fixtures::test_records(&db);
    let (browse, large) = (png_of(768, 512), png_of(1536, 1024));
    records
        .write_cover(NewCover {
            release_id: RELEASE_A.to_string(),
            picture: NewCoverPicture::ReleaseFile { file_id: IMAGE_FILE.to_string() },
            copies: CoverCopies {
                browse: browse.clone(),
                large: large.clone(),
                content_type: ContentType::Png,
            },
        })
        .await
        .unwrap();
    let cover = crate::cover_ref_at(RELEASE_A, "v1".to_string());
    let read = |fit| {
        records.read_image_bytes(
            &cover,
            Some(PictureSlot { pixels: 640, fit }),
            db.test_sources().files(),
        )
    };

    assert_eq!(read(PictureFit::Cover).await.unwrap(), Some(large));
    assert_eq!(read(PictureFit::Contain).await.unwrap(), Some(browse));
}
