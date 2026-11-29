//! What a person changes about an artist from its page.

/// What an artist's edit does to its picture.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeArtistPictureChange {
    /// The picture stays as it is.
    Keep,
    /// The picture becomes the image in `bytes`, which core downscales.
    Replace { bytes: Vec<u8> },
    /// The artist has no picture.
    Remove,
}

impl BridgeArtistPictureChange {
    pub(crate) fn into_core(self) -> bae_library::ArtistPictureChange {
        match self {
            Self::Keep => bae_library::ArtistPictureChange::Keep,
            Self::Replace { bytes } => bae_library::ArtistPictureChange::Replace(bytes),
            Self::Remove => bae_library::ArtistPictureChange::Remove,
        }
    }
}

/// Which artist's name a merge keeps.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeKeptName {
    /// The name of the artist whose page the merge started on.
    This,
    /// The name of the artist the person picked to merge with.
    Other,
}

impl BridgeKeptName {
    pub(crate) fn into_core(self) -> bae_records::KeptName {
        match self {
            Self::This => bae_records::KeptName::This,
            Self::Other => bae_records::KeptName::Other,
        }
    }
}
