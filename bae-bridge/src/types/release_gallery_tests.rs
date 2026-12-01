use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverLabel, CoverStanding, RemoteCover, RemoteImageSet};

fn catalog_picture(url: &str, is_cover: bool) -> bae_views::ReleasePicture {
    bae_views::ReleasePicture {
        kind: bae_views::ReleasePictureKind::Catalog {
            cover: RemoteCover {
                image: RemoteImageSet::original(url.to_string()),
                label: CoverLabel::Lead { release_group: false },
                source: Catalog::MusicBrainz,
                standing: CoverStanding::Stated,
            },
        },
        is_cover,
    }
}

/// Each picture is keyed, sourced and selected by what it is: a file by its
/// id from the release's own copy, an embedded picture by its hash, a catalog's
/// picture by its address from the catalog, and the saved cover by neither a
/// selection nor a file.
#[test]
fn each_picture_is_keyed_sourced_and_selected_by_what_it_is() {
    let gallery = bae_views::ReleaseGallery {
        cover: None,
        files: vec![bae_views::ReleasePicture {
            kind: bae_views::ReleasePictureKind::File {
                file_id: "file-1".to_string(),
                name: "Back.jpg".to_string(),
            },
            is_cover: true,
        }],
        embedded: vec![bae_views::ReleasePicture {
            kind: bae_views::ReleasePictureKind::Embedded {
                picture_id: "picture-1".to_string(),
                hash: "hash-1".to_string(),
                picture_type: bae_catalogs::remote_image::CoverImageType::Front,
                file_count: 2,
            },
            is_cover: false,
        }],
        catalogs: vec![bae_views::CatalogPictures {
            catalog: Catalog::MusicBrainz,
            listed: true,
            pictures: vec![catalog_picture("https://caa.example/front", false)],
        }],
        catalog_linked: true,
    };

    let snapshot = BridgeReleaseGallerySnapshot::from_core(bae_views::ReleaseGallerySnapshot {
        release_id: Some("release-1".to_string()),
        gallery: Some(gallery),
    });

    let gallery = snapshot.gallery.expect("the release has a gallery");
    let file = &gallery.files[0];
    assert!(matches!(&file.key, BridgeCoverKey::File { file_id } if file_id == "file-1"));
    assert!(file.is_cover);
    assert!(matches!(
        &file.image,
        BridgeCoverImageSource::ReleaseImage {
            release_id,
            source: BridgeGallerySource::ReleaseFile { file_id },
        } if release_id == "release-1" && file_id == "file-1"
    ));
    assert!(matches!(
        &file.selection,
        Some(BridgeCoverSelection::ReleaseImage { file_id }) if file_id == "file-1"
    ));
    let embedded = &gallery.embedded[0];
    assert!(matches!(&embedded.key, BridgeCoverKey::Embedded { hash } if hash == "hash-1"));
    assert!(matches!(
        &embedded.name,
        BridgePictureName::Embedded { picture_type: BridgeCoverImageType::Front, file_count: 2 }
    ));
    assert!(gallery.catalog_linked);
    let group = &gallery.catalogs[0];
    assert_eq!(group.source_name, "Cover Art Archive");
    assert!(group.listed);
    let remote = &group.pictures[0];
    assert!(
        matches!(&remote.key, BridgeCoverKey::Remote { url } if url == "https://caa.example/front")
    );
    assert!(matches!(&remote.image, BridgeCoverImageSource::Remote { .. }));
    assert!(matches!(&remote.selection, Some(BridgeCoverSelection::RemoteCover { .. })));
}

/// A snapshot for no release, or for one the library lost, has no gallery.
#[test]
fn a_snapshot_without_a_release_or_a_gallery_has_no_gallery() {
    let none = BridgeReleaseGallerySnapshot::from_core(bae_views::ReleaseGallerySnapshot {
        release_id: None,
        gallery: None,
    });
    assert!(none.release_id.is_none() && none.gallery.is_none());
    let lost = BridgeReleaseGallerySnapshot::from_core(bae_views::ReleaseGallerySnapshot {
        release_id: Some("release-1".to_string()),
        gallery: None,
    });
    assert_eq!(lost.release_id.as_deref(), Some("release-1"));
    assert!(lost.gallery.is_none());
}
