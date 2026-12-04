use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryImageType {
    Cover,
    /// An artist's main picture, by the artist's id.
    Artist,
    /// One picture kept for an artist, by the picture's id.
    PersonPicture,
}

impl LibraryImageType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LibraryImageType::Cover => "cover",
            LibraryImageType::Artist => "artist",
            LibraryImageType::PersonPicture => "person_picture",
        }
    }
}

impl std::str::FromStr for LibraryImageType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cover" => Ok(LibraryImageType::Cover),
            "artist" => Ok(LibraryImageType::Artist),
            "person_picture" => Ok(LibraryImageType::PersonPicture),
            other => Err(format!("Unknown library image type: {}", other)),
        }
    }
}

/// A library image's reference: kind, subject id, and content version. The id is a
/// release id for a cover and an artist id for an artist image; the version is the
/// image's version (the coven file the row references, with the device that has
/// it while it is on one device only), so it moves whenever the image's bytes do
/// and again when such a file is stored. The UI passes the whole reference back to
/// read bytes, so core dispatches to the right table rather than probe every image
/// namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRef {
    pub id: String,
    pub version: String,
    pub image_type: LibraryImageType,
}

/// Where a gallery slot's bytes come from: a cover, read by its
/// [`ImageRef`], or one of the release's image files, read by its file id.
/// The library reads a slot's bytes by it, so a surface never picks a
/// source itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GallerySource {
    Cover(ImageRef),
    ReleaseFile {
        file_id: String,
    },
    /// One of the release's embedded pictures, by its id.
    EmbeddedPicture {
        picture_id: String,
    },
}

/// The cover of the release `release_id` at `version`, as its row read it;
/// `None` when the release has no cover.
pub fn cover_ref(release_id: &str, version: Option<String>) -> Option<ImageRef> {
    version.map(|version| cover_ref_at(release_id, version))
}

/// The cover of the release `release_id` at `version`.
pub fn cover_ref_at(release_id: &str, version: String) -> ImageRef {
    ImageRef { id: release_id.to_string(), version, image_type: LibraryImageType::Cover }
}

/// The main picture of the artist `person_id` at `version`, as its row read it;
/// `None` when the artist has no main picture.
pub fn person_image_ref(person_id: &str, version: Option<String>) -> Option<ImageRef> {
    version.map(|version| ImageRef {
        id: person_id.to_string(),
        version,
        image_type: LibraryImageType::Artist,
    })
}

/// The kept picture `picture_id` of an artist at `version`, as its row read
/// it; `None` while its file has no version.
pub fn person_picture_ref(picture_id: &str, version: Option<String>) -> Option<ImageRef> {
    version.map(|version| ImageRef {
        id: picture_id.to_string(),
        version,
        image_type: LibraryImageType::PersonPicture,
    })
}

/// A picture kept for an artist, as its row records it. The bytes are a coven
/// app-provided file in the `person_images` namespace, which the row
/// references. A coven file never changes its bytes, so a picture's file is
/// never replaced.
#[derive(Debug, Clone)]
pub struct DbPersonImage {
    pub person_id: String,
    pub content_type: ContentType,
    /// The address of the source picture it copies; `None` for a picture
    /// added from a file.
    pub origin_url: Option<String>,
}

impl DbPersonImage {
    /// The row describing the image kept for `person_id`, a JPEG
    /// [`bae_util::stored_image::stored_jpeg`] made, whose bytes the write
    /// stages with coven.
    pub fn stored_jpeg(person_id: &str) -> Self {
        DbPersonImage {
            person_id: person_id.to_string(),
            content_type: ContentType::Jpeg,
            origin_url: None,
        }
    }

    /// [`Self::stored_jpeg`] for a picture copied from the source picture at
    /// `origin_url`.
    pub fn copied_from(person_id: &str, origin_url: &str) -> Self {
        DbPersonImage { origin_url: Some(origin_url.to_string()), ..Self::stored_jpeg(person_id) }
    }
}

/// What a cover is made from, as its row records it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverSource {
    /// One of the release's image files, by its release file id.
    ReleaseFile { file_id: String },
    /// One of the release's embedded pictures, by its id.
    Embedded { picture_id: String },
    /// The catalog image the person picked, which the cover keeps as its
    /// original.
    Original,
}

/// The picture a release's cover is made from, with the coven file that holds
/// it: the image file, the embedded picture's original, or the catalog image
/// the cover keeps as its original.
#[derive(Debug, Clone)]
pub struct CoverPicture {
    pub source: CoverSource,
    pub file: coven::FileRef,
}

impl CoverSource {
    /// The source a row's `source_file` and `embedded_picture` columns
    /// state: the image file or the embedded picture one of them names, or
    /// neither for a cover that keeps its own picture. The table's CHECK lets
    /// at most one be set.
    pub fn of_columns(source_file: Option<String>, embedded_picture: Option<String>) -> Self {
        match (source_file, embedded_picture) {
            (Some(file_id), _) => Self::ReleaseFile { file_id },
            (None, Some(picture_id)) => Self::Embedded { picture_id },
            (None, None) => Self::Original,
        }
    }
}

/// The copy of a cover a slot draws: the browse copy for grids and rows, the
/// large copy for the album panel, the full player and Now Playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverCopy {
    Browse,
    Large,
}

impl CoverCopy {
    /// The step the copy is made at.
    pub fn step(self) -> bae_types::picture_step::PictureStep {
        match self {
            Self::Browse => bae_types::picture_step::PictureStep::S768,
            Self::Large => bae_types::picture_step::PictureStep::S1536,
        }
    }

    /// The smaller copy that holds a slot `pixels` wide on its longer side,
    /// or the large copy for a slot above the browse copy.
    pub fn covering(pixels: u32) -> Self {
        if pixels <= u32::from(Self::Browse.step().edge()) {
            Self::Browse
        } else {
            Self::Large
        }
    }
}

/// A cover's browse copy and large copy, made from one picture, so both are
/// in one format.
#[derive(Debug, Clone)]
pub struct CoverCopies {
    pub browse: Vec<u8>,
    pub large: Vec<u8>,
    /// The format of both copies.
    pub content_type: ContentType,
}

/// A cover to write: the picture it is made from and its two copies, which
/// the caller made from that picture.
#[derive(Debug, Clone)]
pub struct NewCover {
    pub release_id: String,
    pub picture: NewCoverPicture,
    pub copies: CoverCopies,
}

/// The picture a new cover is made from.
#[derive(Debug, Clone)]
pub enum NewCoverPicture {
    /// One of the release's image files, by its release file id.
    ReleaseFile { file_id: String },
    /// One of the release's embedded pictures, by its id.
    Embedded { picture_id: String },
    /// A catalog image the cover keeps as its own original: these bytes, the
    /// catalog the image came from and its address there.
    Original { bytes: Vec<u8>, catalog: bae_catalogs::catalog::Catalog, url: String },
}

/// A preview of one image file of a release, as the import writes it: the
/// release file it is made from, and the copy's bytes and format.
#[derive(Debug, Clone)]
pub struct NewReleasePreview {
    /// The id of the release file the preview is made from.
    pub release_file_id: String,
    pub bytes: Vec<u8>,
    /// A picture with transparency makes a PNG, any other a JPEG.
    pub content_type: ContentType,
}

impl NewReleasePreview {
    /// The step a preview is made at.
    pub const STEP: bae_types::picture_step::PictureStep =
        bae_types::picture_step::PictureStep::S384;
}

/// One distinct picture the tags of a release's audio files embed, as the
/// import writes it.
#[derive(Debug, Clone)]
pub struct NewEmbeddedPicture {
    /// The picture's id, which the release's cover may name.
    pub id: String,
    pub release_id: String,
    /// The SHA-256 of the picture's bytes.
    pub hash: String,
    /// Where the picture first appears in the release's files' play order,
    /// then each tag's order, among the release's pictures, from zero.
    pub position: u32,
    /// What the tag that first holds the picture says it shows.
    pub picture_type: bae_catalogs::remote_image::CoverImageType,
    /// The picture's bytes and format.
    pub original: Vec<u8>,
    pub original_content_type: ContentType,
    pub preview: NewEmbeddedPreview,
    /// The release files, among the release's audio, whose tags hold it.
    pub release_file_ids: Vec<String>,
}

/// The copy of an embedded picture that fits 384 pixels on its longer side.
#[derive(Debug, Clone)]
pub enum NewEmbeddedPreview {
    /// The original already fits, so it is its own preview.
    Original,
    /// A copy made from the original.
    Made { bytes: Vec<u8>, content_type: ContentType },
}

impl NewEmbeddedPreview {
    /// The step a preview is made at: the release files' previews'.
    pub const STEP: bae_types::picture_step::PictureStep = NewReleasePreview::STEP;
}
