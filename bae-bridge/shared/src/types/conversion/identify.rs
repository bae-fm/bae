use super::super::*;

impl BridgeCoverSelection {
    pub fn from_core(selection: bae_import::CoverSelection) -> Self {
        match selection {
            bae_import::CoverSelection::Local(file_id) => Self::ReleaseImage { file_id },
            bae_import::CoverSelection::Remote(image, source) => Self::RemoteCover {
                selection: BridgeRemoteCoverSelection {
                    image: BridgeRemoteImageSet::from_core(image),
                    source: BridgeCatalog::from_core(source),
                },
            },
            bae_import::CoverSelection::Embedded(hash) => Self::EmbeddedCover { hash },
        }
    }
}

impl BridgeCoverImageSource {
    pub fn from_core(source: bae_import::CoverImageSource) -> Self {
        match source {
            bae_import::CoverImageSource::Library { image } => Self::Library { image },
            bae_import::CoverImageSource::ReleaseImage { release_id, source } => {
                Self::ReleaseImage { release_id, source: BridgeGallerySource::from_core(source) }
            }
            bae_import::CoverImageSource::Remote { image } => {
                Self::Remote { image: BridgeRemoteImageSet::from_core(image) }
            }
            bae_import::CoverImageSource::Import(bae_import::ImportPicture::Folder { file }) => {
                Self::Local { file: BridgeFileVersion::from_core(file) }
            }
            bae_import::CoverImageSource::Import(bae_import::ImportPicture::Embedded {
                candidate,
                hash,
            }) => Self::Embedded { candidate_key: candidate.into(), hash },
        }
    }
}

impl BridgeFileVersion {
    pub fn from_core(file: bae_import::folder_scanner::FileVersion) -> Self {
        let bae_import::folder_scanner::FileVersion { path, size, modified_at_ns } = file;
        Self { path: coven::path_bytes(&path), size, modified_at_ns }
    }
}
