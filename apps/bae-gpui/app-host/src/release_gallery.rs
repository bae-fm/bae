//! The pictures of a sample release, as core's read of its cover gallery answers them.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeCoverLabel, BridgeCoverSelection, BridgeGalleryGroupKind, BridgeGallerySource,
    BridgePictureName, BridgeReleaseGallery, BridgeReleaseGalleryRequest, BridgeReleasePicture,
    BridgeReleasePictureGroup, BridgeRemoteCoverSelection, BridgeRemoteImageSet,
};
use bae_gpui_fixtures::release_gallery::show;

/// The release whose pictures these are.
pub const RELEASE: &str = "release-test";
/// The sides a picture is asked for at in a window at scale 1: the lightbox's thumbnail, the
/// tile, the preview and the lightbox's own.
pub const PIXELS: [f32; 4] = [112., 224., 600., 1200.];

/// One picture of the sample release.
#[derive(Clone)]
pub struct Sample {
    pub picture: BridgeReleasePicture,
    pub group: BridgeGalleryGroupKind,
}

/// The release file `id`, which the library shows under its filename.
pub fn file(id: &str, is_cover: bool) -> Sample {
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::File { file_id: id.into() },
        image: BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE.into(),
            source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        },
        name: BridgePictureName::File { name: format!("{id}.png") },
        choice: BridgeCoverChoice::of(
            is_cover,
            BridgeCoverSelection::ReleaseImage { file_id: id.into() },
        ),
    };
    Sample { picture, group: BridgeGalleryGroupKind::ReleaseFiles }
}

/// A picture Discogs offers, showing `picture_type`.
pub fn discogs(name: &str, picture_type: BridgeCoverImageType) -> Sample {
    let url = format!("https://images.example/{name}.png");
    let image = BridgeRemoteImageSet { url: url.clone(), downscaled: Vec::new() };
    let selection =
        BridgeRemoteCoverSelection { image: image.clone(), source: BridgeCatalog::Discogs };
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::Remote { url },
        image: BridgeCoverImageSource::Remote { image },
        name: BridgePictureName::Catalog {
            label: BridgeCoverLabel::Lead { release_group: false, picture_type },
        },
        choice: BridgeCoverChoice::Offered {
            selection: BridgeCoverSelection::RemoteCover { selection },
        },
    };
    let group = BridgeGalleryGroupKind::Catalog { source_name: "Discogs".into() };
    Sample { picture, group }
}

/// The gallery core reads for `samples`, showing the one `focus` names.
pub fn gallery(samples: &[Sample], focus: &BridgeCoverKey) -> BridgeReleaseGallery {
    let mut groups: Vec<BridgeReleasePictureGroup> = Vec::new();
    for sample in samples {
        match groups.iter_mut().find(|group| group.kind == sample.group) {
            Some(group) => {
                group.count += 1;
                group.pictures.push(sample.picture.clone());
            }
            None => groups.push(BridgeReleasePictureGroup {
                kind: sample.group.clone(),
                count: 1,
                waiting: false,
                discogs_page: None,
                pictures: vec![sample.picture.clone()],
            }),
        }
    }
    let cover = samples.iter().find(|sample| sample.picture.choice == BridgeCoverChoice::Cover);
    let mut gallery = BridgeReleaseGallery {
        groups,
        pending: Vec::new(),
        catalog_linked: true,
        waiting: false,
        cover: cover.map(|sample| sample.picture.key.clone()),
        shows_strip: samples.len() > 1,
        keeps_discogs_line: false,
        shown: None,
    };
    show(&mut gallery, focus);
    gallery
}

pub fn request(focus: Option<BridgeCoverKey>) -> BridgeReleaseGalleryRequest {
    BridgeReleaseGalleryRequest { release_id: RELEASE.into(), focus }
}
