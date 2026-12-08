use super::*;

/// Setting this person's avatar failed: the picked image, or the
/// profile's write.
#[derive(Debug, thiserror::Error)]
pub enum AvatarError {
    /// The image picked for an avatar cannot be decoded or resized.
    #[error("the avatar image failed: {detail}")]
    Image { detail: String },
    /// Resizing the avatar ran apart from its caller and gave no result: it
    /// panicked, which the caller reports as a bug, or its runtime is shutting
    /// down.
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
    #[error(transparent)]
    Profile(#[from] ProfileError),
}

impl AvatarError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Image { .. } => C::Config,
            Self::Unfinished(_) => C::Internal,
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
            Some(bytes) => {
                // Decoding and re-encoding the image is CPU work.
                let jpeg = diagnostics
                    .blocking("resize an avatar", move || {
                        bae_util::stored_image::stored_jpeg(&bytes)
                    })
                    .await?
                    .map_err(|detail| AvatarError::Image { detail })?;
                Some(jpeg)
            }
            None => None,
        };
        Ok(self.set_avatar(avatar).await?)
    }
}
