//! A release's gallery, grouped by source: the saved cover when no picture is
//! it, the image files, the embedded pictures and, on a desktop, one group for
//! each catalog. A phone downloads no catalog's pictures, so its gallery types
//! have nothing about a catalog.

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
    #[cfg(desktop)]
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

/// The pictures of one source: its kind, how many there are, and, on a
/// desktop, whether the device is still waiting for them. A group waits while
/// this device has no stored list of the release's catalog pictures: it then
/// holds at most the saved cover, and the app shows the group's name with its
/// spinner until the list arrives.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleasePictureGroup {
    pub kind: BridgeGalleryGroupKind,
    pub count: u32,
    #[cfg(desktop)]
    pub waiting: bool,
    pub pictures: Vec<BridgeReleasePicture>,
}

/// The picture a release's gallery shows, the source it is in, its place among
/// all its pictures counted from zero, how many there are, and the pictures
/// around it. A lone picture has no neighbours.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseShown {
    pub picture: BridgeReleasePicture,
    pub group: BridgeGalleryGroupKind,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<BridgeGalleryNeighbours>,
}

/// A release's pictures in the groups to draw, the sheet's order: the saved
/// cover when no picture is it, the image files, the embedded pictures and
/// each catalog on a desktop. A source with nothing to show has no group. On a
/// desktop, `pending` names the catalogs whose list is still to arrive and
/// that have no picture, which only the lightbox's strip names, each with a
/// spinner, and `waiting` is whether a catalog's list is still to arrive.
/// `shown` is the picture the request focused, or the release's cover, or the
/// first.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallery {
    pub groups: Vec<BridgeReleasePictureGroup>,
    #[cfg(desktop)]
    pub pending: Vec<String>,
    /// Whether a catalog links the release, which the Mac's sheet words as
    /// *No linked release* when it does not.
    #[cfg(desktop)]
    pub catalog_linked: bool,
    #[cfg(desktop)]
    pub waiting: bool,
    /// The key of the picture that is the release's saved cover, when the
    /// gallery has one.
    pub cover: Option<BridgeCoverKey>,
    /// Whether the lightbox shows its strip.
    pub shows_strip: bool,
    pub shown: Option<BridgeReleaseShown>,
}

/// What a read of a release's gallery was asked: whose pictures, and the
/// picture the person focused.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGalleryRequest {
    pub release_id: String,
    pub focus: Option<BridgeCoverKey>,
}

/// One value the read delivered: the request it answered, and its gallery, or
/// none once the library holds no such release. A read for no release
/// delivers nothing.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseGallerySnapshot {
    pub request: BridgeReleaseGalleryRequest,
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
    /// The picture of core's, none for a catalog's when this build has no
    /// catalog picture: core sends a phone none, and one that arrives anyway
    /// is logged.
    fn from_core(release_id: &str, picture: bae_views::ReleasePicture) -> Option<Self> {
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
            #[cfg(not(desktop))]
            bae_views::ReleasePictureKind::Catalog { .. } => {
                tracing::error!("core sent a phone's gallery a catalog picture");
                return None;
            }
            #[cfg(desktop)]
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
        Some(Self { key, image, name, selection, is_cover: picture.is_cover })
    }
}

/// The kind of a group of core's gallery, none for a catalog's group when this
/// build has no catalog group, which is logged.
fn group_kind(kind: bae_types::gallery_shown::GalleryGroupKind) -> Option<BridgeGalleryGroupKind> {
    #[cfg(desktop)]
    {
        Some(BridgeGalleryGroupKind::from_core(kind))
    }
    #[cfg(not(desktop))]
    {
        let kind = BridgeGalleryGroupKind::of_phone_group(kind);
        if kind.is_none() {
            tracing::error!("core sent a phone's gallery a catalog group");
        }
        kind
    }
}

impl BridgeReleaseGallery {
    pub(crate) fn from_core(release_id: &str, gallery: bae_views::ReleaseGallery) -> Self {
        let picture = |picture| BridgeReleasePicture::from_core(release_id, picture);
        Self {
            groups: gallery
                .groups
                .into_iter()
                .filter_map(|group| {
                    Some(BridgeReleasePictureGroup {
                        kind: group_kind(group.kind)?,
                        count: group.count,
                        #[cfg(desktop)]
                        waiting: group.waiting,
                        pictures: group.pictures.into_iter().filter_map(picture).collect(),
                    })
                })
                .collect(),
            #[cfg(desktop)]
            pending: gallery.pending,
            #[cfg(desktop)]
            catalog_linked: gallery.catalog_linked,
            #[cfg(desktop)]
            waiting: gallery.waiting,
            cover: gallery.cover.map(BridgeCoverKey::of_picture),
            shows_strip: gallery.shows_strip,
            shown: gallery.shown.and_then(|shown| {
                Some(BridgeReleaseShown {
                    picture: picture(shown.picture)?,
                    group: group_kind(shown.group)?,
                    position: shown.position,
                    total: shown.total,
                    neighbours: shown.neighbours.map(|around| {
                        BridgeGalleryNeighbours::from_core(around, BridgeCoverKey::of_picture)
                    }),
                })
            }),
        }
    }
}

impl BridgeReleaseGallerySnapshot {
    pub(crate) fn from_core(snapshot: bae_views::ReleaseGallerySnapshot) -> Self {
        let bae_views::ReleaseGallerySnapshot { request, gallery } = snapshot;
        Self {
            gallery: gallery
                .map(|gallery| BridgeReleaseGallery::from_core(&request.release_id, gallery)),
            request: BridgeReleaseGalleryRequest {
                release_id: request.release_id,
                focus: request.focus.map(BridgeCoverKey::of_picture),
            },
        }
    }
}
