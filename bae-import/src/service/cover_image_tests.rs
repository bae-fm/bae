//! The cover an import picks from its folder's images and its files'
//! embedded pictures.

use super::*;
use crate::cover_art::PreparedCover;
use crate::folder_scanner::ScannedFile;
use crate::service::tests::*;

#[tokio::test]
async fn explicit_bmp_cover_is_rejected() {
    let test = setup_import_service().await;
    let bmp = test.temp.path().join("cover.bmp");
    let jpg = test.temp.path().join("front.jpg");
    test.temp.write(&bmp, b"bmp bytes");
    test.temp.write(&jpg, b"jpg bytes");
    let discovered = vec![
        artwork(ScannedFile::new(bmp.clone(), "cover.bmp".to_string(), 9, 1)),
        artwork(ScannedFile::new(jpg.clone(), "front.jpg".to_string(), 9, 1)),
    ];

    let error = folder_cover(&discovered, "cover.bmp").unwrap_err();
    assert!(matches!(error, crate::ImportError::LocalCover { .. }));
}

fn artwork(file: ScannedFile) -> crate::folder_scanner::CandidateFile {
    crate::folder_scanner::CandidateFile { file, role: crate::folder_scanner::FileRole::Artwork }
}

/// A damaged image is never a cover, even under the name a selection gives:
/// the pick names the artwork the folder offers, and this file is not any.
#[tokio::test]
async fn a_damaged_image_is_never_picked_as_the_cover() {
    let test = setup_import_service().await;
    let front = test.temp.path().join("front.png");
    test.temp.write(&front, [0u8; 64]);
    let discovered = vec![crate::folder_scanner::CandidateFile {
        file: ScannedFile::new(front, "front.png".to_string(), 64, 1),
        role: crate::folder_scanner::FileRole::DamagedImage,
    }];

    let error = folder_cover(&discovered, "front.png").unwrap_err();
    assert!(matches!(error, crate::ImportError::LocalCover { .. }));
}

fn test_jpeg() -> Vec<u8> {
    let image = ::image::RgbImage::from_pixel(1, 1, ::image::Rgb([0, 0, 0]));
    let mut jpeg = std::io::Cursor::new(Vec::new());
    image.write_to(&mut jpeg, ::image::ImageFormat::Jpeg).unwrap();
    jpeg.into_inner()
}

fn embedded_picture(id: &str, release_file_ids: Vec<String>) -> bae_records::NewEmbeddedPicture {
    let picture = crate::file_tag_snapshot::EmbeddedPictureFact::test_jpeg(test_jpeg());
    bae_records::NewEmbeddedPicture {
        id: id.to_string(),
        release_id: "release".to_string(),
        hash: picture.hash,
        position: 0,
        picture_type: bae_catalogs::remote_image::CoverImageType::Front,
        original: picture.data,
        original_content_type: picture.content_type,
        preview: bae_records::NewEmbeddedPreview::Original,
        release_file_ids,
    }
}

fn snapshot_with_picture(hash: Option<&str>) -> crate::file_tag_snapshot::FileTagSnapshot {
    crate::file_tag_snapshot::FileTagSnapshot {
        scan_generation: 1,
        file_edit_revision: 0,
        files: Vec::new(),
        pictures: hash
            .map(|hash| crate::file_tag_snapshot::EmbeddedPictureFact {
                hash: hash.to_string(),
                content_type: bae_util::content_type::ContentType::Jpeg,
                data: vec![1, 2, 3],
            })
            .into_iter()
            .collect(),
    }
}

#[test]
fn an_embedded_cover_is_a_picture_the_snapshot_holds() {
    let key = crate::CandidateKey::test("album");
    let selection = PreparedCover::Embedded("front".into());
    let snapshot = snapshot_with_picture(Some("front"));
    let cover = ImportCover::selected(Some(selection.clone()), Some(&snapshot), &key).unwrap();
    assert!(matches!(cover, Some(ImportCover::Embedded { hash }) if hash == "front"));

    for snapshot in
        [Some(snapshot_with_picture(Some("other"))), Some(snapshot_with_picture(None)), None]
    {
        let error = ImportCover::selected(Some(selection.clone()), snapshot.as_ref(), &key)
            .err()
            .expect("no other picture stands in for the named one");
        assert!(matches!(error, crate::ImportError::Internal { .. }));
    }
}

/// A picture only audio the import leaves out holds is still a row of the
/// release, so the cover made from it names that row and keeps no original.
#[tokio::test]
async fn an_embedded_cover_from_left_out_audio_names_a_picture_row_not_an_original() {
    let test = setup_import_service().await;
    let picture = embedded_picture("picture-id", Vec::new());

    let cover = ImportCover::Embedded { hash: picture.hash.clone() }
        .made(
            &test.service.pictures,
            &[],
            std::slice::from_ref(&picture),
            &std::collections::HashMap::new(),
            "release",
            &test.service.diagnostics,
        )
        .await
        .unwrap();

    assert!(matches!(
        cover.picture,
        NewCoverPicture::Embedded { picture_id } if picture_id == "picture-id"
    ));
}
