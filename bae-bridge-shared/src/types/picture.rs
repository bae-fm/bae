#[cfg(desktop)]
use super::*;

#[cfg(desktop)]
impl BridgeCoverImageSource {
    /// The picture of the import list this source names: an image file of a
    /// candidate's folder or art in its tags. A library or catalog image is
    /// not one, and the app asks core for it another way.
    pub fn into_picture(self) -> Result<bae_import::ImportPicture, BridgeError> {
        match self {
            Self::Local { file } => {
                Ok(bae_import::ImportPicture::Folder { file: file.into_core()? })
            }
            Self::Embedded { candidate_key, hash } => {
                Ok(bae_import::ImportPicture::Embedded { candidate: candidate_key.into(), hash })
            }
            Self::Library { .. } | Self::ReleaseImage { .. } | Self::Remote { .. } => {
                Err(BridgeError::internal(
                    "a library or catalog image is no picture of the import list".to_string(),
                ))
            }
        }
    }
}

#[cfg(desktop)]
impl BridgeFileVersion {
    fn into_core(self) -> Result<bae_import::folder_scanner::FileVersion, BridgeError> {
        Ok(bae_import::folder_scanner::FileVersion {
            path: crate::from_app::path(self.path)?,
            size: self.size,
            modified_at_ns: self.modified_at_ns,
        })
    }
}
