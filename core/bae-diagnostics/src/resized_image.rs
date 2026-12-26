use crate::{error_kind, Diagnostics, ErrorFields, TypedError, UiErrorCategory};

/// Resizing a picked image to the JPEG bae stores failed.
#[derive(Debug, thiserror::Error)]
pub enum ResizeError {
    /// The image cannot be decoded or resized.
    #[error("the image failed: {detail}")]
    Image { detail: String },
    /// Resizing ran apart from its caller and gave no result: it panicked,
    /// which the caller reports as a bug, or its runtime is shutting down.
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
}

impl ResizeError {
    pub fn category(&self) -> UiErrorCategory {
        match self {
            Self::Image { .. } => UiErrorCategory::Config,
            Self::Unfinished(_) => UiErrorCategory::Internal,
        }
    }
}

impl TypedError for ResizeError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, ResizeError { Image, Unfinished }));
        match self {
            Self::Image { .. } => {}
            Self::Unfinished(failed) => failed.record(fields),
        }
    }
}

impl Diagnostics {
    /// The image in `bytes`, in any format bae reads, downscaled to the JPEG
    /// bae stores for covers, artist pictures and avatars. Decoding and
    /// re-encoding is CPU work, so it runs on the blocking pool as
    /// `operation`.
    pub async fn stored_jpeg(
        &self,
        operation: &'static str,
        bytes: Vec<u8>,
    ) -> Result<Vec<u8>, ResizeError> {
        self.blocking(operation, move || bae_util::stored_image::stored_jpeg(&bytes))
            .await?
            .map_err(|detail| ResizeError::Image { detail })
    }
}
