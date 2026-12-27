//! A release's gallery, grouped by source: the saved cover when no picture is
//! it, the image files, the embedded pictures and, on a desktop, one group for
//! each catalog. A phone downloads no catalog's pictures, so its gallery types
//! have nothing about a catalog.

use bae_bridge_shared::*;

/// What names one picture of a release's gallery, which the app words from
/// the pieces: core sends no prose about a picture.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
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
/// pictures, `image` says where its bytes come from, and `choice` says whether
/// it is the release's saved cover, or what saving it as the cover selects.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleasePicture {
    pub key: BridgeCoverKey,
    pub image: BridgeCoverImageSource,
    pub name: BridgePictureName,
    pub choice: BridgeCoverChoice,
}

/// The pictures of one source: its kind, how many there are, and, on a
/// desktop, whether the device is still waiting for them. A group waits while
/// this device has no stored list of the release's catalog pictures: it then
/// holds at most the saved cover, and the app shows the group's name with its
/// spinner until the list arrives.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleasePictureGroup {
    pub kind: BridgeGalleryGroupKind,
    pub count: u32,
    #[cfg(desktop)]
    pub waiting: bool,
    /// The page on Discogs that the group's Discogs data notice opens; `None`
    /// shows no notice.
    pub discogs_page: Option<url::Url>,
    pub pictures: Vec<BridgeReleasePicture>,
}

/// The picture a release's gallery shows, the source it is in, its place among
/// all its pictures counted from zero, how many there are, and the pictures
/// around it. A lone picture has no neighbours.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseShown {
    pub picture: BridgeReleasePicture,
    pub group: BridgeGalleryGroupKind,
    pub position: u32,
    pub total: u32,
    pub neighbours: Option<BridgeGalleryNeighbours>,
    /// The page on Discogs that the notice beside the picture opens; `None`
    /// shows no notice.
    pub discogs_page: Option<url::Url>,
}

/// A release's pictures in the groups to draw, the sheet's order: the saved
/// cover when no picture is it, the image files, the embedded pictures and
/// each catalog on a desktop. A source with nothing to show has no group. On a
/// desktop, `pending` names the catalogs whose list is still to arrive and
/// that have no picture, which only the lightbox's strip names, each with a
/// spinner, and `waiting` is whether a catalog's list is still to arrive.
/// `shown` is the picture the request focused, or the release's cover, or the
/// first.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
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
    /// Whether the lightbox keeps the line of Discogs' data notice under each
    /// picture's name, as it does when a group has the notice.
    pub keeps_discogs_line: bool,
    pub shown: Option<BridgeReleaseShown>,
}

/// What a read of a release's gallery was asked: whose pictures, and the
/// picture the person focused.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseGalleryRequest {
    pub release_id: String,
    pub focus: Option<BridgeCoverKey>,
}

/// One value the read delivered: the request it answered, and its gallery, or
/// none once the library holds no such release. A read for no release
/// delivers nothing.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseGallerySnapshot {
    pub request: BridgeReleaseGalleryRequest,
    pub gallery: Option<BridgeReleaseGallery>,
}
