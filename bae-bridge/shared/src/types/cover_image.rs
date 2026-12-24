use super::*;

/// Where the app reads a cover's bytes from. Every source carries the
/// identity of its bytes, so the app caches the image it drew under that
/// identity and does not read the file to learn whether it changed.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoverImageSource {
    /// The cover of the library release imported from the folder's files.
    Library {
        image: BridgeImageRef,
    },
    /// A slot of a library release's image strip: its saved cover or one of
    /// its image files, read by `fetch_release_image`.
    ReleaseImage {
        release_id: String,
        source: BridgeGallerySource,
    },
    Remote {
        image: BridgeRemoteImageSet,
    },
    /// An image file of the folder, at the version the scan read.
    Local {
        file: BridgeFileVersion,
    },
    /// A picture embedded in the tags of a candidate's audio, by its hash.
    Embedded {
        candidate_key: Vec<u8>,
        hash: String,
    },
}

/// One version of a file on disk: its absolute path, and the size and
/// modification time (nanoseconds since the Unix epoch) that tell the bytes
/// there from whatever is written at that path later. Mirror of bae-import's
/// `FileVersion`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFileVersion {
    /// Its path as coven's bytes (`coven::path_bytes`), which the app opens
    /// the file from.
    pub path: Vec<u8>,
    pub size: u64,
    pub modified_at_ns: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoverSelection {
    ReleaseImage { file_id: String },
    RemoteCover { selection: BridgeRemoteCoverSelection },
    EmbeddedCover { hash: String },
}

/// What one picture of a picker is to its cover.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoverChoice {
    /// The picture is the cover.
    Cover,
    /// Saving `selection` makes the picture the cover.
    Offered { selection: BridgeCoverSelection },
}

impl BridgeCoverChoice {
    /// The choice of a picture that `selection` would make the cover.
    pub fn of(is_cover: bool, selection: BridgeCoverSelection) -> Self {
        if is_cover {
            Self::Cover
        } else {
            Self::Offered { selection }
        }
    }
}

/// What names one cover of a picker: the saved cover, a catalog's image by
/// its address, an image file by its id, or an embedded picture by its hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeCoverKey {
    Saved,
    Remote { url: String },
    File { file_id: String },
    Embedded { hash: String },
}
