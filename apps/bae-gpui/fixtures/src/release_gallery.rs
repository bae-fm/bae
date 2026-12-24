//! The sample release's pictures, which the boards of the cover gallery and the lightbox list.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeCoverLabel, BridgeCoverSelection, BridgeGalleryGroupKind, BridgeGalleryNeighbours,
    BridgeGallerySource, BridgeImageRef, BridgeLibraryImageType, BridgePictureName,
    BridgeReleaseGallery, BridgeReleasePicture, BridgeReleasePictureGroup, BridgeReleaseShown,
    BridgeRemoteCoverSelection, BridgeRemoteImageSet,
};

/// The sample album, whose cover the board's saved picture is.
pub const ALBUM: &str = "Low Tide Hours";

/// One state of the sample release's pictures.
#[derive(Clone, Copy)]
pub struct GallerySample {
    pub cover: SampleCover,
    pub embedded: bool,
    pub catalogs: SampleCatalogs,
}

impl Default for GallerySample {
    fn default() -> Self {
        Self { cover: SampleCover::File, embedded: true, catalogs: SampleCatalogs::Listed }
    }
}

/// Which picture the release's cover is.
#[derive(Clone, Copy, PartialEq)]
pub enum SampleCover {
    File,
    Catalog,
    Orphan,
}

/// What the gallery has of the catalogs' pictures.
#[derive(Clone, Copy, PartialEq)]
pub enum SampleCatalogs {
    Listed,
    /// The lookup runs, with no catalog's list yet.
    Awaited,
    /// Discogs's list is still to arrive.
    Waiting,
    Failed,
    Unlinked,
}

/// The picture of the release file `id`.
pub fn release_file(id: &str) -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage {
        release_id: "release".into(),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
    }
}

/// The library's own copy of the release's cover.
pub fn saved_picture() -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage {
        release_id: "release".into(),
        source: BridgeGallerySource::Cover {
            image: BridgeImageRef {
                id: "release".into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            },
        },
    }
}

/// The pictures of a group, each with what the board's picture of it is named.
fn pictures(
    sample: GallerySample,
) -> Vec<(BridgeGalleryGroupKind, Vec<(BridgeReleasePicture, &'static str)>)> {
    let picture = |key, image, name, choice| BridgeReleasePicture { key, image, name, choice };
    let mut groups = Vec::new();
    if sample.cover == SampleCover::Orphan {
        let name = BridgePictureName::Cover;
        let saved = picture(BridgeCoverKey::Saved, saved_picture(), name, BridgeCoverChoice::Cover);
        groups.push((BridgeGalleryGroupKind::Cover, vec![(saved, ALBUM)]));
    }
    let files = [
        ("front.jpg", ALBUM),
        ("back.jpg", "Low Tide Hours back"),
        ("booklet.jpg", "Low Tide Hours booklet"),
        ("disc.jpg", "Low Tide Hours disc"),
    ];
    let files = files.map(|(file, art)| {
        let selection = BridgeCoverSelection::ReleaseImage { file_id: file.into() };
        let name = BridgePictureName::File { name: file.into() };
        let key = BridgeCoverKey::File { file_id: file.into() };
        let choice = BridgeCoverChoice::Offered { selection };
        (picture(key, release_file(file), name, choice), art)
    });
    groups.push((BridgeGalleryGroupKind::ReleaseFiles, files.into()));
    if sample.embedded {
        let embedded = [
            (BridgeCoverImageType::Front, 8, ALBUM),
            (BridgeCoverImageType::Back, 1, "Low Tide Hours back"),
        ];
        let embedded = embedded.map(|(picture_type, file_count, art)| {
            let hash = format!("{picture_type:?}");
            let image = BridgeCoverImageSource::ReleaseImage {
                release_id: "release".into(),
                source: BridgeGallerySource::EmbeddedPicture { picture_id: hash.clone() },
            };
            let name = BridgePictureName::Embedded { picture_type, file_count };
            let selection = BridgeCoverSelection::EmbeddedCover { hash: hash.clone() };
            let key = BridgeCoverKey::Embedded { hash };
            let choice = BridgeCoverChoice::Offered { selection };
            (picture(key, image, name, choice), art)
        });
        groups.push((BridgeGalleryGroupKind::Embedded, embedded.into()));
    }
    if sample.catalogs == SampleCatalogs::Listed {
        use BridgeCoverImageType::{Back, Booklet, Front, Liner, Medium, Spine, Tray};
        let listed: [(&str, BridgeCatalog, &[BridgeCoverImageType]); 2] = [
            (
                "Cover Art Archive",
                BridgeCatalog::MusicBrainz,
                &[Front, Back, Booklet, Booklet, Medium, Tray, Spine, Liner],
            ),
            ("Discogs", BridgeCatalog::Discogs, &[Front, Back, Booklet, Booklet, Booklet]),
        ];
        for (source, catalog, types) in listed {
            let pictures = types.iter().enumerate().map(|(place, picture_type)| {
                let art = match picture_type {
                    Booklet | Liner => "Low Tide Hours booklet",
                    Medium => "Low Tide Hours disc",
                    Back | Tray | Spine => "Low Tide Hours back",
                    _ => ALBUM,
                };
                let url = format!("https://example.invalid/{source}/{place}");
                let image = BridgeRemoteImageSet { url: url.clone(), downscaled: Vec::new() };
                let label = BridgeCoverLabel::Gallery {
                    types: vec![*picture_type],
                    comment: String::new(),
                };
                let selection = BridgeCoverSelection::RemoteCover {
                    selection: BridgeRemoteCoverSelection { image: image.clone(), source: catalog },
                };
                let key = BridgeCoverKey::Remote { url };
                let image = BridgeCoverImageSource::Remote { image };
                let name = BridgePictureName::Catalog { label };
                let choice = BridgeCoverChoice::Offered { selection };
                (picture(key, image, name, choice), art)
            });
            let kind = BridgeGalleryGroupKind::Catalog { source_name: source.into() };
            groups.push((kind, pictures.collect()));
        }
    }
    groups
}

/// The release's gallery as core would read it, showing its saved cover, and each of its
/// pictures with what the board's picture of it is named.
pub fn release_gallery(
    sample: GallerySample,
) -> (BridgeReleaseGallery, Vec<(BridgeCoverImageSource, &'static str)>) {
    let mut groups = pictures(sample);
    let cover = match sample.cover {
        SampleCover::File => BridgeCoverKey::File { file_id: "front.jpg".into() },
        SampleCover::Catalog => {
            BridgeCoverKey::Remote { url: "https://example.invalid/Discogs/0".into() }
        }
        SampleCover::Orphan => BridgeCoverKey::Saved,
    };
    let mut art = Vec::new();
    for (_, pictures) in &mut groups {
        for (picture, name) in pictures {
            // The board draws the album's own artwork for the saved cover.
            if picture.key == cover {
                picture.choice = BridgeCoverChoice::Cover;
                *name = ALBUM;
            }
            art.push((picture.image.clone(), *name));
        }
    }
    let all: Vec<_> = groups
        .iter()
        .flat_map(|(kind, pictures)| pictures.iter().map(move |(picture, _)| (kind, picture)))
        .collect();
    let at = all.iter().position(|(_, picture)| picture.key == cover).expect("the cover is listed");
    let neighbor = |step: usize| all[(at + step) % all.len()].1.key.clone();
    let shown = BridgeReleaseShown {
        picture: all[at].1.clone(),
        group: all[at].0.clone(),
        position: at as u32,
        total: all.len() as u32,
        neighbours: Some(BridgeGalleryNeighbours {
            previous: neighbor(all.len() - 1),
            next: neighbor(1),
        }),
    };
    let mut groups: Vec<_> = groups
        .into_iter()
        .map(|(kind, pictures)| BridgeReleasePictureGroup {
            kind,
            count: pictures.len() as u32,
            waiting: false,
            pictures: pictures.into_iter().map(|(picture, _)| picture).collect(),
        })
        .collect();
    if sample.catalogs == SampleCatalogs::Waiting {
        groups.push(BridgeReleasePictureGroup {
            kind: BridgeGalleryGroupKind::Catalog { source_name: "Discogs".into() },
            count: 0,
            waiting: true,
            pictures: Vec::new(),
        });
    }
    let gallery = BridgeReleaseGallery {
        groups,
        pending: Vec::new(),
        catalog_linked: sample.catalogs != SampleCatalogs::Unlinked,
        waiting: sample.catalogs == SampleCatalogs::Waiting,
        cover: Some(cover),
        shows_strip: true,
        shown: Some(shown),
    };
    (gallery, art)
}
