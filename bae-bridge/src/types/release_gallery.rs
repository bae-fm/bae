//! A release's gallery, grouped by source, on every platform: the saved cover
//! when no picture is it, the image files, the embedded pictures and one group
//! for each catalog.

use super::*;

/// What names one picture of a release's gallery, which the app words from
/// the pieces: core sends no prose about a picture.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePictureName {
    /// The release's saved cover.
    Cover,
    /// An image file, by its name.
    File { name: String },
    /// A picture embedded in the tags of the release's audio: what the tag
    /// that first holds it says it shows, and the number of audio files that
    /// hold it.
    Embedded { picture_type: BridgeCoverImageType, file_count: u32 },
    /// A picture a catalog offered, by what it shows.
    Catalog { label: BridgeCoverLabel },
}

/// One picture of a release's gallery. `key` identifies it among the gallery's
/// pictures, `image` says where its bytes come from, and `selection` says what
/// saving it as the release's cover selects, none for the saved cover itself.
/// `is_cover` is true for the picture the release's saved cover is.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleasePicture {
    pub key: BridgeCoverKey,
    pub image: BridgeCoverImageSource,
    pub name: BridgePictureName,
    pub selection: Option<BridgeCoverSelection>,
    pub is_cover: bool,
}

/// The pictures of one source: its kind, how many there are, and whether the
/// device is still waiting for them. A group waits while this device has no
/// stored list of the release's catalog pictures: it then holds at most the
/// saved cover, and the app shows the group's name with its spinner until the
/// list arrives.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleasePictureGroup {
    pub kind: BridgeGalleryGroupKind,
    pub count: u32,
    pub waiting: bool,
    pub pictures: Vec<BridgeReleasePicture>,
}

/// A release's pictures in the groups to draw, the sheet's order: the saved
/// cover when no picture is it, the image files, the embedded pictures and
/// each catalog. A source with nothing to show and nothing awaited has no
/// group. `shown` is the picture the request focused, or the release's cover,
/// or the first.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallery {
    pub groups: Vec<BridgeReleasePictureGroup>,
    /// Whether a catalog links the release, which the Mac's sheet words as
    /// *No linked release* when it does not.
    pub catalog_linked: bool,
    pub shown: Option<BridgeGalleryShown>,
}

/// One value the read delivered: the release and focus it answered, and its
/// gallery, or none once the library holds no such release.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallerySnapshot {
    pub release_id: Option<String>,
    pub focus: Option<BridgeCoverKey>,
    pub gallery: Option<BridgeReleaseGallery>,
}

impl BridgeCoverKey {
    /// The key of a release picture of core.
    pub(crate) fn of_picture(key: bae_views::PictureKey) -> Self {
        match key {
            bae_views::PictureKey::Saved => Self::Saved,
            bae_views::PictureKey::File(file_id) => Self::File { file_id },
            bae_views::PictureKey::Embedded(hash) => Self::Embedded { hash },
            bae_views::PictureKey::Remote(url) => Self::Remote { url },
        }
    }

    /// The key of a release picture that this key names.
    pub(crate) fn into_picture(self) -> bae_views::PictureKey {
        match self {
            Self::Saved => bae_views::PictureKey::Saved,
            Self::File { file_id } => bae_views::PictureKey::File(file_id),
            Self::Embedded { hash } => bae_views::PictureKey::Embedded(hash),
            Self::Remote { url } => bae_views::PictureKey::Remote(url),
        }
    }
}

impl BridgeReleasePicture {
    fn from_core(release_id: &str, picture: bae_views::ReleasePicture) -> Self {
        let release_image = |source| BridgeCoverImageSource::ReleaseImage {
            release_id: release_id.to_string(),
            source: BridgeGallerySource::from_core(source),
        };
        let (key, image, name, selection) = match picture.kind {
            bae_views::ReleasePictureKind::Saved { image } => (
                BridgeCoverKey::Saved,
                release_image(bae_records::GallerySource::Cover(image)),
                BridgePictureName::Cover,
                None,
            ),
            bae_views::ReleasePictureKind::File { file_id, name } => (
                BridgeCoverKey::File { file_id: file_id.clone() },
                release_image(bae_records::GallerySource::ReleaseFile { file_id: file_id.clone() }),
                BridgePictureName::File { name },
                Some(BridgeCoverSelection::ReleaseImage { file_id }),
            ),
            bae_views::ReleasePictureKind::Embedded {
                picture_id,
                hash,
                picture_type,
                file_count,
            } => (
                BridgeCoverKey::Embedded { hash: hash.clone() },
                release_image(bae_records::GallerySource::EmbeddedPicture { picture_id }),
                BridgePictureName::Embedded {
                    picture_type: BridgeCoverImageType::from_core(picture_type),
                    file_count,
                },
                Some(BridgeCoverSelection::EmbeddedCover { hash }),
            ),
            bae_views::ReleasePictureKind::Catalog { cover } => (
                BridgeCoverKey::Remote { url: cover.image.url.clone() },
                BridgeCoverImageSource::Remote {
                    image: BridgeRemoteImageSet::from_core(cover.image.clone()),
                },
                BridgePictureName::Catalog { label: BridgeCoverLabel::from_core(cover.label) },
                Some(BridgeCoverSelection::RemoteCover {
                    selection: BridgeRemoteCoverSelection {
                        image: BridgeRemoteImageSet::from_core(cover.image),
                        source: BridgeCatalog::from_core(cover.source),
                    },
                }),
            ),
        };
        Self { key, image, name, selection, is_cover: picture.is_cover }
    }
}

impl BridgeReleaseGallery {
    pub(crate) fn from_core(release_id: &str, gallery: bae_views::ReleaseGallery) -> Self {
        let group = |kind, waiting, pictures: Vec<bae_views::ReleasePicture>| {
            (waiting || !pictures.is_empty()).then(|| BridgeReleasePictureGroup {
                kind,
                count: pictures.len() as u32,
                waiting,
                pictures: pictures
                    .into_iter()
                    .map(|picture| BridgeReleasePicture::from_core(release_id, picture))
                    .collect(),
            })
        };
        let groups =
            group(BridgeGalleryGroupKind::Cover, false, gallery.cover.into_iter().collect())
                .into_iter()
                .chain(group(BridgeGalleryGroupKind::ReleaseFiles, false, gallery.files))
                .chain(group(BridgeGalleryGroupKind::Embedded, false, gallery.embedded))
                .chain(gallery.catalogs.into_iter().filter_map(|catalog| {
                    let kind = BridgeGalleryGroupKind::Catalog {
                        source_name: catalog.catalog.cover_source_name().to_string(),
                    };
                    group(kind, !catalog.listed, catalog.pictures)
                }))
                .collect();
        Self {
            groups,
            catalog_linked: gallery.catalog_linked,
            shown: gallery
                .shown
                .map(|shown| BridgeGalleryShown::from_core(shown, BridgeCoverKey::of_picture)),
        }
    }
}

impl BridgeReleaseGallerySnapshot {
    pub(crate) fn from_core(snapshot: bae_views::ReleaseGallerySnapshot) -> Self {
        let bae_views::ReleaseGallerySnapshot { request, gallery } = snapshot;
        let (release_id, focus) = match request {
            Some(request) => (Some(request.release_id), request.focus),
            None => (None, None),
        };
        let gallery = release_id
            .as_deref()
            .zip(gallery)
            .map(|(release_id, gallery)| BridgeReleaseGallery::from_core(release_id, gallery));
        Self { release_id, focus: focus.map(BridgeCoverKey::of_picture), gallery }
    }
}
