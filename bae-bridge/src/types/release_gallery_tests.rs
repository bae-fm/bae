use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverLabel, CoverStanding, RemoteCover, RemoteImageSet};
use bae_types::gallery_shown::{GalleryGroup, GalleryGroupKind, GalleryShown};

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

fn file(id: &str, is_cover: bool) -> bae_views::ReleasePicture {
    bae_views::ReleasePicture {
        kind: bae_views::ReleasePictureKind::File {
            file_id: id.to_string(),
            name: format!("{id}.jpg"),
        },
        is_cover,
    }
}

fn group(
    kind: GalleryGroupKind,
    waiting: bool,
    pictures: Vec<bae_views::ReleasePicture>,
) -> GalleryGroup<bae_views::ReleasePicture> {
    GalleryGroup { kind, count: pictures.len() as u32, waiting, pictures }
}

/// The bridge passes the groups, their counts, the catalogs awaited and
/// whether any is through as core's read gave them.
#[test]
fn the_bridge_passes_the_reads_groups_counts_and_waiting_through() {
    let gallery = bae_views::ReleaseGallery {
        groups: vec![
            group(GalleryGroupKind::ReleaseFiles, false, vec![file("a", false), file("b", false)]),
            group(
                GalleryGroupKind::Catalog { source_name: "Cover Art Archive".to_string() },
                false,
                vec![catalog_picture("https://caa.example/front", true)],
            ),
        ],
        pending: vec!["Discogs".to_string()],
        waiting: true,
        catalog_linked: true,
        cover: None,
        shows_strip: true,
        shown: None,
    };

    let gallery = BridgeReleaseGallery::from_core("release-1", gallery);

    let shape: Vec<_> = gallery
        .groups
        .iter()
        .map(|group| {
            let name = match &group.kind {
                BridgeGalleryGroupKind::ReleaseFiles => "files".to_string(),
                BridgeGalleryGroupKind::Catalog { source_name } => source_name.clone(),
                other => panic!("unexpected group {other:?}"),
            };
            (name, group.count, group.waiting)
        })
        .collect();
    assert_eq!(
        shape,
        [("files".to_string(), 2, false), ("Cover Art Archive".to_string(), 1, false)]
    );
    assert_eq!(gallery.pending, ["Discogs"]);
    assert!(gallery.waiting);
}

/// Each picture is keyed, sourced and selected by what it is: a file by its
/// id from the release's own copy, an embedded picture by its hash, a catalog's
/// picture by its address from the catalog, and the saved cover by neither a
/// selection nor a file. The shown picture is named by its key, with its
/// group, place and neighbours.
#[test]
fn each_picture_is_keyed_sourced_and_selected_by_what_it_is() {
    let embedded = bae_views::ReleasePicture {
        kind: bae_views::ReleasePictureKind::Embedded {
            picture_id: "picture-1".to_string(),
            hash: "hash-1".to_string(),
            picture_type: bae_catalogs::remote_image::CoverImageType::Front,
            file_count: 2,
        },
        is_cover: false,
    };
    let mut gallery = bae_views::ReleaseGallery {
        groups: vec![
            group(GalleryGroupKind::ReleaseFiles, false, vec![file("file-1", true)]),
            group(GalleryGroupKind::Embedded, false, vec![embedded]),
            group(
                GalleryGroupKind::Catalog { source_name: "Cover Art Archive".to_string() },
                false,
                vec![catalog_picture("https://caa.example/front", false)],
            ),
        ],
        pending: vec![],
        waiting: false,
        catalog_linked: true,
        cover: None,
        shows_strip: true,
        shown: None,
    };
    let file_picture = gallery.groups[0].pictures[0].clone();
    gallery.shown = GalleryShown::of(
        &[(&GalleryGroupKind::ReleaseFiles, &file_picture)],
        1,
        |picture| picture.kind.key(),
        None,
        None,
    );
    let snapshot = BridgeReleaseGallerySnapshot::from_core(bae_views::ReleaseGallerySnapshot {
        request: bae_views::ReleaseGalleryRequest {
            release_id: "release-1".to_string(),
            focus: None,
            downloads_catalogs: true,
        },
        gallery: Some(gallery),
    });

    let gallery = snapshot.gallery.expect("the release has a gallery");
    let file = &gallery.groups[0].pictures[0];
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
    let embedded = &gallery.groups[1].pictures[0];
    assert!(matches!(&embedded.key, BridgeCoverKey::Embedded { hash } if hash == "hash-1"));
    assert!(matches!(
        &embedded.name,
        BridgePictureName::Embedded { picture_type: BridgeCoverImageType::Front, file_count: 2 }
    ));
    assert!(gallery.catalog_linked);
    let group = &gallery.groups[2];
    assert!(matches!(
        &group.kind,
        BridgeGalleryGroupKind::Catalog { source_name } if source_name == "Cover Art Archive"
    ));
    assert!(!group.waiting);
    let remote = &group.pictures[0];
    assert!(
        matches!(&remote.key, BridgeCoverKey::Remote { url } if url == "https://caa.example/front")
    );
    assert!(matches!(&remote.image, BridgeCoverImageSource::Remote { .. }));
    assert!(matches!(
        &remote.name,
        BridgePictureName::Catalog { source_name, .. } if source_name == "Cover Art Archive"
    ));
    assert!(matches!(&remote.selection, Some(BridgeCoverSelection::RemoteCover { .. })));
    let shown = gallery.shown.expect("the gallery shows a picture");
    assert!(matches!(&shown.picture.key, BridgeCoverKey::File { file_id } if file_id == "file-1"));
    assert!(matches!(shown.group, BridgeGalleryGroupKind::ReleaseFiles));
    assert_eq!((shown.position, shown.total), (0, 1));
    assert!(shown.neighbours.is_none());
}

/// A snapshot for a release the library lost has the request and no gallery.
#[test]
fn a_snapshot_for_a_lost_release_has_no_gallery() {
    let lost = BridgeReleaseGallerySnapshot::from_core(bae_views::ReleaseGallerySnapshot {
        request: bae_views::ReleaseGalleryRequest {
            release_id: "release-1".to_string(),
            focus: None,
            downloads_catalogs: true,
        },
        gallery: None,
    });
    assert_eq!(lost.request.release_id, "release-1");
    assert!(lost.gallery.is_none());
}
