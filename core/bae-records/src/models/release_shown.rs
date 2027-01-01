//! What a release is called, where its files are and what its gallery holds:
//! the facts of a release that each surface words and draws its own way.

use super::{CoverSource, ImageRef};

/// What a release is called where a list of an album's releases names it.
/// Each surface words it in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseName {
    /// The name the person gave it.
    Named(String),
    /// No name: its year and media, whichever it states.
    Described { year: Option<i32>, media: Vec<bae_types::pressing::MediaCount> },
    /// No name and nothing to describe it by: its place among the album's
    /// releases, counted from one.
    Numbered(i64),
}

impl ReleaseName {
    /// The stored `release_name`, else the year and media it states, else its
    /// place among the album's releases.
    pub fn of(
        release_name: Option<&str>,
        year: Option<i32>,
        media: &[bae_types::pressing::MediaCount],
        release_number: i64,
    ) -> Self {
        match release_name {
            Some(name) => Self::Named(name.to_string()),
            None if year.is_some() || !media.is_empty() => {
                Self::Described { year, media: media.to_vec() }
            }
            None => Self::Numbered(release_number),
        }
    }
}

/// Where a release's files are: on this computer, when it keeps the library,
/// or on the other device that has not sent it them yet; elsewhere, on the one device that holds its originals, or in storage, where every
/// device reads them, with whether this device keeps its own copy of every
/// file (pinned).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseStorageState {
    /// This computer, which keeps the library, has the files: the person's
    /// originals, and the ones that another computer sent. Every other device
    /// reads them from it.
    OnThisComputer {
        /// The files whose originals this computer can't read.
        unavailable: Option<crate::UnavailableOriginals>,
    },
    /// This other device alone has the release's audio, which it keeps local or
    /// has not sent to storage yet.
    OnOtherDevice(bae_store::OtherDevice),
    /// A file storage doesn't hold yet, with no audio on another device alone:
    /// the release plays here from its originals, uploading or not.
    OnOneDevice,
    /// Every file is in storage, read through coven's cache or storage.
    InStorage {
        /// Whether this device keeps every file of it offline.
        pinned: bool,
    },
}

/// The state of a release whose files this device doesn't keep for the library
/// and whose audio no other device alone has: whether storage holds every file,
/// and whether this device pins every file.
/// [`ReleaseStorage::state`](crate::release_storage::ReleaseStorage::state)
/// gives the state wherever the library is. Only a file in storage is
/// pinned, so a release storage lacks a file of is never pinned whole.
pub fn storage_state(stored: bool, pinned: bool) -> ReleaseStorageState {
    if stored {
        ReleaseStorageState::InStorage { pinned }
    } else {
        ReleaseStorageState::OnOneDevice
    }
}

/// One slot in a release's lightbox gallery. Read by id — there is no filesystem
/// path.
#[derive(Debug, Clone)]
pub struct GalleryItem {
    /// List identity only — `"cover"`, else the release-file id. The id used to
    /// *fetch* lives in `source`.
    pub id: String,
    pub label: GalleryLabel,
    pub source: GalleryItemSource,
}

/// Where a gallery slot's bytes come from: the release's cover, read by its
/// [`ImageRef`], or one of its image files, read by its file id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalleryItemSource {
    Cover(ImageRef),
    ReleaseFile { file_id: String },
}

/// What a gallery slot is called. The surface words the cover; a file is
/// called by its original filename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GalleryLabel {
    Cover,
    File { name: String },
}

/// Whether a cover from `source` is an entry of its own in the release's
/// gallery. A cover made from one of the release's image files is that file's
/// entry; one made from art in an audio file, or that keeps a catalog image of
/// its own, is none of the release's image files.
pub fn cover_is_its_own_entry(source: Option<&CoverSource>) -> bool {
    matches!(source, Some(CoverSource::Original | CoverSource::Embedded { .. }))
}

/// A release's gallery: the cover first, then each of its image files
/// (`images`, each as its file id and original filename). A cover made from
/// one of the image files is that file's entry, named Cover, so the picture
/// shows once; a cover made from art in an audio file, or that keeps a catalog
/// image of its own, is an entry of its own.
pub fn release_gallery<'a>(
    cover: Option<&ImageRef>,
    cover_source: Option<&CoverSource>,
    images: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<GalleryItem> {
    let mut gallery = Vec::new();
    let cover_file = match (cover, cover_source) {
        (Some(cover), _) if cover_is_its_own_entry(cover_source) => {
            gallery.push(GalleryItem {
                id: "cover".to_string(),
                label: GalleryLabel::Cover,
                source: GalleryItemSource::Cover(cover.clone()),
            });
            None
        }
        (_, Some(CoverSource::ReleaseFile { file_id })) => {
            gallery.push(GalleryItem {
                id: file_id.clone(),
                label: GalleryLabel::Cover,
                source: GalleryItemSource::ReleaseFile { file_id: file_id.clone() },
            });
            Some(file_id.as_str())
        }
        _ => None,
    };
    // An image file has no stable bae path: the lightbox fetches its bytes by
    // file id, and coven reads them from wherever they are: the user's own
    // file on the one device holding it, the cache once it is in storage.
    for (id, original_filename) in images.into_iter().filter(|(id, _)| Some(*id) != cover_file) {
        gallery.push(GalleryItem {
            id: id.to_string(),
            label: GalleryLabel::File { name: original_filename.to_string() },
            source: GalleryItemSource::ReleaseFile { file_id: id.to_string() },
        });
    }
    gallery
}
