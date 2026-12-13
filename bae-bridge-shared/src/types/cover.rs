use super::BridgeCoverKey;

impl BridgeCoverKey {
    /// The key of a cover of a candidate's picker or of a release editor's
    /// image.
    pub fn from_core(key: bae_import::CoverKey) -> Self {
        match key {
            bae_import::CoverKey::Remote(url) => Self::Remote { url },
            bae_import::CoverKey::File(file_id) => Self::File { file_id },
            bae_import::CoverKey::Embedded(hash) => Self::Embedded { hash },
        }
    }
}

impl BridgeCoverKey {
    /// The key of a cover of a candidate's picker that this key names, which
    /// the saved cover does not name.
    pub fn into_import(self) -> Option<bae_import::CoverKey> {
        match self {
            Self::Saved => None,
            Self::Remote { url } => Some(bae_import::CoverKey::Remote(url)),
            Self::File { file_id } => Some(bae_import::CoverKey::File(file_id)),
            Self::Embedded { hash } => Some(bae_import::CoverKey::Embedded(hash)),
        }
    }
}
