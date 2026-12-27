use super::*;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};

/// Setting this person's avatar failed: the picked image, or the
/// profile's write.
#[derive(Debug, thiserror::Error)]
pub enum AvatarError {
    #[error(transparent)]
    Resize(#[from] bae_diagnostics::ResizeError),
    #[error(transparent)]
    Profile(#[from] ProfileError),
}

impl TypedError for AvatarError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, AvatarError { Resize, Profile }));
        match self {
            Self::Resize(error) => error.record(fields),
            Self::Profile(error) => error.record(fields),
        }
    }
}

impl AvatarError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Resize(error) => error.category(),
            Self::Profile(error) => error.category(),
        }
    }
}

impl Profiles {
    /// Set this person's avatar to the image in `bytes`, downscaled to the
    /// JPEG bae stores for covers and artist pictures, or clear it with
    /// `None`. `diagnostics` runs the resize off the caller's task.
    pub async fn set_avatar_image(
        &self,
        diagnostics: &bae_diagnostics::Diagnostics,
        bytes: Option<Vec<u8>>,
    ) -> Result<(), AvatarError> {
        let avatar = match bytes {
            Some(bytes) => Some(diagnostics.stored_jpeg("resize an avatar", bytes).await?),
            None => None,
        };
        Ok(self.set_avatar(avatar).await?)
    }
}
