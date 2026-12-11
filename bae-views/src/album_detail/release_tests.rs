use super::*;
use bae_records::GalleryItemSource;

/// The rows of a release with no tracks, files, cover or transfers.
fn detail_raw() -> bae_records::DbReleaseDetail {
    bae_records::DbReleaseDetail {
        release: bae_records::DbRelease::new_test("album-id", "release-id"),
        total_duration_ms: 0,
        files: bae_records::DbReleaseFiles {
            files: Vec::new(),
            images: Vec::new(),
            others: Vec::new(),
            count: 0,
            total_size: 0,
            source_audio: None,
        },
        records: Vec::new(),
        pinned: false,
        remote: false,
        upload: None,
        cover: None,
        release_number: 1,
    }
}

/// The storage actions of a release that offers none.
fn no_storage_actions() -> bae_transfers::DbStorageActions {
    bae_transfers::DbStorageActions {
        offered: bae_transfers::DbStorageActionFlags {
            upload: false,
            pin: false,
            unpin: false,
            move_to_this_device: false,
            cancel_only: false,
        },
        transitioning: false,
    }
}

fn image_file(id: &str, name: &str) -> bae_records::DbFile {
    bae_records::DbFile {
        id: id.to_string(),
        release_id: "release-id".to_string(),
        original_filename: name.to_string(),
        file_size: 10,
        content_type: bae_util::content_type::ContentType::Jpeg,
        role: bae_records::ReleaseFileRole::Artwork,
        source_audio: None,
        file: coven::FileId(uuid::Uuid::nil()),
        stored: true,
        created_at: time::UtcDateTime::now(),
    }
}

/// The gallery of a release with two image files, whose cover is
/// `cover_source`.
fn gallery_of(cover_source: Option<&str>, has_cover: bool) -> ReleaseDetail {
    let made_from = || bae_records::DbReleaseCover {
        version: "v1".to_string(),
        source: match cover_source {
            Some(file_id) => bae_records::CoverSource::ReleaseFile { file_id: file_id.to_string() },
            None => bae_records::CoverSource::Original,
        },
    };
    let mut raw = detail_raw();
    raw.files.images = vec![image_file("back", "back.jpg"), image_file("front", "front.jpg")];
    raw.cover = has_cover.then(made_from);
    let cover = has_cover.then(|| bae_records::ImageRef {
        id: "release-id".to_string(),
        version: "v1".to_string(),
        image_type: bae_records::LibraryImageType::Cover,
    });
    let ctx = ReleaseResolveCtx { cover };
    ReleaseDetail::from_raw(raw, None, no_storage_actions(), &ctx)
}

/// A cover that keeps a picture of its own is a slot beside the release's
/// image files.
#[test]
fn a_cover_with_a_picture_of_its_own_is_a_gallery_slot_before_the_image_files() {
    let detail = gallery_of(None, true);

    let labels: Vec<_> = detail.gallery_items.iter().map(|item| item.label.clone()).collect();
    assert_eq!(
        labels,
        [
            GalleryLabel::Cover,
            GalleryLabel::File { name: "back.jpg".to_string() },
            GalleryLabel::File { name: "front.jpg".to_string() },
        ]
    );
    assert!(matches!(detail.gallery_items[0].source, GalleryItemSource::Cover(_)));
}

/// A cover made from one of the release's image files is that file's slot, so
/// the picture shows once, first and as the cover.
#[test]
fn a_cover_made_from_an_image_file_shows_once_as_that_files_slot() {
    let detail = gallery_of(Some("front"), true);

    let slots: Vec<_> =
        detail.gallery_items.iter().map(|item| (item.id.clone(), item.label.clone())).collect();
    assert_eq!(
        slots,
        [
            ("front".to_string(), GalleryLabel::Cover),
            ("back".to_string(), GalleryLabel::File { name: "back.jpg".to_string() }),
        ]
    );
    assert_eq!(
        detail.gallery_items[0].source,
        GalleryItemSource::ReleaseFile { file_id: "front".to_string() }
    );
}

/// A release with no cover shows only its image files.
#[test]
fn a_release_with_no_cover_has_a_slot_for_each_image_file() {
    let detail = gallery_of(None, false);

    assert_eq!(detail.gallery_items.len(), 2);
}
