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

/// The pictures of one catalog. `source_name` is the service's proper name
/// (*Cover Art Archive*, *Discogs*). `listed` is false while this device has no
/// stored list of the release's catalog pictures: the group then holds at most
/// the saved cover, and the app shows the name with its spinner until the
/// list arrives.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCatalogPictures {
    pub catalog: BridgeCatalog,
    pub source_name: String,
    pub listed: bool,
    pub pictures: Vec<BridgeReleasePicture>,
}

/// A release's pictures by group: the saved cover when no picture below is
/// it, the image files, the embedded pictures and the catalogs.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallery {
    pub cover: Option<BridgeReleasePicture>,
    pub files: Vec<BridgeReleasePicture>,
    pub embedded: Vec<BridgeReleasePicture>,
    pub catalogs: Vec<BridgeCatalogPictures>,
    /// Whether a catalog links the release, which the Mac's sheet words as
    /// *No linked release* when it does not.
    pub catalog_linked: bool,
}

/// One value the read delivered: the release it answered, and its gallery, or
/// none once the library holds no such release.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallerySnapshot {
    pub release_id: Option<String>,
    pub gallery: Option<BridgeReleaseGallery>,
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

impl BridgeReleaseGallerySnapshot {
    pub(crate) fn from_core(snapshot: bae_views::ReleaseGallerySnapshot) -> Self {
        let bae_views::ReleaseGallerySnapshot { release_id, gallery } = snapshot;
        let gallery = release_id.as_deref().zip(gallery).map(|(release_id, gallery)| {
            let pictures = |pictures: Vec<bae_views::ReleasePicture>| {
                pictures
                    .into_iter()
                    .map(|picture| BridgeReleasePicture::from_core(release_id, picture))
                    .collect::<Vec<_>>()
            };
            BridgeReleaseGallery {
                cover: gallery
                    .cover
                    .map(|cover| BridgeReleasePicture::from_core(release_id, cover)),
                files: pictures(gallery.files),
                embedded: pictures(gallery.embedded),
                catalogs: gallery
                    .catalogs
                    .into_iter()
                    .map(|group| BridgeCatalogPictures {
                        source_name: group.catalog.cover_source_name().to_string(),
                        catalog: BridgeCatalog::from_core(group.catalog),
                        listed: group.listed,
                        pictures: pictures(group.pictures),
                    })
                    .collect(),
                catalog_linked: gallery.catalog_linked,
            }
        });
        Self { release_id, gallery }
    }
}
