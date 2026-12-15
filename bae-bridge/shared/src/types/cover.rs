use super::BridgeCoverKey;

impl BridgeCoverKey {
    /// The key of a release editor's image.
    pub fn from_core(key: bae_import::CoverKey) -> Self {
        match key {
            bae_import::CoverKey::Remote(url) => Self::Remote { url },
            bae_import::CoverKey::File(file_id) => Self::File { file_id },
            bae_import::CoverKey::Embedded(hash) => Self::Embedded { hash },
        }
    }
}
