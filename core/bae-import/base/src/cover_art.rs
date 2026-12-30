//! The cover a candidate is committed with, and the rules that pick it from
//! the folder's images and its files' embedded artwork. What catalogs serve
//! — the covers, their image sets, the cache that reads them — is
//! [`bae_catalogs::remote_image`].

use crate::folder_scanner::ScannedFile;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{CoverEntry, RemoteImageSet};
use bae_diagnostics::kind_only_error;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_util::content_type_hint::ContentTypeHint;

/// Where a cover's bytes are read from — a remote address, a file the folder
/// holds, the candidate's stored file-tag snapshot, or the library. Every
/// source names the identity its bytes have, so a reader can cache what it
/// drew under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverImageSource {
    /// The cover of the library release imported from the folder's files.
    Library {
        image: bae_records::ImageRef,
    },
    /// A slot of a library release's own image strip: its saved cover or one
    /// of its image files, which core reads from wherever the release keeps
    /// them.
    ReleaseImage {
        release_id: String,
        source: bae_records::GallerySource,
    },
    Remote {
        image: RemoteImageSet,
    },
    /// A picture of the import list: an image file of the folder or artwork
    /// in its tags, which core makes copies of for a screen.
    Import(ImportPicture),
}

/// A picture of the import list: a file of a candidate's folder, or a picture
/// embedded in the tags of its audio files. A screen asks core for it at a
/// pixel size, and core reads the file the scan read, at its version, so a file
/// the person replaced is another picture.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportPicture {
    /// An image file of the folder, at the version the scan read.
    Folder { file: crate::folder_scanner::FileVersion },
    /// A picture embedded in the tags of the candidate's audio files, by the
    /// SHA-256 of its bytes. The bytes are not here: a list row names the
    /// picture, and the reader that draws it fetches them from the
    /// candidate's snapshot by `candidate` and `hash`.
    Embedded { candidate: crate::CandidateKey, hash: String },
}

impl ImportPicture {
    /// What names the picture's bytes: the kind of picture and, for a file of
    /// the folder, its version, which changes when the person replaces the
    /// file; for an embedded picture, its hash.
    pub fn identity(&self) -> String {
        match self {
            Self::Folder { file } => {
                format!("folder image {:?} {} {}", file.path, file.size, file.modified_at_ns)
            }
            Self::Embedded { hash, .. } => format!("tag picture {hash}"),
        }
    }
}

/// User's cover art selection for an import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverSelection {
    /// A catalog's image, and the catalog for attribution. The import
    /// commits the original; the downscaled copies are what smaller slots
    /// showing the selection draw.
    Remote(bae_catalogs::remote_image::RemoteImageSet, Catalog),
    /// Local file in the album folder (relative path from album root)
    Local(String),
    /// A picture embedded in the folder's audio, by its hash.
    Embedded(String),
}

/// Why a cover was refused: it names something the candidate's scan did not
/// store, or an image in a format no cover can be. A cover is one of the
/// folder's images in a cover's format or one of the pictures its tags hold,
/// as the scan read them, and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CoverRefusal {
    #[error("the folder holds no file {file_id}")]
    NotInFolder { file_id: String },
    #[error("{file_id} is not one of the folder's images")]
    NotAnImage { file_id: String },
    #[error("{file_id} is an image in a format a cover can't be")]
    NotACover { file_id: String },
    #[error("the tags read hold no picture {hash}")]
    NoTagArtwork { hash: String },
}

kind_only_error!(CoverRefusal { NotInFolder, NotAnImage, NotACover, NoTagArtwork });

/// Why a picture could not be read.
#[derive(Debug, thiserror::Error)]
pub enum PictureError {
    /// The file is no image of a candidate the import list holds: it left the
    /// list or its folder after the screen asked, or was never one of them.
    #[error("{0} is not an image of a candidate in the import list")]
    NotInImport(String),
    /// The file is not the version the scan read: the person changed it
    /// since, and a copy of it would be kept under the old version.
    #[error("{} changed after its import candidate was scanned", .0.display())]
    ChangedSinceScan(std::path::PathBuf),
    #[error("opening {} failed: {error}", path.display())]
    Open { path: std::path::PathBuf, error: std::io::Error },
    /// The opened file's modification time could not be read to compare it
    /// with the scan's.
    #[error(transparent)]
    ModifiedTime(#[from] crate::folder_scanner::FolderScanError),
    #[error(transparent)]
    Pictures(#[from] bae_pictures::PicturesError),
    /// The header of a copy, which says its size, did not give it: `copy`
    /// names the copy.
    #[error("reading the size of the {copy}: {reason}")]
    CopySize { copy: String, reason: String },
    #[error(transparent)]
    Task(#[from] coven::task::TaskFailed),
    #[error(transparent)]
    Db(#[from] bae_store::DbError),
    #[error(transparent)]
    NoArt(#[from] CoverRefusal),
}

impl TypedError for PictureError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            PictureError {
                NotInImport,
                ChangedSinceScan,
                Open,
                ModifiedTime,
                Pictures,
                CopySize,
                Task,
                Db,
                NoArt
            }
        ));
        match self {
            Self::Open { error, .. } => error.record(fields),
            Self::ModifiedTime(error) => error.record(fields),
            Self::Pictures(error) => error.record(fields),
            Self::Task(failed) => failed.record(fields),
            Self::Db(error) => error.record(fields),
            Self::NoArt(refusal) => refusal.record(fields),
            Self::NotInImport(_) | Self::ChangedSinceScan(_) | Self::CopySize { .. } => {}
        }
    }
}

/// The fetch of a pick's cover that put a picture in a draft.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PickFetch {
    /// Which fetch, which tells a person's pick made while it ran that the
    /// picture it brought is the one to replace.
    pub fetch_id: String,
    /// The entry of the pick's covers that gave the picture, which says
    /// whether another list of covers has it too. The picture of an unlisted
    /// Discogs page has an address that does not name the page.
    pub entry: CoverEntry,
}

/// The cover a candidate's draft holds: a [`CoverSelection`] with whatever
/// the import needs to store it without asking anyone again. A catalog's
/// image carries the bytes fetched for it, so no draft holds a remote cover
/// the import would have to fetch; an image the folder holds needs nothing
/// beyond its name.
#[derive(Clone, Debug, PartialEq)]
pub enum PreparedCover {
    /// A catalog's image, the catalog for attribution, and the original's
    /// bytes as that catalog served them.
    Remote {
        image: RemoteImageSet,
        source: Catalog,
        fetched: bae_catalogs::remote_image::RemoteImage,
        /// The fetch of a pick's cover that brought the picture; `None` for a
        /// cover a person chose.
        pick_fetch: Option<PickFetch>,
    },
    /// Local file in the album folder (relative path from album root)
    Local(String),
    /// A picture embedded in the folder's audio, by its hash.
    Embedded(String),
}

impl PreparedCover {
    /// The fetch of a pick's cover that brought the picture.
    pub fn pick_fetch(&self) -> Option<&PickFetch> {
        match self {
            Self::Remote { pick_fetch, .. } => pick_fetch.as_ref(),
            Self::Local(_) | Self::Embedded(_) => None,
        }
    }

    /// What the cover names, without the bytes it carries.
    pub fn selection(&self) -> CoverSelection {
        match self {
            Self::Remote { image, source, .. } => CoverSelection::Remote(image.clone(), *source),
            Self::Local(file_id) => CoverSelection::Local(file_id.clone()),
            Self::Embedded(hash) => CoverSelection::Embedded(hash.clone()),
        }
    }
}

/// The cover a candidate will be committed with, and where to draw it from.
///
/// The selection is the candidate's stored one — what the scan read off the
/// folder, what its identification fetched, or what the person chose. A
/// candidate with none stored commits with no cover, so there is no such
/// thing here as a cover that only a reader knows about.
///
/// One image, not a preview and a thumbnail: a remote image carries its
/// catalog's downscaled copies, and the size a slot draws at picks among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverChoice {
    /// A catalog's image, with every copy the catalog serves of it.
    Remote { image: RemoteImageSet, source: Catalog },
    /// One of the folder's own images, named by its relative path and drawn
    /// from where it sits on disk.
    Local { file_id: String, file: crate::folder_scanner::FileVersion },
    /// A picture stored in the candidate's file-tag snapshot, named by its
    /// hash and drawn from the bytes the snapshot holds, which both the pane
    /// and the list render. The choice names the picture without holding its
    /// bytes.
    Embedded { candidate: crate::CandidateKey, hash: String },
}

impl CoverChoice {
    /// What the choice names, without the image it draws.
    pub fn selection(&self) -> CoverSelection {
        match self {
            Self::Remote { image, source } => CoverSelection::Remote(image.clone(), *source),
            Self::Local { file_id, .. } => CoverSelection::Local(file_id.clone()),
            Self::Embedded { hash, .. } => CoverSelection::Embedded(hash.clone()),
        }
    }

    /// Where the choice's bytes are drawn from.
    pub fn into_image(self) -> CoverImageSource {
        match self {
            Self::Remote { image, .. } => CoverImageSource::Remote { image },
            Self::Local { file, .. } => {
                CoverImageSource::Import(crate::ImportPicture::Folder { file })
            }
            Self::Embedded { candidate, hash } => {
                CoverImageSource::Import(crate::ImportPicture::Embedded { candidate, hash })
            }
        }
    }
}

/// The cover a draft read from its files' tags is committed with: the picture
/// of the first audio file in play order that embeds one, its front cover
/// else its first, when its bytes are an image the import can store. Folder
/// artwork remains the candidate's source-neutral fallback.
pub fn embedded_cover_selection(
    snapshot: &crate::file_tag_snapshot::FileTagSnapshot,
) -> Option<PreparedCover> {
    use bae_catalogs::remote_image::CoverImageType;
    let pictures =
        snapshot.files.iter().find(|fact| !fact.pictures.is_empty())?.pictures.as_slice();
    let picked = pictures
        .iter()
        .find(|picture| picture.picture_type == CoverImageType::Front)
        .unwrap_or(&pictures[0]);
    Some(PreparedCover::Embedded(picked.hash.clone()))
}

/// The cover a folder holds for itself, first of:
///
/// 1. a folder image named as the front cover (`cover`, `folder`, `front`;
///    see [`conventional_artwork_name`]) — the image the folder's owner put
///    there to be the cover;
/// 2. the artwork its own audio embeds — `embedded`, the selection the
///    file-tag snapshot names;
/// 3. any other folder image, by [`default_local_cover_file`]'s order.
///
/// `None` when the folder has none of them.
///
/// One rule, run wherever a candidate's cover comes from its folder: the
/// scan that creates its state stores it.
pub fn folder_cover<'a>(
    embedded: Option<PreparedCover>,
    artwork: impl IntoIterator<Item = &'a ScannedFile>,
) -> Option<PreparedCover> {
    let artwork = artwork.into_iter().collect::<Vec<_>>();
    front_cover_file(artwork.iter().copied())
        .map(local_selection)
        .or(embedded)
        .or_else(|| default_local_cover_file(artwork).map(local_selection))
}

/// The file of the folder the cover rules pick when the scan reads no tags:
/// what [`folder_cover`] picks with nothing embedded. The scan stores it with
/// the folder's files (`scan_candidate.blank_cover_file`), where the blank
/// draft reads it.
pub fn blank_cover_file<'a>(artwork: impl IntoIterator<Item = &'a ScannedFile>) -> Option<String> {
    let artwork = artwork.into_iter().collect::<Vec<_>>();
    front_cover_file(artwork.iter().copied())
        .or_else(|| default_local_cover_file(artwork))
        .map(|file| file.relative_path.clone())
}

/// The cover applying a folder's file tags selects: the tags' embedded
/// artwork, unless the folder holds an image named as the front cover, which
/// [`folder_cover`] ranks ahead of it. `None` when the tags embed nothing, so
/// applying them leaves the candidate's cover as it is.
pub fn file_tags_cover<'a>(
    embedded: Option<PreparedCover>,
    artwork: impl IntoIterator<Item = &'a ScannedFile>,
) -> Option<PreparedCover> {
    embedded.map(|embedded| front_cover_file(artwork).map(local_selection).unwrap_or(embedded))
}

/// The folder image named as the front cover, by [`artwork_order`] among
/// several.
pub fn front_cover_file<'a>(
    files: impl IntoIterator<Item = &'a ScannedFile>,
) -> Option<&'a ScannedFile> {
    files
        .into_iter()
        .filter(|file| {
            ContentTypeHint::path_is_supported_cover(&file.version.path)
                && conventional_artwork_name(file).is_some()
        })
        .min_by(|left, right| artwork_order(left, right))
}

pub fn local_selection(file: &ScannedFile) -> PreparedCover {
    PreparedCover::Local(file.relative_path.clone())
}

/// Select the folder image used when no source supplies artwork. Every caller
/// shares this ordering; only the selected file's later use differs.
pub fn default_local_cover_file<'a>(
    files: impl IntoIterator<Item = &'a ScannedFile>,
) -> Option<&'a ScannedFile> {
    files
        .into_iter()
        .filter(|file| ContentTypeHint::path_is_supported_cover(&file.version.path))
        .min_by(|left, right| artwork_order(left, right))
}

pub fn artwork_order(left: &ScannedFile, right: &ScannedFile) -> std::cmp::Ordering {
    let left_name = left.relative_path.to_lowercase();
    let right_name = right.relative_path.to_lowercase();
    match (conventional_artwork_name(left), conventional_artwork_name(right)) {
        (Some(left_artwork), Some(right_artwork)) => left_artwork
            .cmp(&right_artwork)
            .then_with(|| left.version.size.cmp(&right.version.size))
            .then_with(|| left.relative_path.cmp(&right.relative_path)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => left
            .version
            .size
            .cmp(&right.version.size)
            .then_with(|| left_name.cmp(&right_name))
            .then_with(|| left.relative_path.cmp(&right.relative_path)),
    }
}

pub fn conventional_artwork_name(file: &ScannedFile) -> Option<String> {
    let stem = std::path::Path::new(&file.relative_path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| {
            stem.trim_start_matches(|character: char| {
                character.is_ascii_digit() || !character.is_alphanumeric()
            })
            .to_lowercase()
        })?;
    let mut words =
        stem.split(|character: char| !character.is_alphanumeric()).filter(|word| !word.is_empty());
    let first = words.next()?;
    let names_front_artwork = ["cover", "folder", "front"].contains(&first);
    let names_non_front_artwork = words
        .any(|word| ["back", "rear", "disc", "cd", "booklet", "inlay", "inside"].contains(&word));
    (names_front_artwork && !names_non_front_artwork).then_some(stem)
}

#[cfg(test)]
#[path = "cover_art_tests.rs"]
pub mod tests;
